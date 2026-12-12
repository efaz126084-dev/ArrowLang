# Changelog

All notable changes are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-12

First public release.

### Compiler

- Lexer, parser, checker, SSA lowering, IR optimizer, and Cranelift native
  codegen. No intermediate Rust source is emitted or required.
- C23 turbo backend (`--turbo`) and freestanding bare-metal emission
  (`--freestanding`).
- Multi-target output: Windows, Linux, RISC-V 64, and wasm32 object and
  text formats (`emit-verilog`, `emit-wat`, `emit-gpu`).

### Language

- Deterministic scope-exit reclamation for vector and tensor handles
  (ArrowARC), lexical `region` arenas, `defer` cleanup.
- Compile-time checks: effects (`@pure`), units (`@units`), budgets
  (`@budget`, `@thermal_budget`), contracts (`@contract`), determinism
  (`@determinism`), taint (`@tainted`, `sanitize`), self-healing retry
  loops (`@self_heal`), loop synthesis (`@synthesize`), GPU dispatch
  (`@gpu`).
- Pipe operator (`|>`), null coalescing (`??`), structure-of-arrays
  columns (`@soa`), generics by monomorphization, lambdas, `comptime`.
- Builtins for vectors, tensors, strings, channels, supervisor trees,
  queries, HTTP/WebSocket framing, MMIO/DMA/spinlocks, deterministic
  math, and GPU kernels with CPU SIMD fallback.

### Tooling

- `arrow init/add/install/publish/search/audit/dist` package manager with
  `arrow.lock` and SBOM output.
- `arrow lsp`, `arrow fmt`, `arrow test`, `arrow repl`, `arrow doc`,
  `arrow debug`, `arrow fuzz` (differential native vs turbo).

[1.0.0]: https://github.com/arrowlang/arrowlang/releases/tag/v1.0.0
