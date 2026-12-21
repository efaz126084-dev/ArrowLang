//! mutation-guided differential compiler fuzzer (`lightning fuzz`).
//! Boundary-value mutation + automatic delta-minimization; verifies 100%
//! identical stdout/exit codes between --native (Cranelift) and --turbo (C23).

use std::path::PathBuf;
use std::process::{Command, Stdio};

const BOUNDARY: &[&str] = &[
    "0",
    "-1",
    "1",
    "9223372036854775807",
    "-9223372036854775808",
    "2147483647",
    "-2147483648",
    "42",
    "100",
    "7",
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % (n.max(1) as u64)) as usize
    }
}

fn gen_program(rng: &mut Rng, idx: usize) -> String {
    let a = BOUNDARY[rng.pick(BOUNDARY.len())];
    let b = BOUNDARY[rng.pick(BOUNDARY.len())].trim_start_matches('-');
    let c = BOUNDARY[rng.pick(BOUNDARY.len())].trim_start_matches('-');
    let op_bits = rng.pick(8);
    let mut ops = String::new();
    if op_bits & 1 != 0 {
        ops.push_str(&format!(" println!({} + {});\n", a, b));
    }
    if op_bits & 2 != 0 {
        ops.push_str(&format!(" println!({} * {});\n", b, c));
    }
    if op_bits & 4 != 0 {
        ops.push_str(" let mut s = 0;\n for i in 0..5 { s += i; }\n println!(s);\n");
    }
    if ops.is_empty() {
        ops.push_str(&format!(" println!({});\n", a));
    }
    if idx % 17 == 0 {
        ops.push_str(
            " let v = vec_new(); vec_push(v, 3); vec_push(v, 4);\n println!(vec_sum(v));\n",
        );
    }
    if idx % 23 == 0 {
        ops.push_str(&format!(" println!({} ?? 99);\n", a));
    }
    format!("func main() {{\n{} println!({});\n}}\n", ops, a)
}

fn run_with(flag: &str, file: &PathBuf) -> (String, i32) {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("lightning"));
    let out = Command::new(&exe)
        .args(["run", flag])
        .arg(file)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output();
    match out {
        Ok(o) => {
            let code = o.status.code().unwrap_or(-1);
            let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
            // Strip turbo/native banner lines for comparison.
            s = s
                .lines()
                .filter(|l| {
                    !l.starts_with("turbo:")
                        && !l.starts_with("native:")
                        && !l.starts_with("cache hit:")
                        && !l.starts_with("freestanding:")
                })
                .collect::<Vec<_>>()
                .join("\n")
                .replace("\r", "");
            (s, code)
        }
        Err(e) => (format!("spawn error: {e}"), -1),
    }
}

/// Delta-minimization: try removing statements while the differential
/// failure persists; returns the smallest reproducer found.
fn delta_minimize(src: &str, fails: &dyn Fn(&str) -> bool) -> String {
    let mut lines: Vec<String> = src.lines().map(|s| s.to_string()).collect();
    let mut changed = true;
    while changed {
        changed = false;
        for i in (0..lines.len()).rev() {
            if lines[i].contains("func main") || lines[i].trim() == "}" {
                continue;
            }
            let mut cand = lines.clone();
            cand.remove(i);
            let text = cand.join("\n");
            if fails(&text) {
                lines = cand;
                changed = true;
            }
        }
    }
    lines.join("\n")
}

pub fn fuzz(iterations: usize, seed: u64) -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    let dir = std::env::temp_dir().join("arrow_fuzz");
    std::fs::create_dir_all(&dir)?;
    let mut failures = 0usize;
    for i in 0..iterations {
        let src = gen_program(&mut rng, i);
        let file = dir.join("case.lt");
        std::fs::write(&file, &src)?;
        let (out_n, code_n) = run_with("--native", &file);
        let (out_t, code_t) = run_with("--turbo", &file);
        if out_n != out_t || code_n != code_t {
            failures += 1;
            eprintln!(
                "fuzz: mismatch at iter {} (native=({},{}), turbo=({},{}))",
                i,
                out_n.replace('\n', "|"),
                code_n,
                out_t.replace('\n', "|"),
                code_t
            );
            let minimized = delta_minimize(&src, &|text: &str| {
                let f = dir.join("min.lt");
                if std::fs::write(&f, text).is_err() {
                    return false;
                }
                let (a, ca) = run_with("--native", &f);
                let (b, cb) = run_with("--turbo", &f);
                a != b || ca != cb
            });
            eprintln!(
                "fuzz: minimized reproducer ({} bytes):\n{}",
                minimized.len(),
                minimized
            );
            let repro = dir.join(format!("repro_{}.lt", i));
            let _ = std::fs::write(&repro, &minimized);
            eprintln!("fuzz: wrote {}", repro.display());
            if failures >= 5 {
                break;
            }
        }
        if iterations > 0 && (i + 1) % 50 == 0 {
            println!(
                "fuzz: {}/{} iterations, {} mismatch(es)",
                i + 1,
                iterations,
                failures
            );
        }
    }
    println!(
        "fuzz complete: {} iterations, {} mismatch(es)",
        iterations, failures
    );
    if failures > 0 {
        return Err(format!("fuzz found {} native/turbo differentials", failures).into());
    }
    Ok(())
}
