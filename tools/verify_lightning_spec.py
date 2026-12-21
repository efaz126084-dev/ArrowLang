#!/usr/bin/env python3
import glob, json, os
root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
spec = json.load(open(os.path.join(root, "lightning-spec.json"), encoding="utf-8"))
for fp in sorted(glob.glob(os.path.join(root, "examples", "*.lt"))):
    src = open(fp, encoding="utf-8").read()
    assert "func main()" in src, f"Missing func main() in {fp}"
print(f"Verified {len(glob.glob(os.path.join(root, 'examples', '*.lt')))} .lt files (v{spec['version']}).")
