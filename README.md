[![CI](https://github.comefaz126084-dev/ArrowLang/actions/workflows/ci.yml/badge.svg)](https://github.comefaz126084-dev/ArrowLang/actions/workflows/ci.yml) [![License: Apache-2.0](https://shields.io)](https://github.comefaz126084-dev/ArrowLang/blob/main/LICENSE) [![Live Docs](https://shields.io)](https://efaz126084-dev.github.io/ArrowLang/)

# ArrowLang

A native compiler for `.arw` programs. ArrowLang emits machine code with Cranelift, or C23 with the turbo backend. There is no intermediate Rust source and no garbage collector. Heap handles from `vec_new` and `range_vec` are freed by the compiler at scope exit (ArrowARC), so a program pays no stop-the-world pause and does not leak handles that stay in scope.

```arrow
func main() {
    let v = range_vec(5);
    vec_map_mul(v, 3);
    println!(vec_sum(v));
    println!(clock_ns());
}
```

## ArrowLang in 30 Seconds

**ArrowLang (`.arw`)** is a statically typed, zero-garbage-collection systems and AI programming language powered by the unified **Arrow Engine** (Cranelift machine codegen + 64-Trit SWAR SIMD + lexical memory regions).

* **Why use it?** Get C-level speed without manual `malloc`/`free` or Rust lifetime complexity via lexical `region { ... }` arenas, native `@autodiff`, compile-time `@contract` checks, and multi-target output (Native CPU, `@gpu`, WebAssembly, and Verilog RTL).
* **Official Native Packages (`packages/`):** `arrow_math`, `arrow_ai` (1.58-bit ternary), `arrow_game` (zero-GC physics), `arrow_chip` (Verilog logic), and `arrow_custom` (simulations & systems).
* **Try Live in Browser:** [Interactive Book & Playground](https://efaz126084-dev.github.io/ArrowLang/)

## Build

Requirements: Rust, and a C compiler on `PATH` (`gcc`, `cc`, or `clang`). ArrowLang probes `CC`, then `gcc`, `cc`, `clang` on `PATH`; no toolchain path is hardcoded.

```sh
cargo build --release --bin arrow
```

On Windows this produces `target\release\arrow.exe`. The C runtime headers live in `src/` next to the sources. Keep them next to the binary, or set `ARROW_RUNTIME_DIR` to their directory.

Install scripts: `install.ps1` (Windows), `install.sh` (Unix).

## Run

```sh
arrow run examples/hello.arw
arrow check examples/hello.arw
arrow build examples/hello.arw
arrow run --turbo examples/turbo_simd.arw
arrow run --freestanding examples/baremetal_mmio.arw
arrow emit-verilog examples/hello.arw
arrow emit-wat examples/hello.arw
arrow emit-gpu examples/gpu_compute.arw
```

More examples live in `examples/`. Benchmarks live in `benchmarks/` (`benchmarks\run_benchmarks.ps1` on Windows).

## Compiler pipeline

```text
.arw source -> lexer -> parser -> checker -> lowerer (SSA IR)
           -> optimizer -> Cranelift objects / C23 turbo objects
           -> host link with the C runtime headers in src/
```

Objects are cached under `.arrow_cache/obj`, keyed by source hash, target, radix, opt level, and compiler version.

| Stage | File | Role |
|---|---|---|
| Lexer | `src/lexer.rs` | tokens, spans, limits |
| Parser | `src/parser.rs` | AST and attributes |
| Checker | `src/checker.rs` | types, effects, units, budgets, contracts |
| Lowerer | `src/lower.rs` | SSA IR, ArrowARC, regions, escape analysis |
| Optimizer | `src/optimizer.rs` | folding, CSE, inlining, LICM, strength reduction |
| Native codegen | `src/native_codegen.rs` | Cranelift objects |
| C emitter | `src/emit_c.rs` | C23 turbo and freestanding output |
| Runtime | `src/arrow_std_runtime.h` | generational vectors, tensors, strings, clock, trace |

## Memory rules

- `vec_new` / `range_vec` handles are freed at scope exit, loop exit, region exit, and return, after `defer` cleanup runs.
- Handles that escape (returned, aliased, stored in a struct field, or passed to a user function) are not auto-freed.
- The runtime uses generational handles, so freeing a stale handle is a safe no-op instead of a fault.
- `region name { ... }` is a lexical arena: every handle allocated inside the block is released at block exit, on every path.

See `examples/memory_regions.arw`.

## Compile-time checks

Annotations are checked during compilation. A program that breaks a rule does not compile.

- `@pure` - no I/O or shared-state writes in the body.
- `@units(m)`, `@units(s)`, `@units(kg)` - dimensional checks at use sites.
- `@budget(max_bytes, max_ops)` - static cost ceilings.
- `@thermal_budget(max_mj = N, mode = "eco")` - energy estimate; eco mode throttles threads.
- `@determinism` - rejects clocks, RNG, and shared-state writes.
- `@contract(requires: e, ensures: e)` - guards that report the exact line.
- `@tainted` and `sanitize(x)` - tainted values must be sanitized before they reach a sink.
- `@self_heal(retries = N)` - checkpoint the body and retry on fault.
- `@synthesize` - unroll loops by four, with an exact remainder loop.
- `@auto_tune` - probe host cores and pick the OpenMP thread count.
- `@replayable` with `trace_dump()` - deterministic execution recording.
- `@gpu` - dispatch parallel loops to the GPU/SIMD runtime.
- `@soa` - structure-of-arrays columns.
- `@interrupt`, `@watchdog` - bare-metal handler attributes.

## Backends and targets

- Native (default): Cranelift objects, host linking through a small C shim.
- `--turbo`: C23 emission compiled with a system C compiler (`-O3 -flto -fopenmp -ftree-vectorize -fwrapv`). `--emit-c` writes the C source without invoking a compiler.
- `--freestanding`: C23 with no libc dependency (`_start` entry). For bare-metal targets.
- `--target`: `x86_64-pc-windows-gnu`, `x86_64-pc-windows-msvc`, `x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `riscv64gc-unknown-linux-gnu`, `wasm32-unknown-unknown`, plus the short aliases `x86_64-windows`, `x86_64-linux`, `aarch64-linux`, `riscv64-none`, and `wasm32`.

The GPU runtime probes CUDA, then Vulkan/OpenCL, then an OpenMP + AVX2 CPU fallback at run time, loading libraries dynamically. There are no hard link-time GPU dependencies. `ARROW_GPU_BACKEND=0|1|2` forces CPU, Vulkan/OpenCL, or CUDA.

## Tooling

- `arrow init`, `arrow add`, `arrow install`, `arrow publish`, `arrow search`, `arrow audit`, `arrow dist` - package manager. Projects use `arrow.toml`; `arrow.lock` and `arrow.sbom.json` record provenance with SHA-256 hashes. Local path dependencies only for now.
- `arrow lsp` - JSON-RPC language server on stdio.
- `arrow fmt`, `arrow test`, `arrow repl`, `arrow doc`, `arrow debug`.
- `arrow fuzz --iterations N` - differential fuzzing of the native and turbo backends, with delta minimization.
- `arrow new <name> --template <t>` - scaffold a project (`ai`, `chip`, `sim`, `math`, or the default vector example).

## Verification

```sh
cargo test --release -- --test-threads=2
arrow fuzz --iterations 100
arrow run examples/hello.arw
```

See `BENCHMARK_REPORT.md` for measurements on the reference host and `PRE_RELEASE_AUDIT.md` for the release checklist results. The user manual is in `book/`.

## License

Apache-2.0. See `LICENSE`.

