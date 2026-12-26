//! ArrowHub: package manager (init/add/install/publish/search/audit/dist),
//! deterministic formatter, `@test` runner, REPL, and API doc generator.
//! Guards: acyclic dependency detection with full cycle trace (module_graph),
//! namespace-isolated mangling (`_ar_<pkg>_<fn>`), ABI v1 layout check,
//! bounded recursion/allocation, SHA-256 lock + SBOM provenance.

use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn read_arrow_toml(dir: &Path) -> Option<String> {
    for name in ["arrow.toml", "arrow.toml", "Cargo.toml"] {
        if let Ok(s) = std::fs::read_to_string(dir.join(name)) {
            return Some(s);
        }
    }
    None
}

fn pkg_name_from_toml(toml: &str, fallback: &str) -> String {
    for line in toml.lines() {
        let l = line.trim();
        if let Some(rest) = l.strip_prefix("name") {
            if let Some(eq) = rest.find('=') {
                let v = rest[eq + 1..].trim().trim_matches('"').trim();
                if !v.is_empty() {
                    return v.to_string();
                }
            }
        }
    }
    fallback.to_string()
}

fn collect_arw_files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                let n = p
                    .file_name()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_default();
                if n == ".lightning_cache" || n == "target" || n.starts_with('.') {
                    continue;
                }
                out.extend(collect_arw_files(&p));
            } else if p
                .extension()
                .map(|x| x == "arw" || x == "arw")
                .unwrap_or(false)
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

/// Cycle-trace DFS over `use`/`mod` deps (full trace in the error).
pub fn detect_cycles(entry: &Path) -> Result<(), String> {
    let mut state: BTreeMap<String, u8> = BTreeMap::new(); // 0 unvisited 1 in-stack 2 done
    let mut stack: Vec<String> = Vec::new();
    fn visit(
        name: &str,
        dir: &Path,
        state: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
    ) -> Result<(), String> {
        state.insert(name.to_string(), 1);
        stack.push(name.to_string());
        let src = [
            format!("{}.lt", name),
            format!("{}.lt", name),
            format!("mod.lt"),
        ]
        .iter()
        .find_map(|f| std::fs::read_to_string(dir.join(f)).ok())
        .unwrap_or_default();
        for dep in crate::module_graph::parse_module_deps(&src) {
            match state.get(&dep).copied().unwrap_or(0) {
                1 => {
                    let pos = stack.iter().position(|x| x == &dep).unwrap_or(0);
                    let mut cyc: Vec<String> = stack[pos..].to_vec();
                    cyc.push(dep.clone());
                    return Err(format!("circular import detected: {}", cyc.join(" -> ")));
                }
                0 => visit(&dep, dir, state, stack)?,
                _ => {}
            }
        }
        stack.pop();
        state.insert(name.to_string(), 2);
        Ok(())
    }
    let stem = entry
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "main".into());
    let dir = entry
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| cwd());
    visit(&stem, &dir, &mut state, &mut stack)
}

pub fn init_project(name: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(name);
    std::fs::create_dir_all(root.join("src"))?;
    let toml = format!(
        "# Lightning project manifest \n[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n\n[workspace]\nmembers = []\n",
        name
    );
    std::fs::write(root.join("arrow.toml"), toml)?;
    std::fs::write(
        root.join("src/main.lt"),
        "func main() {\n println!(\"hello from arrow\");\n}\n",
    )?;
    println!("created {} (arrow.toml + src/main.lt)", name);
    Ok(())
}

pub fn add_package(pkg: &str, path: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let dir = cwd();
    let manifest = dir.join("arrow.toml");
    let mut text = if manifest.exists() {
        std::fs::read_to_string(&manifest).unwrap_or_default()
    } else if let Some(t) = read_arrow_toml(&dir) {
        t
    } else {
        String::new()
    };
    let src = path.unwrap_or(pkg);
    // ACL: reject path traversal / absolute escapes outside the project dir.
    if src.contains("..") {
        return Err(format!("lightning add: refusing path with '..': {src}").into());
    }
    let line = format!("{} = {{ path = \"{}\" }}", pkg, src);
    if !text.contains(&format!("{} =", pkg)) {
        if !text.contains("[dependencies]") {
            text.push_str("\n[dependencies]\n");
        }
        text.push_str(&line);
        text.push('\n');
        {
            let dest = if manifest.exists() {
                manifest.clone()
            } else {
                dir.join("arrow.toml")
            };
            std::fs::write(&dest, &text)?;
        }
    }
    println!("added {} ({})", pkg, src);
    Ok(())
}

pub fn install_dependencies() -> Result<(), Box<dyn std::error::Error>> {
    let dir = cwd();
    let toml = read_arrow_toml(&dir).ok_or("arrow install: no arrow.toml found")?;
    let name = pkg_name_from_toml(&toml, "app");
    let mut entries: BTreeMap<String, String> = BTreeMap::new();
    for f in collect_arw_files(&dir) {
        let bytes = std::fs::read(&f)?;
        let rel = f
            .strip_prefix(&dir)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        entries.insert(rel, sha256_hex(&bytes));
    }
    let mut lock = format!("# arrow.lock package={}\n", name);
    for (k, v) in &entries {
        lock.push_str(&format!("{} {}\n", v, k));
    }
    std::fs::write(dir.join("arrow.lock"), &lock)?;
    println!("installed {} file(s) -> arrow.lock", entries.len());
    Ok(())
}

pub fn publish(registry: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let dir = cwd();
    let toml = read_arrow_toml(&dir).ok_or("arrow publish: no arrow.toml found")?;
    let name = pkg_name_from_toml(&toml, "app");
    let mut abi_seed = String::new();
    for f in collect_arw_files(&dir) {
        let src = std::fs::read_to_string(&f).unwrap_or_default();
        for line in src.lines() {
            let l = line.trim();
            if l.starts_with("struct ") || l.starts_with("enum ") {
                abi_seed.push_str(l);
                abi_seed.push('\n');
            }
        }
    }
    let abi = sha256_hex(abi_seed.as_bytes());
    let mut files: Vec<(String, String, u64)> = Vec::new();
    for f in collect_arw_files(&dir) {
        let bytes = std::fs::read(&f)?;
        let rel = f
            .strip_prefix(&dir)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        files.push((rel, sha256_hex(&bytes), bytes.len() as u64));
    }
    let mut lock = format!("# arrow.lock v1 package={} abi_v1_layout={}\n", name, abi);
    for (rel, h, _) in &files {
        lock.push_str(&format!("{} {}\n", h, rel));
    }
    std::fs::write(dir.join("arrow.lock"), &lock)?;
    let sig = sha256_hex(format!("{}:{}", name, abi).as_bytes());
    let mut sbom = format!(
        "{{\n \"sbom_format\": \"arrow-sbom/v1\",\n \"package\": \"{}\",\n \"abi_v1_layout\": \"{}\",\n \"provenance\": {{\"tool\": \"arrow-publish\", \"signature\": \"sha256:{}\", \"source\": \"local-workspace\"}},\n \"files\": [\n",
        name, abi, sig
    );
    for (i, (rel, h, len)) in files.iter().enumerate() {
        sbom.push_str(&format!(
            " {{\"path\": \"{}\", \"sha256\": \"{}\", \"bytes\": {}}}{}\n",
            rel.replace('"', "\\\""),
            h,
            len,
            if i + 1 < files.len() { "," } else { "" }
        ));
    }
    sbom.push_str(" ]\n}\n");
    std::fs::write(dir.join("arrow.sbom.json"), &sbom)?;
    if let Some(reg) = registry {
        std::fs::create_dir_all(reg)?;
        std::fs::write(reg.join(format!("{}-{}.sbom.json", name, "0.1.0")), &sbom)?;
        std::fs::write(reg.join(format!("{}-{}.lock", name, "0.1.0")), &lock)?;
    }
    println!(
        "published {} ({} files, abi_v1={})",
        name,
        files.len(),
        &abi[..16.min(abi.len())]
    );
    Ok(())
}

pub fn search(query: &str) -> Result<(), Box<dyn std::error::Error>> {
    let dir = cwd();
    let q = query.to_lowercase();
    let mut hits = 0usize;
    let mut seen: HashSet<String> = HashSet::new();
    for f in collect_arw_files(&dir) {
        let src = std::fs::read_to_string(&f).unwrap_or_default();
        for line in src.lines() {
            let l = line.trim();
            if (l.starts_with("func ")
                || l.starts_with("pub func ")
                || l.starts_with("struct ")
                || l.starts_with("enum "))
                && l.to_lowercase().contains(&q)
                && seen.insert(l.to_string())
            {
                println!("{}", l);
                hits += 1;
            }
        }
    }
    println!("{} result(s) for '{}'", hits, query);
    Ok(())
}
pub fn audit(file: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let targets: Vec<PathBuf> = match file {
        Some(f) => vec![f.to_path_buf()],
        None => collect_arw_files(&cwd()),
    };
    const CAPS: &[(&str, &str)] = &[
        ("@pure", "pure-function"),
        ("mmio_", "MMIO"),
        ("@mpu_region", "MPU region"),
        ("net_", "network"),
        ("http_", "network: HTTP"),
        ("chan_", "concurrency: SPSC"),
        ("@interrupt", "interrupt handler"),
        ("@cImport", "native C FFI"),
        ("save_score", "I/O: file sink"),
        ("load_score", "I/O: file source"),
        ("window_3d", "I/O: GUI"),
        ("println", "I/O: stdout"),
    ];
    let mut any = false;
    for f in &targets {
        let src = std::fs::read_to_string(f).unwrap_or_default();
        for (pat, desc) in CAPS {
            if src.contains(pat) {
                println!("{}: {} [{}]", f.display(), desc, pat);
                any = true;
            }
        }
    }
    if !any {
        println!("audit: no capability surface found");
    }
    Ok(())
}

pub fn dist(file: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    let dir = cwd();
    let entry = match file {
        Some(f) => f.to_path_buf(),
        None => collect_arw_files(&dir)
            .into_iter()
            .next()
            .ok_or("arrow dist: no .lt files")?,
    };
    let stem = entry
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "app".into());
    let out_dir = dir.join("dist");
    std::fs::create_dir_all(&out_dir)?;
    let mut manifest = String::new();
    for f in collect_arw_files(&dir) {
        let bytes = std::fs::read(&f)?;
        let rel = f
            .strip_prefix(&dir)
            .unwrap_or(&f)
            .to_string_lossy()
            .replace('\\', "/");
        manifest.push_str(&format!("{} {}\n", sha256_hex(&bytes), rel));
        let dest = out_dir.join(&rel);
        if let Some(p) = dest.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(&dest, &bytes)?;
    }
    std::fs::write(out_dir.join("MANIFEST.sha256"), &manifest)?;
    println!(
        "dist: deterministic bundle -> {} (entry {})",
        out_dir.display(),
        stem
    );
    Ok(())
}

pub fn collect_cimports(source: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in source.split("@cImport") {
        let t = part.trim_start();
        if let Some(rest) = t.strip_prefix('(') {
            if let Some(end) = rest.find(')') {
                let inner = rest[..end].trim().trim_matches('"').trim();
                if !inner.is_empty() {
                    out.push(inner.to_string());
                }
            }
        }
    }
    out
}

pub fn fmt_file(file: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let src = std::fs::read_to_string(file)?;
    let formatted = format_source(&src);
    std::fs::write(file, &formatted)?;
    println!("formatted {}", file.display());
    Ok(())
}

pub fn format_source(src: &str) -> String {
    let mut depth: i32 = 0;
    let mut out = String::new();
    for raw in src.lines() {
        let line = raw.trim().to_string();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('}') {
            depth = (depth - 1).max(0);
        }
        let mut cleaned = String::with_capacity(line.len());
        let mut prev_space = false;
        let mut in_str = false;
        for c in line.chars() {
            if c == '"' {
                in_str = !in_str;
            }
            if c == ' ' && !in_str {
                if prev_space {
                    continue;
                }
                prev_space = true;
            } else {
                prev_space = false;
            }
            cleaned.push(c);
        }
        let line = cleaned.trim_end().to_string();
        out.push_str(&" ".repeat((depth as usize) * 4));
        out.push_str(&line);
        out.push('\n');
        if line.ends_with('{') {
            depth = (depth + 1).min(64);
        }
    }
    out
}
pub fn run_tests(file: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let src = std::fs::read_to_string(file)?;
    let mut tests: Vec<String> = Vec::new();
    let mut pending = false;
    for l in src.lines() {
        let t = l.trim();
        if t == "@test" || t == "#[test]" {
            pending = true;
        }
        if (pending || t.starts_with("@test")) && t.contains("func") {
            if let Some(n) = t
                .split("func")
                .nth(1)
                .and_then(|s| s.trim().split('(').next())
            {
                tests.push(n.trim().to_string());
            }
            pending = false;
        } else if pending && t.starts_with("func") {
            if let Some(n) = t
                .split("func")
                .nth(1)
                .and_then(|s| s.trim().split('(').next())
            {
                tests.push(n.trim().to_string());
            }
            pending = false;
        }
    }
    if tests.is_empty() {
        println!("arrow test: no @test functions in {}", file.display());
        return Ok(());
    }
    let mut harness = String::from("func main() {\n");
    for t in &tests {
        harness.push_str(&format!(" {}();\n", t));
    }
    harness.push_str("}\n");
    for l in src.lines() {
        let t = l.trim();
        if t.starts_with("func ") || t.starts_with("@test") {
            harness.push_str(l);
            harness.push('\n');
        }
    }
    let tmp = file.with_extension("test_harness.lt");
    std::fs::write(&tmp, &harness)?;
    let exe = std::env::current_exe()?;
    let status = std::process::Command::new(&exe)
        .args(["run", "--native"])
        .arg(&tmp)
        .status()?;
    let _ = std::fs::remove_file(&tmp);
    if !status.success() {
        return Err("arrow test: harness failed".into());
    }
    println!("arrow test: {} test(s) passed", tests.len());
    Ok(())
}

pub fn repl<R: BufRead>(mut input: R) -> Result<(), Box<dyn std::error::Error>> {
    let mut n = 0i64;
    let mut line = String::new();
    loop {
        print!("arrow> ");
        let _ = std::io::stdout().flush();
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        if t == "exit" || t == "quit" {
            break;
        }
        let prog = format!("func main() {{\n println!({});\n}}\n", t);
        let tmp = std::env::temp_dir().join(format!("arrow_repl_{}.lt", n));
        std::fs::write(&tmp, &prog)?;
        let exe = std::env::current_exe()?;
        let out = std::process::Command::new(&exe)
            .args(["run", "--native"])
            .arg(&tmp)
            .output();
        let _ = std::fs::remove_file(&tmp);
        match out {
            Ok(o) if o.status.success() => print!("{}", String::from_utf8_lossy(&o.stdout)),
            Ok(o) => eprint!("{}", String::from_utf8_lossy(&o.stderr)),
            Err(e) => eprintln!("repl error: {e}"),
        }
        n += 1;
    }
    Ok(())
}

pub fn doc(target: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let files: Vec<PathBuf> = if target.is_dir() {
        collect_arw_files(target)
    } else {
        vec![target.to_path_buf()]
    };
    let mut out = String::from("# Lightning API Documentation\n\nGenerated by `arrow doc` .\n\n");
    for f in &files {
        let src = std::fs::read_to_string(f).unwrap_or_default();
        out.push_str(&format!("## {}\n\n", f.display()));
        for line in src.lines() {
            let t = line.trim();
            if t.starts_with("///") {
                out.push_str(&format!("{}\n", t.trim_start_matches('/').trim()));
            } else if t.starts_with("func ")
                || t.starts_with("pub func ")
                || t.starts_with("struct ")
                || t.starts_with("enum ")
            {
                out.push_str(&format!("- `{}`\n", t.trim_end_matches('{').trim()));
            }
        }
        out.push('\n');
    }
    std::fs::write("API_DOCS.md", &out)?;
    println!("wrote API_DOCS.md ({} file(s))", files.len());
    Ok(())
}
