# Backends and Targets

## Native (default)

IR is lowered to SSA, optimized (folding, CSE, inlining, LICM, strength
reduction), and emitted as machine code by Cranelift. Object format follows
the target triple: COFF on Windows, ELF on Linux, wasm on wasm32.

## Turbo (`--turbo`)

IR is emitted as C23 and compiled with a system C compiler
(`gcc -O3 -flto -fopenmp -ftree-vectorize -fwrapv -std=c23`). No
`-march=native` is used, so objects stay portable. `--emit-c` writes the C
source without invoking a compiler.

## Freestanding (`--freestanding`)

C23 output with no libc dependency: `_start` entry, no heap, no printf.
For bare-metal targets with MMIO, DMA rings, and spinlocks.

## Targets

`--target` accepts `x86_64-pc-windows-gnu`, `x86_64-pc-windows-msvc`,
`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`,
`riscv64gc-unknown-linux-gnu`, and `wasm32-unknown-unknown`, plus the
short aliases `x86_64-windows`, `x86_64-linux`, `aarch64-linux`,
`riscv64-none`, and `wasm32`.

## Other emitters

- `arrow emit-verilog file.arw` writes synthesizable Verilog.
- `arrow emit-wat file.arw` writes WebAssembly text.
- `arrow emit-gpu file.arw` writes CUDA (`.cu`) and OpenCL (`.cl`) kernels
  for `@gpu` functions.

## GPU runtime

At run time the GPU runtime probes CUDA, then Vulkan/OpenCL, then an
OpenMP + AVX2 CPU fallback, loading libraries dynamically. There are no
hard link-time GPU dependencies, and a probe failure falls back to CPU.
Set `ARROW_GPU_BACKEND=0|1|2` to force CPU, Vulkan/OpenCL, or CUDA.
