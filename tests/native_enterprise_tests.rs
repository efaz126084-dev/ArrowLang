//! Enterprise native-backend tests: Cranelift codegen determinism, radix
//! variants, object formats for all targets, transitive incremental cache
//! (diamond graph selective rebuild), cycle/missing-import diagnostics, and
//! end-to-end native execution of compiled programs.

use arrowlang::backend::RadixArchitecture;
use arrowlang::ir::Ty;
use arrowlang::module_graph::ModuleGraph;
use arrowlang::native_codegen::{CodegenOptions, compile_module, detect_format};
use arrowlang::optimizer::OptLevel;
use std::{fs, path::PathBuf, process::Command};

fn exe() -> &'static str {
    env!("CARGO_BIN_EXE_arrow")
}

fn tempdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("arrow_native_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &PathBuf, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    fs::write(&p, src).unwrap();
    p
}

fn run_vex(args: &[&str]) -> (bool, String) {
    let out = Command::new(exe()).args(args).output().unwrap();
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    // Native child exes use text-mode stdout on Windows (\r\n); normalize.
    (out.status.success(), s.replace("\r\n", "\n"))
}

fn small_prog() -> arrowlang::ir::Module {
    let src = "func main() { let mut s: i64 = 0; for i in 0..5 { s += i; } println!(s); }\n";
    let p = arrowlang::parser::parse(src);
    assert!(p.errors.is_empty(), "{:?}", p.errors);
    let lp = arrowlang::lower::lower_program(&p.program, "main");
    assert!(lp.native, "lowering failed: {}", lp.reason);
    lp.module
}

#[test]
fn native_exec_computes_loop_sum() {
    let dir = tempdir("exec_sum");
    let f = write(
        &dir,
        "main.arw",
        "func main() { let mut s = 0; for i in 0..5 { s += i; } println!(s); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "native run failed:\n{out}");
    assert!(
        out.contains("\n10\n") || out.trim_end().ends_with("10"),
        "expected 10 in output:\n{out}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_exec_cross_module_call() {
    let dir = tempdir("exec_xmod");
    write(
        &dir,
        "math_util.arw",
        "func add3(a: i64, b: i64, c: i64) -> i64 { return a + b + c; }\n",
    );
    let f = write(
        &dir,
        "main.arw",
        "use math_util;\nfunc main() { let r = add3(10, 20, 12); println!(r); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "native run failed:\n{out}");
    assert!(out.contains("\n42\n"), "expected 42 in output:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_exec_zero_iteration_loop() {
    let dir = tempdir("exec_zero");
    let f = write(
        &dir,
        "main.arw",
        "func main() { let mut s = 7; for i in 5..5 { s += i; } println!(s); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "native run failed:\n{out}");
    assert!(out.contains("\n7\n"), "expected 7 in output:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_build_is_deterministic() {
    let dir = tempdir("determinism");
    let m = small_prog();
    let opts = CodegenOptions::default();
    let a = compile_module(&m, opts, &dir).unwrap();
    let b = compile_module(&m, opts, &dir).unwrap();
    assert_eq!(a.bytes, b.bytes, "object bytes differ between compiles");
    assert_eq!(a.format, "coff");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_radix_variants_compile() {
    let dir = tempdir("radix");
    let m = small_prog();
    for radix in [
        RadixArchitecture::BinaryBase2,
        RadixArchitecture::BalancedTernaryBase3,
        RadixArchitecture::CustomRadix(16),
    ] {
        let opts = CodegenOptions {
            radix,
            ..Default::default()
        };
        let out = compile_module(&m, opts, &dir).unwrap();
        assert!(!out.bytes.is_empty(), "empty object for radix {radix:?}");
        assert_eq!(detect_format(&out.bytes), "coff");
    }
    assert!(RadixArchitecture::from_cli("3").is_ok());
    assert!(RadixArchitecture::from_cli("custom:16").is_ok());
    assert!(RadixArchitecture::from_cli("custom:1").is_err());
    assert!(RadixArchitecture::from_cli("bogus").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_object_formats_per_target() {
    let dir = tempdir("formats");
    let m = small_prog();
    let cases: &[(&'static str, &str)] = &[
        ("x86_64-pc-windows-gnu", "coff"),
        ("x86_64-unknown-linux-gnu", "elf"),
        ("aarch64-apple-darwin", "macho"),
        ("riscv64gc-unknown-linux-gnu", "elf"),
        ("wasm32-unknown-unknown", "wasm"),
    ];
    for (target, want) in cases {
        let opts = CodegenOptions {
            target,
            ..Default::default()
        };
        let out =
            compile_module(&m, opts, &dir).unwrap_or_else(|e| panic!("compile for {target}: {e}"));
        assert_eq!(detect_format(&out.bytes), *want, "target {target}");
        assert_eq!(out.format, *want);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// Diamond: main -> b, c ; b -> d ; c -> d. Editing b invalidates b + main
/// but NOT c or d (keys and object mtimes unchanged for c/d).
#[test]
fn native_cache_diamond_selective_rebuild() {
    let dir = tempdir("diamond");
    write(&dir, "d.arw", "func dv() -> i64 { return 1; }\n");
    write(
        &dir,
        "b.arw",
        "use d;\nfunc bv() -> i64 { return dv() + 10; }\n",
    );
    write(
        &dir,
        "c.arw",
        "use d;\nfunc cv() -> i64 { return dv() + 100; }\n",
    );
    let main = write(
        &dir,
        "main.arw",
        "use b;\nuse c;\nfunc main() { println!(bv() + cv()); }\n",
    );

    let g1 = ModuleGraph::discover(&main, CodegenOptions::default().target, "binary-base2", 2).unwrap();
    let (ok, out1) = run_vex(&["run", "--native", main.to_str().unwrap()]);
    assert!(ok, "first run failed:\n{out1}");
    assert!(out1.contains("112"), "expected 112:\n{out1}");

    let mtime = |g: &ModuleGraph, n: &str| -> Option<std::time::SystemTime> {
        g.cached_object(n, CodegenOptions::default().target, &dir)
            .and_then(|p| fs::metadata(p).ok())
            .or_else(|| {
                let obj_dir = dir.join(".arrow_cache").join("obj");
                fs::read_dir(obj_dir).ok().and_then(|rd| {
                    rd.filter_map(|e| e.ok())
                        .find(|e| e.file_name().to_string_lossy().starts_with(&format!("{n}_")))
                        .and_then(|e| e.metadata().ok())
                })
            })
            .and_then(|m| m.modified().ok())
    };
    let g1b = ModuleGraph::discover(&main, CodegenOptions::default().target, "binary-base2", 2).unwrap();
    let c_before = mtime(&g1b, "c").expect("c object cached");
    let d_before = mtime(&g1b, "d").expect("d object cached");

    std::thread::sleep(std::time::Duration::from_millis(30));
    write(
        &dir,
        "b.arw",
        "use d;\nfunc bv() -> i64 { return dv() + 20; }\n",
    );
    let (ok, out2) = run_vex(&["run", "--native", main.to_str().unwrap()]);
    assert!(ok, "second run failed:\n{out2}");
    assert!(out2.contains("122"), "expected 122 after b edit:\n{out2}");

    let g2 = ModuleGraph::discover(&main, CodegenOptions::default().target, "binary-base2", 2).unwrap();
    assert_eq!(
        mtime(&g2, "c"),
        Some(c_before),
        "c must NOT be rebuilt when b changes"
    );
    assert_eq!(
        mtime(&g2, "d"),
        Some(d_before),
        "d must NOT be rebuilt when b changes"
    );
    assert_ne!(g1.nodes["b"].key, g2.nodes["b"].key, "b key must change");
    assert_ne!(
        g1.nodes["main"].key, g2.nodes["main"].key,
        "main key must change transitively"
    );
    assert_eq!(g1.nodes["c"].key, g2.nodes["c"].key);
    assert_eq!(g1.nodes["d"].key, g2.nodes["d"].key);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_import_cycle_is_clear_error() {
    let dir = tempdir("cycle");
    write(&dir, "a.arw", "use b;\nfunc av() -> i64 { return bv(); }\n");
    write(&dir, "b.arw", "use a;\nfunc bv() -> i64 { return av(); }\n");
    let main = write(
        &dir,
        "main.arw",
        "use a;\nfunc main() { println!(av()); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", main.to_str().unwrap()]);
    assert!(!ok, "cycle must fail:\n{out}");
    assert!(
        out.contains("import cycle detected among"),
        "expected cycle diagnostic:\n{out}"
    );
    assert!(!out.contains("panicked"), "must not panic:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_missing_import_no_panic() {
    let dir = tempdir("missing");
    let f = write(
        &dir,
        "main.arw",
        "use nope;\nfunc main() { println!(1); }\n",
    );
    let (_ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(!out.contains("panicked"), "must not panic:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_exec_nested_if_else_inside_while() {
    let dir = tempdir("while_if_else");
    let f = write(
        &dir,
        "main.arw",
        "func main() { let mut n = 0; let mut sum = 0; while n < 5 { if n % 2 == 0 { sum += n; } else { sum += 1; } n += 1; } println!(sum); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "native run failed:\n{out}");
    assert!(
        !out.contains("falling back to legacy Rust transpile"),
        "if/else and while should lower natively:\n{out}"
    );
    assert!(out.lines().any(|l| l.trim() == "8"), "expected sum 8:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_exec_nested_for_loops() {
    let dir = tempdir("nested_for");
    let f = write(
        &dir,
        "main.arw",
        "func main() { let mut sum = 0; for i in 0..3 { for j in 0..2 { sum += i * 2 + j; } } println!(sum); }\n",
    );
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "native run failed:\n{out}");
    assert!(
        !out.contains("falling back to legacy Rust transpile"),
        "nested for loops should lower natively:\n{out}"
    );
    assert!(out.lines().any(|l| l.trim() == "15"), "expected sum 15:\n{out}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_opt_levels_all_compile() {
    let dir = tempdir("optlevels");
    let m = small_prog();
    for lvl in [OptLevel::O0, OptLevel::O1, OptLevel::O2, OptLevel::O3] {
        let out = compile_module(
            &m,
            CodegenOptions {
                opt: lvl,
                ..Default::default()
            },
            &dir,
        )
        .unwrap_or_else(|e| panic!("opt {lvl:?}: {e}"));
        assert!(!out.bytes.is_empty());
    }
    let _sig: Vec<Ty> = vec![Ty::I64, Ty::F32];
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn native_path_with_spaces_runs() {
    let base = tempdir("spaces");
    let dir = base.join("my proj");
    fs::create_dir_all(&dir).unwrap();
    let f = write(&dir, "main.arw", "func main() { println!(99); }\n");
    let (ok, out) = run_vex(&["run", "--native", f.to_str().unwrap()]);
    assert!(ok, "run in spaced path failed:\n{out}");
    assert!(out.contains("99"), "expected 99:\n{out}");
    let _ = fs::remove_dir_all(&base);
}
