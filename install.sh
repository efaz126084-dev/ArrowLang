#!/bin/sh
# Installs the Lightning compiler on Unix-like systems.
# Requires: Rust (cargo) and a C compiler (gcc, cc, or clang) on PATH.
set -eu

REPO="${ARROW_REPO:-https://github.com/lightning/lightning.git}"
PREFIX="${ARROW_PREFIX:-$HOME/.local}"
CONFIG="${ARROW_CONFIGURATION:-release}"

command -v cargo >/dev/null 2>&1 || { echo "cargo not found. Install Rust from https://rustup.rs first." >&2; exit 1; }
CC_FOUND=""
for c in "${CC:-}" gcc cc clang; do
    [ -n "$c" ] && command -v "$c" >/dev/null 2>&1 && CC_FOUND="$c" && break
done
[ -n "$CC_FOUND" ] || { echo "no C compiler found (gcc/cc/clang). Install one and put it on PATH." >&2; exit 1; }
echo "C compiler: $CC_FOUND"

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
git clone --depth 1 "$REPO" "$TMP/lightning"
cd "$TMP/lightning"

if [ "$CONFIG" = "release" ]; then
    cargo build --release --bin lightning
    BIN="target/release/lightning"
else
    cargo build --bin lightning
    BIN="target/debug/arrow"
fi

mkdir -p "$PREFIX/bin"
cp "$BIN" "$PREFIX/bin/arrow"
# Runtime headers ship next to the binary so `arrow run` can find them.
cp -R src "$PREFIX/src"
chmod +x "$PREFIX/bin/arrow"

case ":$PATH:" in
    *":$PREFIX/bin:"*) ;;
    *) echo "note: add $PREFIX/bin to PATH" ;;
esac
"$PREFIX/bin/arrow" --version
echo "installed to $PREFIX/bin/arrow"
