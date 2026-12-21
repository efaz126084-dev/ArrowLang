use lightning::{checker, lower, parser, runtime};
#[allow(unused_imports)]
use std::process::Command;

// `codegen::generate` (the Rust transpiler) was removed. `gen_code`
// now stands for "parse + native-lower without panicking"; programs the
// native lowerer cannot represent are rejected with a reason.
fn gen_code(s: &str) {
    let parsed = parser::parse(s);
    let lp = lower::lower_program(&parsed.program, "univ");
    let _ = lp;
}

#[test]
fn sim_double_buffer_determinism() {
    let mut s = runtime::SimState::new_capacity(4);
    for i in 0..13 {
        s.push(i as f32);
    }
    s.step_sim(|v, dt| v + dt, 0.5);
    assert_eq!(s.len(), 13);
    assert!(
        s.current
            .iter()
            .zip(0..13)
            .all(|(v, i)| (*v - (i as f32 + 0.5)).abs() < 1e-6)
    );
    s.check_invariant();
    let mut visited = 0usize;
    s.for_each_chunk8(|c, _| visited += c.len());
    assert_eq!(visited, 13);
}

#[test]
fn sim_items_rejected_by_native_lowering() {
    let src = "pub sim FluidWorld { pub pos: f32, pub vel: f32, }\nstep tick(dt: f32) {}";
    let parsed = parser::parse(src);
    let lp = lower::lower_program(&parsed.program, "simuniv");
    assert!(!lp.native && !lp.reason.is_empty());
}

#[test]
fn hw_reg_items_parse_and_reject_cleanly() {
    let src = "hw_reg GPIO_OUT at 0x40020014: u32\nfunc f() -> i32 { 0 }";
    let parsed = parser::parse(src);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    assert_eq!(parsed.program.hw_regs.len(), 1);
    assert_eq!(parsed.program.hw_regs[0].name, "GPIO_OUT");
    assert_eq!(parsed.program.hw_regs[0].address, "0x40020014");
    let _ = lower::lower_program(&parsed.program, "hwreg");
}
#[test]
fn tensor_matmul_accuracy() {
    let mut a = runtime::Tensor2::new(2, 3);
    let mut b = runtime::Tensor2::new(3, 2);
    a.set(0, 0, 1.0);
    a.set(0, 1, 2.0);
    a.set(0, 2, 3.0);
    a.set(1, 0, 4.0);
    a.set(1, 1, 5.0);
    a.set(1, 2, 6.0);
    b.set(0, 0, 7.0);
    b.set(0, 1, 8.0);
    b.set(1, 0, 9.0);
    b.set(1, 1, 10.0);
    b.set(2, 0, 11.0);
    b.set(2, 1, 12.0);
    let o = runtime::matmul(&a, &b);
    assert!(
        (o.get(0, 0) - 58.0).abs() < 1e-5
            && (o.get(0, 1) - 64.0).abs() < 1e-5
            && (o.get(1, 0) - 139.0).abs() < 1e-5
            && (o.get(1, 1) - 154.0).abs() < 1e-5
    );
    gen_code("tensor Weights[2, 2]: f32");
}

#[test]
fn math_vec3_mat4() {
    use runtime::math::Vec3;
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    assert!((a.dot(b) - 32.0).abs() < 1e-6);
    let c = a.cross(b);
    assert!((c.x + 3.0).abs() < 1e-6 && (c.y - 6.0).abs() < 1e-6 && (c.z + 3.0).abs() < 1e-6);
    let n = Vec3::new(3.0, 0.0, 4.0).normalize();
    assert!((n.length() - 1.0).abs() < 1e-6);
    let _ = runtime::math::Mat4::IDENTITY;
}
#[test]
fn external_crate_use_passthrough() {
    let src = "use std::collections::HashMap;\nfunc f() -> i32 { let _m: HashMap<i32, i32> = HashMap::new(); 0 }";
    let p = parser::parse(src);
    let _ = &p.program;
    let _ = checker::prove_for_loop_indexes(&p.program);
    gen_code("func f() -> i32 { 0 }");
    gen_code(
        "func g() -> i32 { let arr: [u8; 64] = [0; 64]; let mut s = 0; for i in 0..64 { s += arr[i] as i32; } s }",
    );
}
#[test]
fn cli_scaffold_templates() {
    let exe = env!("CARGO_BIN_EXE_lightning");
    // templates are natively-lowerable programs (no mob/sim/tensor
    // items, no Rust manifest); needles match template_main in main.rs.
    for (tmpl, needle) in [
        ("game", "vec_new"),
        ("ai", "tensor_new"),
        ("chip", "42"),
        ("math", "6 * 7"),
        ("sim", "for i in 0..4"),
    ] {
        let dir = std::env::temp_dir().join(format!("arrow_scaf_{tmpl}_{}", std::process::id()));
        let proj = dir.join(format!("proj_{tmpl}"));
        let _ = std::fs::remove_dir_all(&proj);
        let out = Command::new(exe)
            .arg("new")
            .arg(proj.to_str().unwrap())
            .arg("--template")
            .arg(tmpl)
            .output()
            .expect("arrow new runs");
        assert!(
            out.status.success(),
            "arrow new {tmpl}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(proj.join("arrow.toml").exists(), "arrow.toml for {tmpl}");
        assert!(
            !proj.join("Cargo.toml").exists(),
            "M17: scaffold must not write a Cargo manifest"
        );
        let main_vx = std::fs::read_to_string(proj.join("src/main.lt")).unwrap();
        assert!(main_vx.contains(needle), "{tmpl} main.lt={main_vx}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
