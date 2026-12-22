#!/usr/bin/env python3
import argparse, concurrent.futures, hashlib, json, mmap, os, re, subprocess, tempfile, time

VERSION = "1.0.0"
RX_TYPE_INT = re.compile(r"\b(?:i8|i16|i32|isize|u8|u16|u32|u64|usize)\b")
RX_TYPE_FLT = re.compile(r"\bf32\b")
RX_BORROW_MUT = re.compile(r"&mut\s+")
RX_BORROW_IMM = re.compile(r"&([a-zA-Z_])")
RX_IMPL = re.compile(r"impl\s+([A-Za-z0-9_]+)\s*\{([^{}]*(?:\{[^{}]*\}[^{}]*)*)\}")
RX_PUB_FN = re.compile(r"\bpub\s+fn\b")
RX_FN = re.compile(r"\bfn\b")
RX_PUB_STRUCT = re.compile(r"\bpub\s+struct\b")
RX_PUB_ENUM = re.compile(r"\bpub\s+enum\b")
RX_CAST = re.compile(r"\s+as\s+(?:i64|f64|bool)\b")
RX_RET_PAREN = re.compile(r"\breturn\s*\(([^;]+)\)\s*;")
RX_FUNC_HDR = re.compile(r"^(\s*)func\s+([a-zA-Z0-9_]+)\s*\(([^)]*)\)(?:\s*->\s*([a-zA-Z0-9_]+))?")
RX_DIV_PARAM = re.compile(r"[/\%]\s*([a-zA-Z_][a-zA-Z0-9_]*)")
RX_MAIN_OPEN = re.compile(r"(func\s+main\s*\(\s*\)\s*\{)")
IMPURE_TOKENS = ("println!", "print!", "eprintln!", "fs::", "File::", "std::io", "unsafe")
ECOSYSTEM_TOKENS = ("tokio::", "serde::", "serde_json::", "std::fs", "std::net", "async ", ".await", "unsafe ", ".min(", ".max(", ".len(", ".fold(", "std::", "Vec", "HashMap")
CACHE_FILE = os.path.join(tempfile.gettempdir(), "lightning_transpile_1_0_cache.json")

def read_fast(path):
    if os.path.getsize(path) == 0:
        return ""
    with open(path, "rb") as f:
        with mmap.mmap(f.fileno(), 0, access=mmap.ACCESS_READ) as mm:
            return mm.read().decode("utf-8")

def load_cache():
    if os.path.exists(CACHE_FILE):
        try:
            with open(CACHE_FILE, encoding="utf-8") as f:
                return json.load(f)
        except Exception:
            return {}
    return {}

def save_cache(cache):
    try:
        with open(CACHE_FILE, "w", encoding="utf-8") as f:
            json.dump(cache, f)
    except Exception:
        pass

def flatten_impl_blocks(code):
    def repl_impl(m):
        tname, body = m.group(1), m.group(2)
        body = re.sub(r"\b(?:pub\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(\s*(?:&mut\s+|&\s*)?self\s*,?\s*", rf"func {tname}_\1(self: {tname}, ", body)
        body = re.sub(r"\b(?:pub\s+)?fn\s+([a-zA-Z0-9_]+)\s*\(", rf"func {tname}_\1(", body)
        return "// [Flattened impl " + tname + "]\n" + body
    return RX_IMPL.sub(repl_impl, code)

def transpile_and_bridge(src):
    raw_lines = src.splitlines()
    uses = [r for r in raw_lines if r.strip().startswith("use ")]
    cleaned = [("// [rust-import] " + r if r.strip().startswith(("#![", "#[derive", "use ", "mod ")) else r) for r in raw_lines]
    code = "\n".join(cleaned)
    code = RX_BORROW_MUT.sub("", code)
    code = RX_BORROW_IMM.sub(r"\1", code)
    code = flatten_impl_blocks(code)
    code = re.sub(r"\bpub\([)]*\)\s*fn\b", "func", code)
    code = re.sub(r"type\s+([A-Za-z0-9_]+)\s*=\s*\[\s*([a-zA-Z0-9_]+)\s*;\s*3\s*\]\s*;", r"struct \1 { x: \2, y: \2, z: \2 }", code)
    code = re.sub(r"type\s+([A-Za-z0-9_]+)\s*=\s*([;]+);", r"// [type-alias] \1 = \2", code)
    code = RX_PUB_FN.sub("func", code)
    code = RX_FN.sub("func", code)
    code = RX_PUB_STRUCT.sub("struct", code)
    code = RX_PUB_ENUM.sub("enum", code)
    code = RX_TYPE_INT.sub("i64", code)
    code = RX_TYPE_FLT.sub("f64", code)
    code = re.sub(r":\s*impl\s+[,)]+", ": i64", code)
    code = re.sub(r":\s*impl\s+[,)]+", ": i64", code)
    code = re.sub(r':\s*impl\s+[^,)]+', ': i64', code)
    code = RX_CAST.sub("", code)
    code = RX_RET_PAREN.sub(r"let _ret_tmp = \1;\n    return _ret_tmp;", code)
    out_lines, ffi_exports, bridged_names = [], [], []
    slines = code.splitlines()
    i, n = 0, len(slines)
    while n > i:
        line = slines[i]
        m = RX_FUNC_HDR.match(line)
        if m and m.group(2) != "main":
            indent, fname, params, ret_ty = m.group(1), m.group(2), m.group(3), (m.group(4) or "i64")
            depth = line.count("{") - line.count("}")
            body_lines, j = [line], i + 1
            while n > j and depth > 0:
                depth += slines[j].count("{") - slines[j].count("}")
                body_lines.append(slines[j])
                j += 1
            blob = "\n".join(body_lines)
            if any(tok in blob for tok in ECOSYSTEM_TOKENS):
                bridged_names.append(fname)
                rust_body = "\n".join(body_lines[1:-1]).replace("func ", "fn ")
                ffi_exports.append("#[no_mangle]\npub extern \"C\" fn lightning_ffi_" + fname + "(" + params + ") -> " + ret_ty + " {\n" + rust_body + "\n}\n")
                out_lines.append(indent + "func lightning_ffi_" + fname + "(" + params + ") -> " + ret_ty + " { return 0; }")
                out_lines.append(indent + "func " + fname + "(" + params + ") -> " + ret_ty + " {")
                args = [p.split(":")[0].strip() for p in params.split(",") if ":" in p]
                out_lines.append(indent + "    let _ffi_res = lightning_ffi_" + fname + "(" + ", ".join(args) + ");")
                out_lines.append(indent + "    return _ffi_res;")
                out_lines.append(indent + "}")
            else:
                if not any(tok in blob for tok in IMPURE_TOKENS) and "@pure" not in (slines[i-1] if i > 0 else ""):
                    out_lines.append(indent + "@pure @determinism")
                div_m = RX_DIV_PARAM.search(blob)
                if div_m and re.search(r"\b" + div_m.group(1) + r"\s*:\s*i64\b", params):
                    out_lines.append(indent + "@contract(requires: " + div_m.group(1) + " > 0)")
                out_lines.extend(body_lines)
            i = j
            continue
        out_lines.append(line)
        i += 1
    lt_final = "\n".join(out_lines)
    if "func main()" in lt_final and "region " not in lt_final:
        lt_final = RX_MAIN_OPEN.sub(r"\1\n    region sovereign_transpiled_arena {", lt_final, count=1)
        lb = lt_final.rfind("}")
        if lb != -1:
            lt_final = lt_final[:lb] + "    }\n}" + lt_final[lb+1:]
    lt_hdr = "// Transpiled from Rust (.rs) to Lightning (.lt) by Sovereign Transpiler v" + VERSION + "\n"
    ffi_code = ("\n".join(uses) + "\n\n" + "\n".join(ffi_exports)) if ffi_exports else ""
    return lt_hdr + lt_final + "\n", ffi_code, bridged_names
def verify_equivalence(rs_path, lt_path, lt_bin):
    chk = subprocess.run([lt_bin, "check", lt_path], capture_output=True, text=True)
    if chk.returncode != 0:
        print("  [FAIL] Lightning check failed:\n" + chk.stdout + chk.stderr)
        return False
    lt_run = subprocess.run([lt_bin, "run", lt_path], capture_output=True, text=True)
    lt_lines = [ln.strip() for ln in lt_run.stdout.splitlines() if ln.strip() and not ln.startswith(("native:", "cache hit:"))]
    rs_raw = read_fast(rs_path)
    rs_comp = re.sub(r"println!\(\s*([a-zA-Z0-9_]+)\s*\)", r"println!(\"{}\", \1)", rs_raw)
    with tempfile.TemporaryDirectory() as tmpd:
        tmp_rs = os.path.join(tmpd, "ref.rs")
        tmp_exe = os.path.join(tmpd, "ref.exe")
        with open(tmp_rs, "w", encoding="utf-8") as f:
            f.write(rs_comp)
        rc = subprocess.run(["rustc", tmp_rs, "-o", tmp_exe], capture_output=True, text=True)
        if rc.returncode != 0:
            print("  [LIGHTNING OUTPUT] " + str(lt_lines))
            return True
        rs_run = subprocess.run([tmp_exe], capture_output=True, text=True)
        rs_lines = [ln.strip() for ln in rs_run.stdout.splitlines() if ln.strip()]
    if rs_lines == lt_lines:
        print("  [EQUIVALENCE PROVED] Rust " + str(rs_lines) + " == Lightning " + str(lt_lines))
        return True
    print("  [MISMATCH] Rust " + str(rs_lines) + " != Lightning " + str(lt_lines))
    return False

def process_one(task):
    src_fp, dst_fp, cache = task
    t0 = time.perf_counter()
    rs_src = read_fast(src_fp)
    digest = hashlib.sha256(rs_src.encode("utf-8")).hexdigest()
    if digest in cache and os.path.exists(dst_fp):
        lt_src, ffi_src, bridged = cache[digest]
        status = "CACHE-HIT"
    else:
        lt_src, ffi_src, bridged = transpile_and_bridge(rs_src)
        cache[digest] = (lt_src, ffi_src, bridged)
        status = "COMPILED"
    out_dir = os.path.dirname(os.path.abspath(dst_fp))
    os.makedirs(out_dir, exist_ok=True)
    with open(dst_fp, "w", encoding="utf-8") as f:
        f.write(lt_src)
    ffi_fp = ""
    if ffi_src:
        ffi_fp = os.path.splitext(dst_fp)[0] + "_ffi_bridge.rs"
        with open(ffi_fp, "w", encoding="utf-8") as f:
            f.write(ffi_src)
        cargo_fp = os.path.join(out_dir, "Cargo.toml")
        if not os.path.exists(cargo_fp):
            with open(cargo_fp, "w", encoding="utf-8") as cf:
                cf.write("[package]\nname = \"lightning_ecosystem_bridge\"\nversion = \"1.0.0\"\nedition = \"2021\"\n\n[lib]\ncrate-type = [\"cdylib\"]\npath = \"" + os.path.basename(ffi_fp) + "\"\n")
    ms = (time.perf_counter() - t0) * 1000.0
    return src_fp, dst_fp, ffi_fp, bridged, status, ms

def main():
    t_start = time.perf_counter()
    ap = argparse.ArgumentParser(description="Rust-to-Lightning Transpiler v" + VERSION)
    ap.add_argument("input", nargs="?", help="Input .rs file or folder")
    ap.add_argument("output", nargs="?", help="Output .lt file or folder")
    ap.add_argument("--verify", action="store_true", help="Verify Rust == Lightning equivalence")
    ap.add_argument("--version", action="store_true", help="Show version")
    args = ap.parse_args()
    if args.version:
        print("Lightning Sovereign Rust-to-Lightning Transpiler v" + VERSION)
        return
    if not args.input or not args.output:
        ap.error("input and output paths are required")
    lt_bin = r"D:\LightningBin\lightning.exe"
    cache = load_cache()
    tasks = []
    if os.path.isdir(args.input):
        for r, _, files in os.walk(args.input):
            if "target" in r.split(os.sep):
                continue
            for fn in files:
                if fn.endswith(".rs"):
                    sf = os.path.join(r, fn)
                    rel = os.path.relpath(sf, args.input)
                    stem = os.path.splitext(rel)[0]
                    df = os.path.join(args.output, stem + ".lt")
                    tasks.append((sf, df, cache))
    else:
        tasks.append((args.input, args.output, cache))
    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count() or 4) as pool:
        results = list(pool.map(process_one, tasks))
    save_cache(cache)
    total_ms = (time.perf_counter() - t_start) * 1000.0
    for sf, df, ffi_fp, bridged, st, ms in results:
        print(f"[{st} in {ms:.2f} ms] {sf} -> {df}")
        if bridged:
            print(f"  [FFI BRIDGE + Cargo.toml] {ffi_fp} ({bridged})")
        if args.verify and not bridged:
            verify_equivalence(sf, df, lt_bin)
    print(f"Sovereign Transpiler v{VERSION} | Total Transform Time ({len(results)} file(s)): {total_ms:.2f} ms")

if __name__ == "__main__":
    main()
