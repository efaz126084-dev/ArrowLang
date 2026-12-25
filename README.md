# Lightning ? Zero-GC Systems Language & Alternative to Rust and C++

[![CI](https://github.com/efaz126084-dev/Lightning/actions/workflows/ci.yml/badge.svg)](https://github.com/efaz126084-dev/Lightning/actions/workflows/ci.yml) ![Version](https://img.shields.io/badge/version-v1.0.0--max--safety-blue) ![License](https://img.shields.io/badge/license-Apache--2.0-green)

**Lightning** is a statically typed systems, AI-compute, and hardware-description programming language written in Rust. Built as a fast-to-learn, zero-GC alternative to **Rust** and **C++**, Lightning provides deterministic memory safety without borrow-checker lifetime annotations (`'a`), proves mathematical contracts at compile time (`lightning prove`), compiles directly to native **Cranelift JIT** and **C23/SIMD (`--turbo`)**, and synthesizes deterministic functions straight into **Verilog RTL** (`lightning emit-verilog`).

### Lightning vs. Rust vs. C++

| Capability | C++ | Rust | **Lightning** |
| :--- | :--- | :--- | :--- |
| **Memory Safety & Zero-GC** | Manual `new`/`delete` | Borrow checker & lifetimes (`'a`) | **Lexical `region` arenas + `0xDEADBEEF` canaries (Zero-GC, no `'a`)** |
| **Native Execution Speed** | AOT native | LLVM native | **Dual Cranelift JIT + auto-vectorized C23/SIMD (`--turbo`)** |
| **Generics & Type System** | Templates | Monomorphized traits | **Zero-cost compound generics (`<T: Numeric + Comparable>`) + `struct`/`enum`/`match`** |
| **Formal Math Proofs** | External tools | External tools (Kani/Creusot) | **Built-in `@pure`, `@contract` & `lightning prove` theorem prover** |
| **Silicon Chip Design (HDL)** | Not supported | Not supported | **Built-in `@pure @determinism` & `lightning emit-verilog` RTL output** |
| **Embedded AI & Concurrency** | External libraries | External crates | **Built-in `128KB SWAR Ternary AI Core`, E-Graph optimizer & wait-free channels** |

### Quick Start & Installation
Download `lightning.exe` (Windows) or `lightning` (Linux/macOS) from [Releases](https://github.com/efaz126084-dev/Lightning/releases) and add it to `PATH`, or build from source:
```bash
git clone https://github.com/efaz126084-dev/Lightning.git && cd Lightning && cargo build --release --bin lightning
```

### Verified Code Example (Generics + Formal Proof + Silicon-Ready Logic)
```lightning
@pure @determinism
@contract(requires: max_val >= min_val, ensures: result >= min_val)
func hardware_saturate<T: Numeric + Comparable>(sig: T, min_val: T, max_val: T) -> T {
    if sig < min_val { return min_val; } else if sig > max_val { return max_val; } else { return sig; }
}

func main() {
    region silicon_arena {
        println!(hardware_saturate(290, 0, 255));
    }
}
```


### Verified Neuro-Symbolic AI & Compile-Time Contract Prover

Lightning combines native tensor execution (	ensor_new, gpu_adamw_step, gpu_cross_entropy_loss) with compile-time static contract proving (@contract) and actionable diagnostics:

```rust
@pure @determinism
@contract(requires: max_safe >= min_safe, ensures: result >= min_safe)
func symbolic_guard(pred: i64, min_safe: i64, max_safe: i64) -> i64 {
    let mut safe = pred;
    if safe < min_safe { safe = min_safe; }
    if max_safe < safe { safe = max_safe; }
    safe
}
```

If a call violates a precondition at compile time (e.g. symbolic_guard(150, 200, 100)), lightning check immediately reports the evaluated values (100 >= 200 (false)) with an actionable = help: suggestion before execution. See examples/neuro_symbolic_self_learning.lt for a complete multi-step AdamW + symbolic safety example.

### Learn Lightning in Minutes Using Any AI
Paste `https://raw.githubusercontent.com/efaz126084-dev/Lightning/main/llms-full.txt` into ChatGPT, Gemini, or Claude for interactive step-by-step lessons, or run `python tools/lightning_mcp_server.py` in Cursor or Claude Desktop for live compiler-verified tutoring.

### Frequently Asked Questions (FAQ)
* **Why use Lightning instead of Rust or C++?** Lightning delivers C++ speed and Rust-grade memory safety via canary-guarded `region` arenas without lifetime syntax, while adding built-in formal proofs and direct Verilog RTL chip synthesis.
* **How fast can I learn Lightning?** Developers familiar with C, Rust, or Python can learn Lightning's core syntax in under 2 hours.

### Author
Created by **Ifaz** (age 14), Bangladesh.
