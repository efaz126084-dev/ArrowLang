use std::{path::PathBuf, process::Command};

fn arrow() -> &'static str {
    env!("CARGO_BIN_EXE_lightning")
}

fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
}

fn run_arrow(args: &[&str]) -> (bool, String) {
    let output = Command::new(arrow())
        .args(args)
        .output()
        .expect("arrow should start");
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    (output.status.success(), text.replace("\r\n", "\n"))
}

#[test]
fn runnable_examples_check_and_execute() {
    // (file, marker line the program prints)
    for (name, output_marker) in [
        ("hello.lt", "42\n42\n3"),
        ("memory_regions.lt", "0\n2\n0"),
        ("turbo_simd.lt", "42\n300\n15\n30\n99\n7\n14\n6"),
        ("async_http.lt", "42"),
        ("baremetal_mmio.lt", "42"),
        ("gpu_compute.lt", "19\n50"),
        ("scientific_math.lt", "42"),
    ] {
        let file = example(name);
        let file_arg = file.to_str().expect("example path should be UTF-8");
        let (check_ok, check_output) = run_arrow(&["check", file_arg]);
        assert!(check_ok, "{name} failed check:\n{check_output}");

        let (run_ok, run_output) = run_arrow(&["run", file_arg]);
        assert!(run_ok, "{name} failed to run:\n{run_output}");
        assert!(
            run_output.contains(output_marker),
            "{name} did not print expected output:\n{run_output}"
        );
    }
}

// print-macro transpilation tests were removed with the Rust
// transpiler. The native contract: print calls lower (or reject cleanly)
// without panicking; formatting-string multi-arg forms are unsupported.
#[test]
fn print_calls_lower_or_reject_cleanly() {
    for source in [
        "func main() { println!(42); }",
        "func main() { println(\"hello\"); }",
        "func main() { print(\"value = {}\", 42); }",
    ] {
        let parsed = lightning::parser::parse(source);
        assert!(parsed.errors.is_empty(), "{source}: {:?}", parsed.errors);
        let _ = lightning::lower::lower_program(&parsed.program, "prints");
    }
}
