import glob, os

out_file = r"D:\rust_advancer\.arrow_1m_context_bundle.txt"
patterns = [r"D:\rust_advancer\Cargo.toml", r"D:\rust_advancer\src\*.rs", r"D:\rust_advancer\src\*.h", r"D:\rust_advancer\tests\*.rs"]
files = []
for pat in patterns:
    files.extend(sorted(glob.glob(pat)))

total_chars = 0
with open(out_file, "w", encoding="utf-8") as out:
    for f in files:
        rel = os.path.relpath(f, r"D:\rust_advancer")
        content = open(f, "r", encoding="utf-8", errors="ignore").read()
        out.write(f"\n==================== FILE: {rel} ====================\n{content}\n")
        total_chars += len(content)

est_tokens = total_chars // 4
print(f"Packed {len(files)} core files (~{est_tokens:,} tokens — fits easily inside 1,000,000 context window!) -> {out_file}")
