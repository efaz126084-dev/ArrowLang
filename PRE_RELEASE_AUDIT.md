# Lightning v1.0.0 Pre-Release Audit

Date: 2026-12-12. Binary: `arrow.exe` (Cranelift native + C23 turbo). Crate: `lightning` 1.0.0, Apache-2.0.

## Checks

| Check | Result |
|---|---|
| `cargo build --release --bin arrow` | exit 0, no warnings |
| `cargo test --release -- --test-threads=2` | see test run log for this release |
| `arrow fuzz --iterations 100` | 100/100, 0 mismatches |
| `arrow run examples/*.arw` | all 7 examples exit 0 |
| `cargo fmt` | clean |

## Scope of the audit

- GPU runtime (`src/arrow_gpu_runtime.h`): backend probe order is CUDA, then Vulkan/OpenCL, then an OpenMP + AVX2 CPU fallback, all loaded dynamically. A 256 MiB tracked-bytes quota guards allocations, tensor handles are bounds-checked, and NaN/Inf sanitization is bit-exact. `ARROW_GPU_BACKEND=0|1|2` forces a backend.
- Math and crypto (`src/arrow_math_runtime.h`): Kahan/Neumaier and pairwise tree sums, DFT, Simpson integration, Gaussian elimination with partial pivoting, power iteration with Rayleigh quotient, RK4, Newton with a zero-derivative guard, and fixed-seed Monte Carlo. All divisions are guarded; singular systems return a sentinel instead of NaN.
- C runtimes: every public entry validates handles, lengths, and quotas before dereferencing. Zero-dimension matmul is rejected.
- Package manager and LSP: covered by the test suite.

## Known limitations

- `--test-threads=2` is required for the test suite on Windows: tests that link host executables share `.arrow_cache` next to their sources, and higher parallelism can collide on cache writes.
- The package manager supports local path dependencies only. There is no public registry yet.
- `arrow run` writes build artifacts next to the source file (`.arrow_cache/`, plus the linked executable). Run examples from a writable directory.
- Host linking and the turbo backend require a C compiler on `PATH`. Lightning probes `CC`, then `gcc`, `cc`, `clang`; it does not embed toolchain paths.