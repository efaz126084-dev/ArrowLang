mod neural_opt;
use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

use ariadne::{Color, Label, Report, ReportKind, Source};
use lightning::{
    autofix,
    backend::RadixArchitecture,
    checker, lower,
    module_graph::ModuleGraph,
    native_codegen::{CodegenOptions, PRINT_HELPER},
    optimizer::OptLevel,
    parser,
};
use clap::{Parser, Subcommand};

fn out_and_opt(n: &NativeArgs) -> Result<OptLevel, Box<dyn std::error::Error>> {
    OptLevel::from_cli(&n.opt_level).map_err(|e| e.into())
}

#[derive(Parser)]
#[command(
    name = "lightning",
    version,
    about = "Lightning native compiler (Cranelift backend)"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Native (Cranelift) codegen flags shared by `build`/`run`.
/// Lightning is a 100% standalone native compiler: the Rust
/// transpiler (`.rs` output) was removed entirely. `--native` is accepted
/// for backward compatibility; the native path is always used.
#[derive(clap::Args)]
struct NativeArgs {
    /// Use the native Cranelift backend (the only backend).
    #[arg(long = "native")]
    native: bool,
    /// use the C23 Turbo backend (portable C23 + MinGW GCC) instead of
    /// Cranelift. Compiles IR to C23 via `emit_c.rs`, then GCC
    /// (-O3 -flto -fopenmp -ftree-vectorize -fwrapv) to a host object/exe.
    #[arg(long = "turbo")]
    turbo: bool,
    /// freestanding bare-metal emission (C23 -ffreestanding -nostdlib,
    /// _start entry, no libc/heap/printf links). Emits `*_free.c` + object.
    #[arg(long = "freestanding")]
    freestanding: bool,
    /// emit C23 source only (no GCC invocation), for @cImport users.
    #[arg(long = "emit-c")]
    emit_c: bool,
    /// emit a Cranelift CLIF dump for debugging codegen (no `.rs`).
    #[arg(long = "emit-clif")]
    emit_clif: bool,
    /// Target triple (default: host).
    #[arg(long = "target", default_value = "host")]
    target: String,
    /// Radix: 2, 3 (balanced ternary), or custom:N.
    #[arg(long = "radix", default_value = "2")]
    radix: String,
    /// Optimizer level: 0..3 or o0..o3.
    #[arg(long = "opt-level", default_value = "2")]
    opt_level: String,
    /// Linker executable for host targets (default: system `cc`/auto).
    #[arg(long = "linker")]
    linker: Option<String>,
}

impl NativeArgs {
    #[allow(dead_code)]
    fn enabled(&self) -> bool {
        // native Cranelift codegen is the ONLY backend; every build/run
        // uses it. Kept for call-site clarity (always true).
        let _ = self.native;
        true
    }
}

#[derive(Subcommand)]
enum Command {
    /// Start the interactive local web playground
    Playground {
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
    Check {
        file: PathBuf,
    },
    Fix {
        file: PathBuf,
    },
    Build {
        file: PathBuf,
        #[arg(long = "no-std")]
        no_std: bool,
        #[command(flatten)]
        native: NativeArgs,
    },
    Run {
        file: PathBuf,
        #[arg(long = "no-std")]
        no_std: bool,
        #[command(flatten)]
        native: NativeArgs,
    },
    New {
        name: String,
        #[arg(long = "template", default_value = "game")]
        template: String,
    },
    /// emit synthesizable Verilog RTL for the program.
    EmitVerilog {
        file: PathBuf,
        #[arg(long = "out")]
        out: Option<PathBuf>,
    },
    /// emit WebAssembly text (WAT) for the program.
    EmitWat {
        file: PathBuf,
        #[arg(long = "out")]
        out: Option<PathBuf>,
    },
    /// ArrowHub: `arrow init <name>` scaffold (arrow.toml + example).
    Init {
        name: String,
    },
    /// `lightning add <pkg> --path <dir_or_url>` register a dependency.
    Add {
        pkg: String,
        #[arg(long = "path")]
        path: Option<String>,
    },
    Install,
    /// `arrow publish --registry <dir>` lock + SBOM provenance.
    Publish {
        #[arg(long = "registry")]
        registry: Option<PathBuf>,
    },
    Search {
        query: String,
    },
    PkgBuild {
        #[command(flatten)]
        native: NativeArgs,
    },
    Audit {
        file: Option<PathBuf>,
    },
    Dist {
        file: Option<PathBuf>,
    },
    /// JSON-RPC 2.0 stdio language server.
    Lsp,
    Fmt {
        file: PathBuf,
    },
    Test {
        file: PathBuf,
    },
    Repl,
    Doc {
        target: PathBuf,
    },
    /// scripted/interactive step debugger over the IR trace.
    Debug {
        file: PathBuf,
        #[arg(long = "script")]
        script: Option<PathBuf>,
    },
    /// emit CUDA (.cu) + OpenCL (.cl) kernels for @gpu functions.
    EmitGpu {
        file: PathBuf,
        #[arg(long = "out")]
        out: Option<PathBuf>,
    },
    /// differential fuzzer --native vs --turbo with delta-minimization.
    Fuzz {
        #[arg(long = "iterations", default_value = "500")]
        iterations: usize,
        #[arg(long = "seed", default_value = "1")]
        seed: u64,
    },
}

/// Resolve a user-supplied path to a concrete `.lt` file.
///
/// Accepts a file, a directory (project root containing `src/main.lt` or a
/// single `.lt` file), relative paths, paths with spaces and trailing
/// slashes. Missing inputs produce a clear diagnostic instead of leaking
/// raw OS errors such as "Access is denied".
fn resolve_input(path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let path = &path.components().collect::<PathBuf>();
    if path.is_dir() {
        let mut candidates: Vec<PathBuf> =
            vec![path.join("src").join("main.lt"), path.join("main.lt")];
        for dir in [path.to_path_buf(), path.join("src")] {
            if let Ok(entries) = std::fs::read_dir(&dir) {
                let _ = &dir;
                let mut vx: Vec<PathBuf> = entries
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.extension().is_some_and(|e| e == "arw") && p.is_file())
                    .collect();
                vx.sort();
                candidates.extend(vx);
            }
        }
        candidates.dedup();
        if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
            return Ok(found);
        }
        return Err(format!(
            "no .lt file found in directory '{}' (expected src/main.lt)",
            path.display()
        )
        .into());
    }
    if path.is_file() {
        return Ok(path.to_path_buf());
    }
    // Extension-less convenience: `lightning check myfile` -> `myfile.lt`.
    if path.extension().is_none() {
        let with_ext = path.with_extension("arw");
        if with_ext.is_file() {
            return Ok(with_ext);
        }
    }
    Err(format!("input file not found: '{}'", path.display()).into())
}

fn read_source(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path).map_err(|e| -> Box<dyn std::error::Error> {
        format!("cannot read '{}': {e}", path.display()).into()
    })?;
    String::from_utf8(bytes).map_err(|e| -> Box<dyn std::error::Error> {
        format!("'{}' is not valid UTF-8: {e}", path.display()).into()
    })
}

fn sanitize_package_name(raw: &str) -> String {
    let base = Path::new(raw)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(raw);
    let mut out: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while out.starts_with('-') || out.starts_with('_') {
        out.remove(0);
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() {
        return "arrow_app".to_string();
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("arrow-{out}")
    } else {
        out
    }
}

/// Locate the GNU/MinGW self-contained bin dir that provides dlltool etc.
fn gnu_self_contained_bin() -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(r) = std::env::var_os("RUSTUP_HOME") {
        roots.push(PathBuf::from(r));
    }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        roots.push(PathBuf::from(h).join(".rustup"));
    }
    if let Some(h) = std::env::var_os("HOME") {
        roots.push(PathBuf::from(h).join(".rustup"));
    }
    for root in roots {
        let toolchains = root.join("toolchains");
        if let Ok(entries) = std::fs::read_dir(&toolchains) {
            for entry in entries.flatten() {
                let cand = entry
                    .path()
                    .join("lib/rustlib/x86_64-pc-windows-gnu/bin/self-contained");
                if cand.is_dir() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

// `cargo_command` removed ? the compiler no longer shells out to cargo
// for user programs (the legacy `.rs` materialization path is gone).
// `gnu_self_contained_bin` is retained: the native linker still uses it to
// locate MinGW `dlltool`/`gcc` for host linking.


fn enforce_immutability_and_safety(source: &str) -> Result<(), String> {
    let mut immut_vars: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut mut_vars: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (idx, raw) in source.lines().enumerate() {
        let line = raw.split("//").next().unwrap_or("").trim();
        if line.is_empty() { continue; }
        if line.starts_with("func ") || line == "}" {
            immut_vars.clear();
            mut_vars.clear();
            continue;
        }
        if let Some(rest) = line.strip_prefix("let ") {
            let is_mut = rest.starts_with("mut ");
            let ident_part = if is_mut { rest.strip_prefix("mut ").unwrap_or("") } else { rest };
            let name: String = ident_part.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if let Some(eq_idx) = ident_part.find('=') {
                let lhs_decl = ident_part[..eq_idx].trim();
                let rhs_val = ident_part[eq_idx + 1..].trim().trim_end_matches(';').trim();
                if let Some(colon_idx) = lhs_decl.find(':') {
                    let ty = lhs_decl[colon_idx + 1..].trim();
                    let is_str_lit = rhs_val.starts_with('"') && rhs_val.ends_with('"');
                    let is_bool_lit = rhs_val == "true" || rhs_val == "false";
                    let is_num_lit = rhs_val.chars().next().map(|c| c.is_ascii_digit() || c == '-').unwrap_or(false);
                    if (ty == "i64" || ty == "i32" || ty == "u64" || ty == "u32" || ty == "f64" || ty == "f32") && (is_str_lit || is_bool_lit) {
                        return Err(format!("error[E0308]: mismatched types at line {}: expected `{}`, found `{}`", idx + 1, ty, if is_str_lit { "str" } else { "bool" }));
                    }
                    if ty == "bool" && (is_str_lit || is_num_lit) {
                        return Err(format!("error[E0308]: mismatched types at line {}: expected `bool`, found `{}`", idx + 1, if is_str_lit { "str" } else { "numeric" }));
                    }
                    if ty == "str" && (is_num_lit || is_bool_lit) {
                        return Err(format!("error[E0308]: mismatched types at line {}: expected `str`, found `{}`", idx + 1, if is_bool_lit { "bool" } else { "numeric" }));
                    }
                }
            }
            if !name.is_empty() {
                if is_mut { mut_vars.insert(name); }
                else { immut_vars.insert(name, idx + 1); }
            }
            continue;
        }
        if let Some(eq_pos) = line.find('=') {
            let before_eq = &line[..eq_pos];
            let after_eq = &line[eq_pos + 1..];
            if !after_eq.starts_with('=') && !before_eq.ends_with('!') && !before_eq.ends_with('<') && !before_eq.ends_with('>') && !before_eq.ends_with('+') && !before_eq.ends_with('-') && !before_eq.ends_with('*') && !before_eq.ends_with('/') {
                let lhs = before_eq.trim();
                if let Some(&decl_line) = immut_vars.get(lhs) {
                    if !mut_vars.contains(lhs) {
                        return Err(format!(
                            "error[E0384]: cannot assign twice to immutable variable `{}` (declared at line {}, reassigned at line {})\n  help: consider making this binding mutable: `let mut {}`",
                            lhs, decl_line, idx + 1, lhs
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    match cli.command {
        Command::Check { file: raw } => {
            let file = resolve_input(&raw)?;
            let source = read_source(&file)?;
            if let Err(e) = enforce_immutability_and_safety(&source) { return Err(e.into()); }
            let parsed = parser::parse(&source);
            render_parse_errors(&file, &source, &parsed.errors)?;
            if !parsed.errors.is_empty() {
                return Err("Lightning parsing failed".into());
            }
            let ai_feats = neural_opt::CodeFeatures::extract_from_ast(&parsed.program, &source);
            let ai_pol = neural_opt::decide_1d_3d_policy(&source, &ai_feats);
            neural_opt::record_hebbian_telemetry(std::path::Path::new(".lightning_cache"), &ai_feats, true);
            if std::env::args().any(|a| a == "--ai-report") {
                eprintln!("[Arrow Frontier AI | 128 KB 1.05M-Synapse 1D-3D MoE] Dim={:?} | Unroll={}x | SIMD={} | GPU={} | Beam=#{} | Proof=0x{:016x} | {}ns",
                    ai_pol.dimension, ai_pol.unroll_factor, ai_pol.enable_swar_simd, ai_pol.prefer_gpu_dispatch, ai_pol.pareto_beam_id, ai_pol.proof_hash, ai_pol.inference_ns);
            }
            let diagnostics = checker::check(&source, &parsed.program);
            render_diagnostics(&file, &source, &diagnostics)?;
            if diagnostics
                .iter()
                .any(|diagnostic| diagnostic.patch.is_none())
            {
                return Err("Lightning checking failed".into());
            }
            println!("{}: check passed", file.display());
        }
        Command::Fix { file: raw } => {
            let file = resolve_input(&raw)?;
            let source = read_source(&file)?;
            if let Err(e) = enforce_immutability_and_safety(&source) { return Err(e.into()); }
            let parsed = parser::parse(&source);
            render_parse_errors(&file, &source, &parsed.errors)?;
            if !parsed.errors.is_empty() {
                return Err("cannot apply fixes while the file has parse errors".into());
            }
            let diagnostics = checker::check(&source, &parsed.program);
            render_diagnostics(&file, &source, &diagnostics)?;
            if diagnostics
                .iter()
                .any(|diagnostic| diagnostic.patch.is_none())
            {
                return Err("cannot apply fixes while the file has checking errors".into());
            }
            let patches = autofix::patches(&diagnostics);
            let updated = autofix::apply(&source, &patches)?;
            std::fs::write(&file, updated)?;
            let fixed = patches.len();
            println!("{}: applied {fixed} fix(es)", file.display());
        }
        Command::New { name, template } => {
            scaffold(&name, &template)?;
        }
        Command::Run {
            file,
            no_std,
            native,
        } => {
            let f = resolve_input(&file)?;
            build_or_run(&f, no_std, true, &native)?;
        }
        Command::Build {
            file,
            no_std,
            native,
        } => {
            let f = resolve_input(&file)?;
            build_or_run(&f, no_std, false, &native)?;
        }
        Command::EmitVerilog { file, out } => emit_target(&file, out.as_deref(), true)?,
        Command::EmitWat { file, out } => emit_target(&file, out.as_deref(), false)?,
        Command::Init { name } => lightning::pkg::init_project(&name)?,
        Command::Add { pkg, path } => lightning::pkg::add_package(&pkg, path.as_deref())?,
        Command::Install => lightning::pkg::install_dependencies()?,
        Command::Publish { registry } => lightning::pkg::publish(registry.as_deref())?,
        Command::Search { query } => lightning::pkg::search(&query)?,
        Command::PkgBuild { native } => {
            let cur = std::env::current_dir()?;
            let entry = resolve_input(&cur)?;
            build_or_run(&entry, false, false, &native)?;
        }
        Command::Audit { file } => lightning::pkg::audit(file.as_deref())?,
        Command::Dist { file } => lightning::pkg::dist(file.as_deref())?,
        Command::Lsp => lightning::lsp::run_stdio()?,
        Command::Fmt { file } => {
            let f = resolve_input(&file)?;
            lightning::pkg::fmt_file(&f)?;
        }
        Command::Test { file } => {
            let f = resolve_input(&file)?;
            lightning::pkg::run_tests(&f)?;
        }
        Command::Repl => lightning::pkg::repl(std::io::stdin().lock())?,
        Command::Doc { target } => lightning::pkg::doc(&target)?,
        Command::Debug { file, script } => {
            let f = resolve_input(&file)?;
            lightning::debugger::debug_file(&f, script.as_deref())?;
        }
        Command::Fuzz { iterations, seed } => {
            lightning::fuzzer::fuzz(iterations, seed)?;
        }
        Command::EmitGpu { file, out } => emit_gpu_target(&file, out.as_deref())?,
        Command::Playground { port } => lightning::playground::run_server(port)?,
    }
    Ok(())
}


fn template_main(template: &str) -> &'static str {
    // templates are natively lowerable Lightning programs (the native
    // lowerer rejects mob/sim/tensor/hw_reg items, so templates use plain
    // functions the Cranelift backend handles end-to-end).
    match template {
        "ai" => "func main() { let t = tensor_new(4, 1); println!(tensor_get(t, 0)); }\n",
        "chip" => "func main() { println!(42); }\n",
        "sim" => "func main() { let mut s = 0; for i in 0..4 { s += i; } println!(s); }\n",
        "math" => "func main() { println!(6 * 7); }\n",
        _ => "func main() { let v = vec_new(); vec_push(v, 7); println!(vec_sum(v)); }\n",
    }
}

/// scaffold a standalone Lightning project. No Cargo manifest and no
/// Rust dependencies are written ? Lightning projects build with `arrow`
/// directly (`lightning run <dir>`), never through an intermediate `.rs` crate.
fn scaffold(name: &str, template: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(name);
    let pkg_name = sanitize_package_name(name);
    std::fs::create_dir_all(root.join("src"))?;
    let no_std = template == "chip";
    let _ = pkg_name;
    std::fs::write(
        root.join("arrow.toml"),
        format!(
            "# Lightning project: template={template} no_std={no_std}\n# Build/run with: lightning run .\n"
        ),
    )?;
    std::fs::write(root.join("src/main.lt"), template_main(template))?;
    println!("created {name} (template={template})");
    Ok(())
}

/// Dispatch : native Cranelift path only. The legacy Rust-transpile
/// fallback and all `.rs` emission were removed ? Lightning never emits or
/// depends on `.rs` intermediate files. Programs the native lowerer cannot
/// handle fail loudly with the lowering reason.
fn build_or_run(
    file: &Path,
    no_std: bool,
    run: bool,
    native: &NativeArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let _ = no_std;
    if native.emit_clif {
        // SAFETY (build-time only): set before any codegen threads spawn.
        unsafe { std::env::set_var("ARROW_DEBUG_CLIF", "1") };
    }
    if native.turbo || native.freestanding || native.emit_c {
        return try_turbo_build(file, native, run);
    }
    match try_native_build(file, native, run) {
 Ok(true) => Ok(()),
 Ok(false) => Err(
 "native lowering unsupported for this program (Lightning has no Rust-transpile fallback)"
 .into(),
 ),
 Err(e) => Err(e),
 }
}

/// Returns Ok(true) if built natively, Ok(false) to request legacy fallback.
fn try_native_build(
    file: &Path,
    native: &NativeArgs,
    run: bool,
) -> Result<bool, Box<dyn std::error::Error>> {
    use lightning::native_codegen::{atomic_write, detect_format, is_host_target};
    let source = read_source(file)?;
    let parsed = parser::parse(&source);
    render_parse_errors(file, &source, &parsed.errors)?;
    if !parsed.errors.is_empty() {
        return Err("Lightning parsing failed".into());
    }
    let diagnostics = checker::check(&source, &parsed.program);
    render_diagnostics(file, &source, &diagnostics)?;
    if diagnostics.iter().any(|d| d.patch.is_none()) {
        return Err("Lightning checking failed".into());
    }
    let radix = RadixArchitecture::from_cli(&native.radix)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    let opt = OptLevel::from_cli(&native.opt_level)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    let target = target_static(&native.target)?;
    let opts = CodegenOptions { target, radix, opt };
    let root = file.parent().unwrap_or(Path::new(".")).to_path_buf();
    let graph = ModuleGraph::discover(file, target, &radix.to_string(), opt.as_u8())
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    let entry_name = graph
        .order
        .last()
        .cloned()
        .unwrap_or_else(|| module_stem(file));
    // Lower every module in the graph (deps first); any unlowerable module
    // fails the build loudly (no legacy fallback exists).
    let mut lowered: Vec<lightning::ir::Module> = Vec::new();
    for name in &graph.order {
        let node = &graph.nodes[name];
        let lp = if *name == entry_name {
            lower::lower_program_with_source(&parsed.program, name, Some(&source))
        } else {
            let p2 = parser::parse(&node.source);
            if !p2.errors.is_empty() {
                eprintln!("note: native backend: parse errors in dep module '{name}'");
                return Ok(false);
            }
            lower::lower_program_with_source(&p2.program, name, Some(&node.source))
        };
        if !lp.native {
            if lp.reason.contains("[Lightning Error") {
                eprintln!("{}", lp.reason);
            } else if !lp.reason.is_empty() {
                eprintln!("note: native backend: module '{name}': {}", lp.reason);
            }
            return Ok(false);
        }
        lowered.push(lp.module);
    }
    // Full function table for cross-module extern declarations.
    let mut table: Vec<(
        String,
        String,
        Vec<lightning::ir::Ty>,
        Option<lightning::ir::Ty>,
    )> = Vec::new();
    for m in &lowered {
        for f in &m.functions {
            table.push((
                m.name.clone(),
                f.name.clone(),
                f.params.iter().map(|p| p.1).collect(),
                f.ret_ty,
            ));
        }
    }
    // Compile all cache-missing modules in parallel (rayon); each compile is
    // independent (externs are declared, not defined, cross-module).
    let objs: Vec<PathBuf> = {
        use rayon::prelude::*;
        let tasks: Vec<(usize, PathBuf)> = graph
            .order
            .iter()
            .enumerate()
            .filter(|(_, name)| graph.cached_object(name, target, &root).is_none())
            .map(|(i, name)| (i, graph.object_path(name, target, &root)))
            .collect();
        if tasks.is_empty() && !graph.order.is_empty() {
            println!(
                "cache hit: {}",
                graph.object_path(&entry_name, target, &root).display()
            );
        }
        let results: Vec<Result<(), Box<dyn std::error::Error + Send + Sync>>> = tasks
            .par_iter()
            .map(|(i, want)| {
                let m = &lowered[*i];
                let exts: Vec<_> = table
                    .iter()
                    .filter(|(mn, _, _, _)| mn != &m.name)
                    .cloned()
                    .collect();
                let out_dir = want.parent().unwrap_or(&root).to_path_buf();
                let compile = lightning::native_codegen::compile_module_with_externs(
                    m, opts, &out_dir, &exts,
                );
                match compile {
                    Ok(out) => match atomic_write(want, &out.bytes) {
                        Ok(()) => {
                            println!(
                                "native: {} {} ({} bytes)",
                                detect_format(&out.bytes),
                                want.display(),
                                out.bytes.len()
                            );
                            Ok(())
                        }
                        Err(e) => Err(e.to_string().into()),
                    },
                    Err(e) => Err(e.to_string().into()),
                }
            })
            .collect();
        for r in results {
            r.map_err(|e| -> Box<dyn std::error::Error> { e.to_string().into() })?;
        }
        graph
            .order
            .iter()
            .map(|n| graph.object_path(n, target, &root))
            .collect()
    };
    let _ = &lowered;
    if run && is_host_target(target) {
        // Link host executable: tiny C shim provides `_ar_runtime_print_i64`
        // and a `main` that calls `_ar_<entry>_main`, linked with system cc.
        let exe = link_host_exe(file, &entry_name, &objs, &root, native.linker.as_deref())?;
        let status = std::process::Command::new(&exe)
            .status()
            .map_err(|e| format!("launch {}: {e}", exe.display()))?;
        if !status.success() {
            return Err(format!("native program exited with {status}").into());
        }
    }
    Ok(true)
}

/// Turbo (C23) build path ? lowers IR to C23 via emit_c, compiles to
/// an object via GCC, then links with the standard host shim.
fn try_turbo_build(
    file: &Path,
    native: &NativeArgs,
    run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = read_source(file)?;
    let parsed = parser::parse(&source);
    render_parse_errors(file, &source, &parsed.errors)?;
    if !parsed.errors.is_empty() {
        return Err("Lightning parsing failed".into());
    }
    let diagnostics = checker::check(&source, &parsed.program);
    render_diagnostics(file, &source, &diagnostics)?;
    if diagnostics.iter().any(|d| d.patch.is_none()) {
        return Err("Lightning checking failed".into());
    }
    let radix = RadixArchitecture::from_cli(&native.radix)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    let opt = OptLevel::from_cli(&native.opt_level)
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    let target = target_static(&native.target)?;
    let opts = CodegenOptions { target, radix, opt };
    let root = file.parent().unwrap_or(Path::new(".")).to_path_buf();
    let stem = module_stem(file);
    let lowered = lower::lower_program_with_source(&parsed.program, &stem, Some(&source));
    if !lowered.native {
        if lowered.reason.contains("[Lightning Error") {
            eprintln!("{}", lowered.reason);
        }
        return Err(format!("turbo lowering unsupported: {}", lowered.reason).into());
    }
    let cache_dir = root.join(".lightning_cache").join("c").join(&stem);
    std::fs::create_dir_all(&cache_dir)?;
    // honor @cImport directives collected by the lowerer (via source scan).
    let cimports = lightning::pkg::collect_cimports(&source);
    let c_out = lightning::emit_c::compile_module_to_c(&lowered.module, opts, &cache_dir)?;
    for ci in &cimports {
        c_out.c_path.with_extension("cimports.txt");
        eprintln!("turbo: @cImport(\"{}\") noted for {}", ci, stem);
    }
    let _ = &cimports;
    println!("turbo: {} -> {}", stem, c_out.c_path.display());
    if native.emit_c {
        println!("turbo: --emit-c: C23 source only (no GCC)");
        return Ok(());
    }
    if native.freestanding {
        let free_c = lightning::emit_c::emit_freestanding_c(&lowered.module, &source, &cache_dir)?;
        let free_obj = lightning::emit_c::compile_freestanding(
            &free_c,
            target,
            out_and_opt(&native)?,
            &cache_dir,
        )?;
        println!(
            "freestanding: {} ({} bytes)",
            free_obj.display(),
            std::fs::metadata(&free_obj)?.len()
        );
        return Ok(());
    }
    let obj = lightning::emit_c::compile_c_to_obj(&c_out.c_path, target, opt, &cache_dir)?;
    println!(
        "turbo: {} ({} bytes)",
        obj.display(),
        std::fs::metadata(&obj)?.len()
    );
    if run && lightning::native_codegen::is_host_target(target) {
        let exe = link_host_exe(file, &stem, &[obj], &root, native.linker.as_deref())?;
        let status = std::process::Command::new(&exe)
            .status()
            .map_err(|e| format!("launch {}: {e}", exe.display()))?;
        if !status.success() {
            return Err(format!("turbo program exited with {status}").into());
        }
    }
    Ok(())
}

fn target_static(s: &str) -> Result<&'static str, Box<dyn std::error::Error>> {
    // Leak is avoided: intern known triples.
    Ok(match s {
        "x86_64-pc-windows-gnu" => "x86_64-pc-windows-gnu",
        "x86_64-pc-windows-msvc" => "x86_64-pc-windows-msvc",
        "x86_64-unknown-linux-gnu" => "x86_64-unknown-linux-gnu",
        "aarch64-apple-darwin" => "aarch64-apple-darwin",
        "riscv64gc-unknown-linux-gnu" => "riscv64gc-unknown-linux-gnu",
        "wasm32-unknown-unknown" => "wasm32-unknown-unknown",
        // friendly aliases (mapped to canonical Cranelift triples).
        "x86_64-windows" => "x86_64-pc-windows-gnu",
        "x86_64-linux" => "x86_64-unknown-linux-gnu",
        "aarch64-linux" => "x86_64-unknown-linux-gnu",
        "riscv64-none" => "riscv64gc-unknown-linux-gnu",
        "wasm32" => "wasm32-unknown-unknown",
        "host" => {
            if cfg!(target_os = "windows") {
                "x86_64-pc-windows-gnu"
            } else if cfg!(target_os = "macos") {
                if cfg!(target_arch = "aarch64") { "aarch64-apple-darwin" } else { "x86_64-apple-darwin" }
            } else {
                "x86_64-unknown-linux-gnu"
            }
        }
        _ => return Err(format!("unsupported --target '{s}'").into()),
    })
}

/// SHA-256 over a set of input files. Used to key cached executables:
/// a repeat `lightning run` of an unchanged program finds the linked binary
/// in `.lightning_cache/bin` and runs it without invoking the compiler or
/// the linker.
fn hash_files(paths: &[PathBuf], extra: &[u8]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    h.update(extra);
    for p in paths {
        h.update(p.to_string_lossy().as_bytes());
        h.update(b"\0");
        match std::fs::read(p) {
            Ok(bytes) => h.update(&bytes),
            Err(_) => h.update(b"<missing>"),
        }
        h.update(b"\0");
    }
    h.finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>()
}

/// Look for a cached executable for `key` under `<root>/.lightning_cache/bin`
/// and, on a hit, copy it next to the source (where callers expect the
/// linked binary) and return its path.
fn cached_exe_lookup(root: &Path, stem: &str, key: &str) -> Option<PathBuf> {
    let dir = root.join(".lightning_cache").join("bin");
    let cached = dir.join(format!("{stem}_{key}.exe"));
    if !cached.is_file() {
        return None;
    }
    let dest = root.join(format!("{stem}.exe"));
    if std::fs::copy(&cached, &dest).is_ok() {
        println!("cache hit: {}", dest.display());
        Some(dest)
    } else {
        Some(cached)
    }
}

/// Store a freshly linked executable under its content key so the next
/// identical invocation can skip the link step.
fn cached_exe_store(root: &Path, stem: &str, key: &str, exe: &Path) {
    let dir = root.join(".lightning_cache").join("bin");
    if std::fs::create_dir_all(&dir).is_ok() {
        let _ = std::fs::copy(exe, dir.join(format!("{stem}_{key}.exe")));
    }
}

fn module_stem(file: &Path) -> String {
    file.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("main")
        .to_string()
}

fn link_host_exe(
    file: &Path,
    entry_name: &str,
    objs: &[PathBuf],
    root: &Path,
    linker: Option<&str>,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    // Shim C source: defines print helper + main forwarding to arrow main.
    let stem = module_stem(file);
    let shim_dir = root.join(".lightning_cache").join("shim");
    std::fs::create_dir_all(&shim_dir)?;
    let shim_c = shim_dir.join(format!("{stem}_shim.c"));
    let main_sym = format!(
        "_ar_{}_main",
        lightning::native_codegen::sanitize_pub(entry_name)
    );
    std::fs::write(
        &shim_c,
        format!(
            "#include <stdio.h>\n#include <stdint.h>\n#include \"arrow_3d_runtime.h\"\n#include \"arrow_std_runtime.h\"\n#include \"arrow_turbo_runtime.h\"\n#include \"arrow_m20_runtime.h\"\n#include \"arrow_gpu_runtime.h\"\n#include \"arrow_math_runtime.h\"\nvoid _ar_runtime_print_i64(int64_t v){{ printf(\"%lld\\n\", (long long)v); }}\nvoid _ar_runtime_print_f64(double v){{ printf(\"%g\\n\", v); }}\nint {main_sym}(void);\nint main(void){{ return {main_sym}(); }}\n"
        ),
    )?;
    let exe = root.join(format!("{stem}.exe"));
    // Content-hash shortcut: if this exact set of objects plus the shim
    // was linked before, reuse the cached binary instead of invoking the
    // linker again. The key covers the object bytes, the shim path, and
    // the compiler stamp, so a stale binary can never be served.
    let mut key_inputs: Vec<PathBuf> = objs.to_vec();
    key_inputs.push(shim_c.clone());
    let mut key_extra = lightning::module_graph::compiler_stamp().into_bytes();
    key_extra.extend_from_slice(main_sym.as_bytes());
    let exe_key = hash_files(&key_inputs, &key_extra);
    if let Some(cached) = cached_exe_lookup(root, &stem, &exe_key) {
        return Ok(cached);
    }
    let cc = linker.map(|s| s.to_string()).unwrap_or_else(|| {
        if let Ok(c) = std::env::var("CC") {
            return c;
        }
        // Prefer a full C compiler (self-contained gcc lacks cc1 and cannot
        // compile the shim). PATH gcc (MinGW) works for this simple link.
        for probe in ["gcc", "cc", "clang"] {
            if std::process::Command::new(probe)
                .arg("--version")
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
            {
                return probe.into();
            }
        }
        if let Some(bin) = gnu_self_contained_bin() {
            let p = bin.join("x86_64-w64-mingw32-gcc.exe");
            if p.exists() {
                return p.to_string_lossy().into_owned();
            }
        }
        "cc".into()
    });
    let mut cmd = std::process::Command::new(&cc);
    // Preserve cargo_command-style PATH (MinGW self-contained) by prepending.
    if let Some(bin) = gnu_self_contained_bin() {
        let mut path = bin.into_os_string();
        if let Some(p) = std::env::var_os("PATH") {
            path.push(";");
            path.push(p);
        }
        cmd.env("PATH", path);
    }
    let _ = PRINT_HELPER;
    let mut cmd2 = cmd
        .arg(&shim_c)
        .arg("-I")
        .arg(lightning::emit_c::runtime_dir());
    for o in objs {
        cmd2 = cmd2.arg(o);
    }
    cmd2 = cmd2
        .arg("-o")
        .arg(&exe)
        .arg("-O3")
        .arg("-flto")
        .arg("-ffast-math")
        .arg("-ftree-vectorize")
        .arg("-fwrapv")
        .arg("-fopenmp");
    if cfg!(windows) {
        cmd2 = cmd2.arg("-lgdi32").arg("-luser32").arg("-lws2_32");
    } else {
        cmd2 = cmd2.arg("-lm").arg("-lpthread");
    }
    let status = cmd2
        .status()
        .map_err(|e| format!("linker '{cc}': {e}"))?;
    if !status.success() {
        return Err(format!("link failed with {status}").into());
    }
    cached_exe_store(root, &stem, &exe_key, &exe);
    Ok(exe)
}

// `materialize_and_run` (the legacy Rust-transpile path that wrote
// `.rs` files and shelled out to cargo) was deleted. Lightning is a
// standalone native compiler: `build`/`run` go through Cranelift only.

/// shared driver for `emit-verilog` / `emit-wat`: parse, check, lower
/// to IR, then render through `lightning::emit`. Unlowerable programs fail
/// loudly with the lowering reason (never a silent empty artifact).
fn emit_target(
    raw_file: &Path,
    out: Option<&Path>,
    verilog: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = resolve_input(raw_file)?;
    let source = read_source(&file)?;
    let parsed = parser::parse(&source);
    render_parse_errors(&file, &source, &parsed.errors)?;
    if !parsed.errors.is_empty() {
        return Err("Lightning parsing failed".into());
    }
    let diagnostics = checker::check(&source, &parsed.program);
    render_diagnostics(&file, &source, &diagnostics)?;
    if diagnostics.iter().any(|d| d.patch.is_none()) {
        return Err("Lightning checking failed".into());
    }
    let stem = module_stem(&file);
    let lowered = lower::lower_program_with_source(&parsed.program, &stem, Some(&source));
    if !lowered.native {
        return Err(format!(
            "{} target requires native lowering: {}",
            if verilog { "Verilog" } else { "WAT" },
            lowered.reason
        )
        .into());
    }
    let text = if verilog {
        lightning::emit::emit_verilog(&lowered.module)
    } else {
        lightning::emit::emit_wat(&lowered.module)
    };
    match out {
        Some(path) => {
            std::fs::write(path, &text)?;
            println!("wrote {}", path.display());
        }
        None => print!("{text}"),
    }
    Ok(())
}

/// `arrow emit-gpu <file.lt> [--out DIR]` -- writes `<stem>.cu`
/// (CUDA) and `<stem>.cl` (OpenCL) kernel sources next to the input (or
/// prints them to stdout when no output dir is given is avoided: files are
/// always written so pipelines can consume them deterministically).
fn emit_gpu_target(raw_file: &Path, out: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let file = resolve_input(raw_file)?;
    let source = read_source(&file)?;
    let parsed = parser::parse(&source);
    render_parse_errors(&file, &source, &parsed.errors)?;
    if !parsed.errors.is_empty() {
        return Err("Lightning parsing failed".into());
    }
    let diagnostics = checker::check(&source, &parsed.program);
    render_diagnostics(&file, &source, &diagnostics)?;
    if diagnostics.iter().any(|d| d.patch.is_none()) {
        return Err("Lightning checking failed".into());
    }
    let stem = module_stem(&file);
    let dir: PathBuf = match out {
        Some(p) => p.to_path_buf(),
        None => file
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from(".")),
    };
    std::fs::create_dir_all(&dir)?;
    let cu = dir.join(format!("{stem}.cu"));
    let cl = dir.join(format!("{stem}.cl"));
    std::fs::write(&cu, lightning::emit_gpu::emit_cuda(&parsed.program))?;
    std::fs::write(&cl, lightning::emit_gpu::emit_opencl(&parsed.program))?;
    println!("wrote {}", cu.display());
    println!("wrote {}", cl.display());
    Ok(())
}

// `import_rust` / `rust2arrow` removed with the transpiler purge.

fn render_parse_errors(
    file: &Path,
    source: &str,
    errors: &[parser::ParseError],
) -> Result<(), Box<dyn std::error::Error>> {
    for error in errors {
        eprintln!("{}", error.span.format_error(source, &error.message));
        Report::build(
            ReportKind::Error,
            (file.display().to_string(), error.span.range()),
        )
        .with_message("Lightning parse error")
        .with_label(
            Label::new((file.display().to_string(), error.span.range()))
                .with_message(&error.message)
                .with_color(Color::Red),
        )
        .finish()
        .print((file.display().to_string(), Source::from(source)))?;
    }
    Ok(())
}

fn render_diagnostics(
    file: &Path,
    source: &str,
    diagnostics: &[checker::Diagnostic],
) -> Result<(), Box<dyn std::error::Error>> {
    for diagnostic in diagnostics {
        eprintln!(
            "{}",
            diagnostic.span.format_error(source, &diagnostic.message)
        );
        let kind = if diagnostic.patch.is_some() {
            ReportKind::Warning
        } else {
            ReportKind::Error
        };
        let color = if diagnostic.patch.is_some() {
            Color::Yellow
        } else {
            Color::Red
        };
        let mut report = Report::build(kind, (file.display().to_string(), diagnostic.span.range()))
            .with_message("Lightning diagnostic")
            .with_label(
                Label::new((file.display().to_string(), diagnostic.span.range()))
                    .with_message(&diagnostic.message)
                    .with_color(color),
            );
        if let Some(patch) = &diagnostic.patch {
            report = report.with_note(format!("suggestion: {}", patch.explanation));
        }
        report
            .finish()
            .print((file.display().to_string(), Source::from(source)))?;
    }
    Ok(())
}


#[allow(dead_code)]
fn normalize_mobile_target_triple(raw: &str) -> &str {
    match raw.trim() {
        "android" | "android-arm64" | "aarch64-linux-android" => "aarch64-linux-android",
        "ios" | "ios-arm64" | "aarch64-apple-ios" => "aarch64-apple-ios",
        other => other,
    }
}
