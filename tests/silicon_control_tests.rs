use std::{fs, path::PathBuf, process::Command};

use lightning::{
    checker,
    ir::Inst,
    lower,
    native_codegen::{CodegenOptions, compile_module},
    parser,
    runtime::{ChaserSoA, for_each_mut_chunk_auto},
};

fn tempdir(tag: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("arrow_silicon_{tag}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

#[test]
fn parser_and_checker_accept_bit_widths_layout_and_hardware_syntax() {
    let source = r#"
 @packed struct Packet { version: u3, id: u12, }
 @align(64) struct CacheLine { value: i19, }
 @inline(always) func identity(value: u3) -> u3 { return value; }
 @pin_core(0) func raw_store(ptr: *mut i32, value: i32) {
 raw { *ptr = value; }
 @prefetch_l1(ptr);
 @prefetch_l2(ptr);
 @stream_store(ptr, value);
 if @likely(value > 0) { @unlikely(value == 1); }
 }
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    assert_eq!(parsed.program.types.len(), 2);
    assert_eq!(parsed.program.types[0].attributes[0].name, "packed");
    assert_eq!(
        parsed.program.types[1].attributes[0].arguments.as_deref(),
        Some("64")
    );
    let diagnostics = checker::check(source, &parsed.program);
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}

#[test]
fn checker_rejects_invalid_integer_widths_and_alignment_values() {
    let source = r#"
 @align(3) struct BadAlignment { value: u65, }
 func invalid(value: i0) {}
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let diagnostics = checker::check(source, &parsed.program);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("alignment"))
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.message.contains("width"))
            .count(),
        2
    );
}

// the Rust-transpile assertions were removed with the transpiler.
// Layout attributes still parse and check (covered above); the raw-pointer
// store lowers to a native Store instruction (covered below).
#[test]
fn layout_attributes_parse_and_raw_store_lowers() {
    let source = r#"
 @packed struct Packet { version: u8, id: u16, }
 @align(64) struct CacheLine { value: u64, }
 func raw_store(ptr: *mut i32, value: i32) {
 raw { *ptr = value; }
 println!(value);
 }
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    assert_eq!(parsed.program.types[0].attributes[0].name, "packed");
    assert_eq!(parsed.program.types[1].attributes[0].name, "align");
    let lp = lower::lower_program(&parsed.program, "silicon");
    assert!(lp.native, "{}", lp.reason);
    assert!(
        lp.module
            .functions
            .iter()
            .flat_map(|f| f.blocks.iter())
            .flat_map(|b| b.insts.iter())
            .any(|inst| matches!(inst, Inst::Store { .. }))
    );
}

#[test]
fn native_integer_widths_truncate_and_sign_extend_exactly() {
    let dir = tempdir("integer_widths");
    let input = dir.join("main.lt");
    fs::write(
        &input,
        r#"
 func main() {
 let a: u3 = 7;
 let b: u3 = 1;
 println!(a + b);
 let c: u12 = 4095;
 let d: u12 = 1;
 println!(c + d);
 let e: i3 = 3;
 let f: i3 = 1;
 println!(e + f);
 }
 "#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lightning"))
        .arg("run")
        .arg("--native")
        .arg(&input)
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "native run failed:\n{text}");
    let values: Vec<_> = text.lines().map(str::trim).collect();
    assert_eq!(
        values.iter().filter(|value| **value == "0").count(),
        2,
        "{text}"
    );
    assert!(values.iter().any(|value| *value == "-4"), "{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn small_constant_counted_loops_are_unrolled_before_cranelift_lowering() {
    let parsed = parser::parse(
        "func sum() -> i32 { let mut total = 0; for i in 0..4 { total += i; } return total; }",
    );
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let lowered = lower::lower_program(&parsed.program, "unrolled");
    assert!(lowered.native, "{}", lowered.reason);
    assert!(
        lowered
            .module
            .functions
            .iter()
            .flat_map(|function| &function.blocks)
            .all(|block| !block.label.contains("_loop")),
        "static loop should not produce loop CFG blocks"
    );
}

#[test]
fn native_f32x4_and_f32x8_fma_and_horizontal_sum_execute() {
    let dir = tempdir("simd_execution");
    let input = dir.join("main.lt");
    fs::write(
        &input,
        r#"
 func main() {
 let a: f32x4 = splat_f32x4(1.0);
 let b: f32x4 = splat_f32x4(2.0);
 let c = fma(a, b, a);
 println!(horizontal_sum(c));

 let d: f32x8 = splat_f32x8(1.0);
 let e: f32x8 = splat_f32x8(2.0);
 let f = fma(d, e, d);
 println!(horizontal_sum(f));
 }
 "#,
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_lightning"))
        .arg("run")
        .arg("--native")
        .arg(&input)
        .output()
        .unwrap();
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success(), "native SIMD run failed:\n{text}");
    assert!(text.lines().any(|line| line.trim() == "12"), "{text}");
    assert!(text.lines().any(|line| line.trim() == "24"), "{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn raw_pointer_loads_and_stores_lower_to_native_memory_operations() {
    let parsed = parser::parse(
        r#"
 func store(ptr: *mut i32, value: i32) {
 raw { *ptr = value; }
 }
 func load(ptr: *const i32) -> i32 {
 raw { let value = *ptr; }
 return value;
 }
 "#,
    );
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let lowered = lower::lower_program(&parsed.program, "raw_native");
    assert!(lowered.native, "{}", lowered.reason);
    assert!(
        lowered
            .module
            .functions
            .iter()
            .flat_map(|function| function.blocks.iter())
            .flat_map(|block| block.insts.iter())
            .any(|inst| matches!(inst, Inst::Load { .. }))
    );
    assert!(
        lowered
            .module
            .functions
            .iter()
            .flat_map(|function| function.blocks.iter())
            .flat_map(|block| block.insts.iter())
            .any(|inst| matches!(inst, Inst::Store { .. }))
    );
    let dir = tempdir("raw_native");
    let object = compile_module(&lowered.module, CodegenOptions::default(), &dir).unwrap();
    assert!(!object.bytes.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn automatic_mutable_chunk_dispatch_handles_odd_and_large_soa_batches() {
    for len in [1, 7, 13, 67, 20_001] {
        let mut values = vec![0u32; len];
        for_each_mut_chunk_auto(&mut values, 8, |chunk, _| {
            chunk.iter_mut().for_each(|value| *value += 1);
        });
        assert!(values.iter().all(|value| *value == 1), "length {len}");
    }

    let mut soa = ChaserSoA::new(20_001);
    soa.for_each_auto(|health, _| {
        health.iter_mut().for_each(|value| *value += 1.0);
    });
    assert!(soa.health().iter().all(|value| *value == 1.0));
}
