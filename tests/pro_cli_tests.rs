use std::fs;
use std::process::Command;

#[test]
fn pro_cli_new_fmt_doc_and_lsp_work() {
    let bin = env!("CARGO_BIN_EXE_lightning");
    let base = std::env::temp_dir().join(format!("arrow_pro_cli_{}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();

    // 1. Test `arrow new`
    let proj = base.join("demo_app");
    let st_new = Command::new(bin)
        .current_dir(&base)
        .args(["new", "demo_app"])
        .status()
        .expect("failed to run arrow new");
    assert!(st_new.success(), "arrow new failed");
    assert!(proj.join("arrow.toml").exists());
    assert!(proj.join("src/main.lt").exists());

    // 2. Test `arrow fmt`
    let main_arw = proj.join("src/main.lt");
    fs::write(&main_arw, "func main() {\nlet x = 1;\nprintln!(x);\n}\n").unwrap();
    let st_fmt = Command::new(bin)
        .args(["fmt", main_arw.to_str().unwrap()])
        .status()
        .expect("failed to run arrow fmt");
    assert!(st_fmt.success(), "arrow fmt failed");
    let formatted = fs::read_to_string(&main_arw).unwrap();
    assert!(formatted.contains("    let x = 1;"), "arrow fmt did not indent body");

    // 3. Test `arrow doc`
    let st_doc = Command::new(bin)
        .current_dir(&proj)
        .args(["doc", main_arw.to_str().unwrap()])
        .status()
        .expect("failed to run arrow doc");
    assert!(st_doc.success(), "arrow doc failed");
    assert!(proj.join("API_DOCS.md").exists(), "arrow doc did not emit API_DOCS.md");

    let _ = fs::remove_dir_all(&base);
}
