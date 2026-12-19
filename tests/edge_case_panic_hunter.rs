use arrowlang::{checker, emit_c, lower, native_codegen, neural_opt, optimizer, parser};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn deterministic_rng(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn generate_adversarial_program(seed: &mut u64, idx: usize) -> String {
    let edge_nums = [
        "0", "-1", "1", "7", "64", "255", "256", "1024",
        "2147483647", "-2147483648", "9223372036854775807", "-9223372036854775807",
    ];
    let ops = ["+", "-", "*", "/", "%", "==", "!=", "<", ">", "<=", ">="];
    let annots = ["", "@pure ", "@gpu ", "@determinism ", "@gpu @pure ", "@interrupt ", "@private "];

    let a = edge_nums[(deterministic_rng(seed) as usize) % edge_nums.len()];
    let b = edge_nums[(deterministic_rng(seed) as usize) % edge_nums.len()];
    let op = ops[(deterministic_rng(seed) as usize) % ops.len()];
    let ann = annots[(deterministic_rng(seed) as usize) % annots.len()];

    match idx % 10 {
        0 => format!("{ann}func f_{idx}(x: i64) -> i64 {{ return ({a} {op} {b}) + x; }}\nfunc main() {{ println!(f_{idx}(1)); }}\n"),
        1 => format!("func main() {{ region r {{ let mut s = {a}; for i in 0..5 {{ if i % 2 == 0 {{ s = s + {b}; }} else {{ s = s - 1; }} }} println!(s); }} }}\n"),
        2 => format!("func main() {{ let mut k = 0; while k < 4 {{ k += 1; if k == 2 {{ continue; }} if k == 4 {{ break; }} }} println!(k); }}\n"),
        3 => "func broken_unclosed(a: i64 -> { let x = (((((1 + 2; if { while".to_string(),
        4 => "use nonexistent_mod;\nuse self;\nfunc main() { unknown_fn(1, 2, 3); }\n".to_string(),
        5 => format!("func deep() -> i64 {{ return {}; }}\nfunc main() {{ println!(deep()); }}\n", "(".repeat(64) + "1" + &")".repeat(64)),
        6 => "func main() { let s = \"unterminated string \x00 \xff \n\t\"; println!(s); }\n".to_string(),
        7 => "func div_zero(x: i64) -> i64 { return x / 0; }\nfunc mod_zero(x: i64) -> i64 { return x % 0; }\nfunc main() { println!(1); }\n".to_string(),
        8 => "region outer { region inner { let a =; println!(a[0]); } }\n".to_string(),
        _ => "".to_string(),
    }
}

#[test]
fn hunter_5000_adversarial_edge_cases_never_panic_any_compiler_stage() {
    let mut seed: u64 = 0xDEAD_BEEF_CAFE_1234;
    let dummy_path = std::path::Path::new("hunter_case.arw");

    for idx in 0..5000 {
        let mut src = generate_adversarial_program(&mut seed, idx);
        if idx % 7 == 0 && !src.is_empty() {
            let mut bytes = src.into_bytes();
            let pos = (deterministic_rng(&mut seed) as usize) % bytes.len();
            bytes[pos] ^= 0x5A;
            src = String::from_utf8_lossy(&bytes).into_owned();
        }
        let res = catch_unwind(AssertUnwindSafe(|| {
            let parsed = parser::parse(&src);
            let _chk = checker::check(&parsed.program);
            let mut prog = parsed.program;
            let _opt = optimizer::optimize(&mut prog, 2);
            let _pol = neural_opt::auto_optimize_pipeline(&prog, &src);
            let _ai = neural_opt::run_zero_error_master_ai(dummy_path, &src, Some(25));
            if let Ok(ir) = lower::lower_program(&prog) {
                let _c = emit_c::emit_c(&ir);
                let _obj = native_codegen::compile_module(
                    &ir,
                    native_codegen::CodegenOptions::default(),
                    std::path::Path::new("."),
                );
            }
        }));
        assert!(res.is_ok(), "PANIC DETECTED on edge case #{idx}:\n{src}");
    }
}
