# ArrowLang v1.0.0 Benchmarks

Numbers below were measured with the release binary (`arrow 1.0.0`) on the reference development host. Timing uses `clock_ns()` inside the benchmark program, so process startup is excluded from the per-kernel figures. Re-run on your own hardware before quoting them; absolute values will differ.

## Kernels

| Benchmark | Work | Result | Time |
|---|---|---|---|
| Scalar loop `sum(i * 3, i < 10^6)` | 1,000,000 iterations | wrapping i32 slot semantics | ~0.40 ms |
| Vector pipeline `range_vec(10^5) -> *2 -> sum` | 100k elements, OpenMP + SIMD runtime | 9,999,900,000 | ~0.60 ms |
| Tiled matmul 64x64x64 | 262,144 MACs, 32x32 tiles, AVX2/FMA | C[0] = 64 | ~0.13 ms |

Cold start including process spawn was ~4.75 ms for the loop benchmark.

## Reproduce

```sh
cargo build --release --bin arrow
arrow run benchmarks/loop_bench.arw
arrow run benchmarks/matmul_bench.arw
```

On Windows:

```powershell
benchmarks\run_benchmarks.ps1
```

## Notes

- The scalar loop is Cranelift `speed` code with AVX2/FMA/BMI enabled on x86_64. The turbo backend uses portable `-O3 -flto -fopenmp -ftree-vectorize -fwrapv` with no `-march=native`, so objects remain portable across hosts.
- The vector and matmul kernels parallelize in the C runtime above fixed size thresholds (OpenMP `if(...)` clauses in `src/arrow_std_runtime.h`).
- Object caching under `.arrow_cache/obj` is keyed by `SHA256(source || target || radix || opt || version || dep keys)`; unchanged modules are not recompiled.