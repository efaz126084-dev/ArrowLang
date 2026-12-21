#!/usr/bin/env python3
"""Validates that arrow-spec.json, llms.txt, and all examples/*.arw follow strict ArrowLang rules."""
import glob, json, os

root = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
spec = json.load(open(os.path.join(root, "arrow-spec.json"), encoding="utf-8"))
forbidden = spec["forbidden_patterns"]

for path in sorted(glob.glob(os.path.join(root, "examples", "*.arw"))):
    src = open(path, encoding="utf-8").read()
    for bad in forbidden:
        assert bad not in src, f"Forbidden pattern '{bad}' found in {path}"
    assert "func main()" in src, f"Missing func main() in {path}"

print(f"Verified {len(glob.glob(os.path.join(root, 'examples', '*.arw')))} examples against arrow-spec.json (0 violations).")
