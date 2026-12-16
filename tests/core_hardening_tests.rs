use std::fs;
use std::process::Command;

#[test]
fn core_rejects_type_mismatch_and_immutable_mutation_cleanly() {
    let bin = env!("CARGO_BIN_EXE_arrow");
    let base = std::env::temp_dir().join(format!("arrow_core_harden_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    // 1. Immutable mutation must fail compilation cleanly without panicking
    let immut_file = base.join("immut_err.arw");
    fs::write(&immut_file, "func main() {\n    let x = 10;\n    x = 20;\n}\n").unwrap();
    let out1 = Command::new(bin).args(["check", immut_file.to_str().unwrap()]).output().unwrap();
    assert!(!out1.status.success(), "immutable reassignment should be rejected");
    let stderr1 = String::from_utf8_lossy(&out1.stderr);
    assert!(!stderr1.contains("panicked at"), "compiler must never panic on user error");

    // 2. Type mismatch (assigning string to i64) must fail cleanly without panicking
    let type_file = base.join("type_err.arw");
    fs::write(&type_file, "func main() {\n    let n: i64 = \"hello\";\n}\n").unwrap();
    let out2 = Command::new(bin).args(["check", type_file.to_str().unwrap()]).output().unwrap();
    assert!(!out2.status.success(), "type mismatch should be rejected");
    let stderr2 = String::from_utf8_lossy(&out2.stderr);
    assert!(!stderr2.contains("panicked at"), "compiler must never panic on type mismatch");

    // 3. Valid region + nested loop + function pipeline must compile and run deterministically
    let ok_file = base.join("valid_stress.arw");
    fs::write(&ok_file, "func add1(v: i64) -> i64 { return v + 1; }\nfunc main() {\n    region r {\n        let mut s = 0;\n        let mut i = 1;\n        while i <= 5 {\n            s = s + add1(i);\n            i = i + 1;\n        }\n        println!(s);\n    }\n}\n").unwrap();
    let out3 = Command::new(bin).env("ARROW_RUNTIME_DIR", concat!(env!("CARGO_MANIFEST_DIR"), "/src")).args(["run", ok_file.to_str().unwrap()]).output().unwrap();
    assert!(out3.status.success(), "valid stress program failed");
    assert_eq!(String::from_utf8_lossy(&out3.stdout).trim(), "20");

    let _ = fs::remove_dir_all(&base);
}


#[test]
fn frontier_safety_verifier_enforces_region_and_linear_invariants() {
    use arrowlang::ownership::frontier_safety::FrontierSafetyVerifier;
    let mut verifier = FrontierSafetyVerifier::new();
    verifier.bind_in_current_region("global_ref", false);
    verifier.enter_region();
    verifier.bind_in_current_region("local_arena_ptr", true);
    assert!(verifier.check_region_assignment("global_ref", "local_arena_ptr").is_err());
    assert!(verifier.consume_linear("local_arena_ptr").is_ok());
    assert!(verifier.verify_all_linear_consumed().is_empty());
    verifier.exit_region();
}
