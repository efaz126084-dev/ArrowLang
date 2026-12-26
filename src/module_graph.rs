//! Module dependency graph: transitive SHA-256 incremental cache.
//! Key = SHA256(source ‖ target ‖ radix ‖ opt ‖ version ‖ sorted dep keys).

use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

pub const VCACHE_VERSION: &str = "2";

/// Stamp of the running compiler binary (`lightning.exe`): its `Metadata::modified()`
/// time plus length. Hashed into every cache key, so recompiling `lightning.exe`
/// automatically invalidates stale `.lightning_cache` objects. Falls back to a
/// version-only stamp if the executable metadata is unavailable.
pub fn compiler_stamp() -> String {
    // edge fix: the stamp must agree between `lightning.exe` (which writes
    // cache objects) and test binaries linking this library (which probe
    // them). Search ancestors of the running exe for `lightning.exe`/`lightning.exe`
    // (target/<triple>/debug|release) and stamp from the newest found;
    // otherwise fall back to the running exe itself.
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        // audit fix: only stamp from a compiler binary named
        // arrow/arrow. The running exe may be a test harness (deps/*.exe),
        // whose fresh mtime otherwise wins the max and desynchronizes
        // cache keys between the library probe and the lightning.exe writer.
        let is_compiler = exe
            .file_name()
            .map(|n| n == "lightning.exe" || n == "lightning.exe" || n == "lightning" || n == "lightning")
            .unwrap_or(false);
        if is_compiler {
            candidates.push(exe.clone());
        }
        let mut dir = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..8 {
            let Some(d) = dir else { break };
            for cand in [
                d.join("lightning.exe"),
                d.join("lightning.exe"),
                d.join("debug/lightning.exe"),
                d.join("release/lightning.exe"),
            ] {
                if cand.exists() {
                    candidates.push(cand);
                }
            }
            dir = d.parent().map(|p| p.to_path_buf());
        }
    }
    let mut best: Option<(u128, u64)> = None;
    for cand in &candidates {
        if let Ok(meta) = std::fs::metadata(cand) {
            let nanos = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let len = meta.len();
            let key = (nanos, len);
            if best.map_or(true, |b| key > b) {
                best = Some(key);
            }
        }
    }
    match best {
        Some((nanos, len)) => format!("{nanos}:{len}"),
        None => "unknown".to_string(),
    }
}

#[derive(Debug, Clone)]
pub struct ModuleNode {
    pub path: PathBuf,
    pub name: String,
    pub source: String,
    pub deps: Vec<String>,
    pub key: [u8; 32],
}

pub struct ModuleGraph {
    pub nodes: HashMap<String, ModuleNode>,
    /// topo order, dependencies first
    pub order: Vec<String>,
}

fn hex(bytes: &[u8; 32]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn compute_key(
    source: &str,
    target: &str,
    radix: &str,
    opt: u8,
    dep_keys: &[[u8; 32]],
) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"arrow-module-v2\0");
    h.update(VCACHE_VERSION.as_bytes());
    h.update(b"\0");
    h.update(compiler_stamp().as_bytes());
    h.update(b"\0");
    h.update(source.as_bytes());
    h.update(b"\0");
    h.update(target.as_bytes());
    h.update(b"\0");
    h.update(radix.as_bytes());
    h.update(b"\0");
    h.update([opt]);
    let mut sorted: Vec<[u8; 32]> = dep_keys.to_vec();
    sorted.sort();
    for k in &sorted {
        h.update(k);
    }
    let out = h.finalize();
    let mut arr = [0u8; 32];
    arr.copy_from_slice(&out);
    arr
}

impl ModuleGraph {
    pub fn single(path: &Path, source: String, target: &str, radix: &str, opt: u8) -> Self {
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "main".into());
        let key = compute_key(&source, target, radix, opt, &[]);
        let mut nodes = HashMap::new();
        nodes.insert(
            name.clone(),
            ModuleNode {
                path: path.to_path_buf(),
                name: name.clone(),
                source,
                deps: vec![],
                key,
            },
        );
        ModuleGraph {
            nodes,
            order: vec![name],
        }
    }

    pub fn discover(entry: &Path, target: &str, radix: &str, opt: u8) -> Result<Self, String> {
        let entry_src =
            std::fs::read_to_string(entry).map_err(|e| format!("read {}: {e}", entry.display()))?;
        let mut queue: VecDeque<PathBuf> = VecDeque::new();
        queue.push_back(entry.to_path_buf());
        let mut seen: HashSet<PathBuf> = HashSet::new();
        let mut raw: HashMap<String, (PathBuf, String, Vec<String>)> = HashMap::new();
        while let Some(p) = queue.pop_front() {
            if !seen.insert(p.clone()) {
                continue;
            }
            let source = if p == *entry {
                entry_src.clone()
            } else {
                std::fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?
            };
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "main".into());
            let deps = parse_module_deps(&source);
            for d in &deps {
                if let Some(dp) = resolve_dep(&p, d) {
                    queue.push_back(dp);
                }
            }
            raw.insert(name, (p.clone(), source, deps));
        }
        let mut names: Vec<String> = raw.keys().cloned().collect();
        names.sort();
        let mut dep_names: HashMap<String, Vec<String>> = HashMap::new();
        for (n, (p, _s, deps)) in &raw {
            let mut dn = Vec::new();
            for d in deps {
                if let Some(dp) = resolve_dep(p, d) {
                    if let Some(stem) = dp.file_stem() {
                        dn.push(stem.to_string_lossy().into_owned());
                    }
                }
            }
            dep_names.insert(n.clone(), dn);
        }
        let order = topo_sort(&names, &dep_names)?;
        let mut key_of: HashMap<String, [u8; 32]> = HashMap::new();
        for n in &order {
            let (_p, source, _deps) = &raw[n];
            let dk: Vec<[u8; 32]> = dep_names[n]
                .iter()
                .filter_map(|d| key_of.get(d).copied())
                .collect();
            let k = compute_key(source, target, radix, opt, &dk);
            key_of.insert(n.clone(), k);
        }
        let mut nodes: HashMap<String, ModuleNode> = HashMap::new();
        for (n, (p, source, deps)) in raw {
            let key = key_of[&n];
            nodes.insert(
                n.clone(),
                ModuleNode {
                    path: p,
                    name: n,
                    source,
                    deps: deps.clone(),
                    key,
                },
            );
        }
        Ok(ModuleGraph { nodes, order })
    }

    pub fn cache_dir_for(cache_root: &Path) -> PathBuf {
        cache_root.join(".lightning_cache").join("obj")
    }

    pub fn cached_object(&self, name: &str, target: &str, root: &Path) -> Option<PathBuf> {
        let p = self.object_path(name, target, root);
        if p.exists() { Some(p) } else { None }
    }

    pub fn object_path(&self, name: &str, target: &str, root: &Path) -> PathBuf {
        let node = &self.nodes[name];
        let dir = Self::cache_dir_for(root);
        let ext = if target.contains("wasm") {
            "wasm"
        } else if target.contains("windows") {
            "obj"
        } else {
            "o"
        };
        dir.join(format!("{}_{}.{}", node.name, hex(&node.key), ext))
    }
}

fn topo_sort(names: &[String], deps: &HashMap<String, Vec<String>>) -> Result<Vec<String>, String> {
    let mut indeg: HashMap<String, usize> = HashMap::new();
    let mut dependents: HashMap<String, Vec<String>> = HashMap::new();
    for n in names {
        indeg.insert(n.clone(), 0);
    }
    for n in names {
        if let Some(ds) = deps.get(n) {
            for d in ds {
                if indeg.contains_key(d) {
                    dependents.entry(d.clone()).or_default().push(n.clone());
                    if let Some(e) = indeg.get_mut(n) {
                        *e += 1;
                    }
                }
            }
        }
    }
    let mut q: VecDeque<String> = VecDeque::new();
    let mut sorted_names: Vec<String> = names.to_vec();
    sorted_names.sort();
    for n in &sorted_names {
        if indeg[n] == 0 {
            q.push_back(n.clone());
        }
    }
    let mut out = Vec::new();
    while let Some(n) = q.pop_front() {
        out.push(n.clone());
        let mut nexts = dependents.get(&n).cloned().unwrap_or_default();
        nexts.sort();
        for m in nexts {
            let Some(e) = indeg.get_mut(&m) else { continue };
            *e = e.saturating_sub(1);
            if *e == 0 {
                q.push_back(m);
            }
        }
    }
    if out.len() != names.len() {
        let mut remaining: Vec<String> =
            names.iter().filter(|n| !out.contains(n)).cloned().collect();
        remaining.sort();
        return Err(format!(
            "import cycle detected among: {}",
            remaining.join(", ")
        ));
    }
    Ok(out)
}

pub fn parse_module_deps(source: &str) -> Vec<String> {
    // Token scan (not line-based): `use <ident>` / `mod <ident>` may share a
    // line with other code. For `use a::b::c`, the module is the first segment.
    let is_ident_start = |c: char| c.is_ascii_lowercase() || c == '_';
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let toks: Vec<&str> = source
        .split(|c: char| !is_ident(c) && c != ':')
        .filter(|s| !s.is_empty())
        .collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        let t = toks[i];
        if (t == "use" || t == "mod") && i + 1 < toks.len() {
            let cand = toks[i + 1].trim_matches(':');
            if !cand.is_empty()
                && cand.chars().next().map(is_ident_start).unwrap_or(false)
                && cand.chars().all(is_ident)
            {
                out.push(cand.to_string());
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    out
}

fn resolve_dep(from_file: &Path, dep: &str) -> Option<PathBuf> {
    let dir = from_file.parent()?;
    let cands = [
        dir.join(format!("{dep}.lt")),
        dir.join(format!("{dep}.lt")),
        dir.join(dep).join("mod.lt"),
        dir.join(dep).join(format!("{dep}.lt")),
        dir.join(dep).join("mod.lt"),
        dir.join(dep).join(format!("{dep}.lt")),
    ];
    for c in cands {
        if c.exists() {
            return Some(c);
        }
    }
    None
}
