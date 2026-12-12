# Contributing

## Build

Requirements: Rust and a C compiler on `PATH` (`gcc`, `cc`, or `clang`).

```sh
cargo build --release --bin arrow
cargo fmt
```

The runtime headers in `src/` must stay next to the binary, or set
`ARROW_RUNTIME_DIR` to their directory.

## Test

```sh
cargo test --release -- --test-threads=2
arrow fuzz --iterations 100
arrow run examples/hello.arw
```

Use `--test-threads=2`: tests that link host executables share the
`.arrow_cache` object cache next to their sources, and higher parallelism
can collide on cache writes.

Run every example before submitting:

```sh
for f in examples/*.arw; do arrow run "$f"; done
```

## Style

- Run `cargo fmt` and keep the diff free of unrelated reformatting.
- Keep comments to non-obvious algorithms and invariants. No banner
  dividers or release-process tags in comments.
- No machine-specific paths in source, docs, or comments. The compiler
  finds C compilers and runtime headers at run time.
- User-facing strings and generated output use `ArrowLang` / `arrow`.

## Pull requests

- One change per pull request where practical.
- Add or update tests in `tests/` for compiler behavior changes.
- Keep `CHANGELOG.md` current under an Unreleased heading.
- License contributions under Apache-2.0 (see `LICENSE`).

## Security

Report vulnerabilities privately per `SECURITY.md`, not in public issues.
