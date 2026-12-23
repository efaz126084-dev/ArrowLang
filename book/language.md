# Language

## Core syntax

Programs are `func` declarations. `main` is the entry point.

```arrow
func add(a: i64, b: i64) -> i64 { return a + b; }

func main() {
    let v = range_vec(5);
    vec_map_mul(v, 3);
    println!(vec_sum(v));
}
```

## Memory

`vec_new` and `range_vec` return heap handles. The compiler frees a handle
at scope exit, loop exit, `region` exit, and function return. Handles that
escape (return value, alias, struct field, argument to a user function) are
not auto-freed. Freeing an already-freed handle is a no-op in the runtime.

A `region` block is a lexical arena: every handle allocated inside it is
released when the block exits, on any path.

## Operators worth knowing

- `|>` pipe: `x |> f(a)` calls `f(x, a)`.
- `??` null coalescing on integer slots.
- Ranges `0..n` for loops and slices.

## Compile-time checks

Annotations are verified during checking; a program that violates one does
not compile.

| Annotation | Rule |
|---|---|
| `@pure` | no I/O, no shared-state writes |
| `@units(m)` etc. | dimensions must match at use sites |
| `@budget(max_bytes, max_ops)` | static cost ceilings |
| `@thermal_budget(max_mj = N, mode = "eco")` | energy estimate |
| `@determinism` | no clocks, RNG, or shared writes |
| `@contract(requires: e, ensures: e)` | runtime guards at exact source lines |
| `@tainted` / `sanitize(x)` | tainted values must be sanitized before sinks |
| `@self_heal(retries = N)` | checkpoint and retry the function body |
| `@synthesize` | unroll loops by 4 with a remainder loop |
| `@auto_tune` | probe host cores, pick the OpenMP thread count |
| `@replayable` | record execution for `trace_dump()` |
| `@gpu` | dispatch parallel loops to the GPU/SIMD runtime |
| `@soa` | structure-of-arrays columns |
| `@interrupt`, `@watchdog` | bare-metal handler attributes |

## Builtins

Vectors, tensors, strings, channels, supervisor trees, queries, HTTP and
WebSocket helpers, MMIO/DMA/spinlock helpers, deterministic math
(Kahan and tree sums, FFT, Simpson, Gaussian elimination, eigen iteration,
RK4, Newton, Monte Carlo), and GPU kernels (matmul, activations, RoPE,
softmax, LayerNorm, flash attention, INT8 quantization, AdamW) with a CPU
SIMD fallback when no accelerator is present. See `examples/` for runnable
programs.

## Brace-less Else Syntax
`else` blocks support multi-line statements without requiring extra curly braces `{ }` until the enclosing scope closes.
