# ArrowLang

**ArrowLang** is a statically typed systems, numerical compute, and hardware-description programming language implemented in Rust. It compiles directly to native machine code without a garbage collector, while providing compile-time contract verification and direct synthesis of deterministic functions into Verilog hardware circuits.

---

## 1. Why ArrowLang Exists (The Problem It Solves)

In modern software and hardware engineering, different stages of a system normally require completely different programming languages and toolchains:
* **C and C++** give bare-metal speed and predictable timing, but expose developers to manual memory leaks, dangling pointers, and undefined behavior.
* **Rust** guarantees memory safety without a garbage collector, but requires explicit lifetime annotations (`'a`) and strict borrow-checker rules that slow down rapid prototyping and arena-based algorithms.
* **Formal Verification Tools (like Z3 or Coq)** are required separately if you want mathematical proof that a function cannot divide by zero or overflow.
* **Hardware Description Languages (Verilog / VHDL)** are required separately if you want to turn an algorithm into physical logic gates on an FPGA or ASIC chip.

**ArrowLang unifies all four capabilities into one clean, small compiler front-end.** Instead of adding heavy runtime overhead, every safety check, memory region boundary, contract proof, and hardware synthesis rule is resolved statically at compile time.

---

## 2. How the Compiler Works Internally

When you run `arrow` on a `.arw` source file, the compiler executes a deterministic five-stage pipeline:

1. **Lexer, Parser & Static Type Checker:**
   Parses `.arw` files into an Abstract Syntax Tree (AST) and enforces strict static types (`i64`, `f64`, `bool`), explicit mutability (`let` for immutable bindings, `let mut` for mutable bindings), and structured control flow (`if / else` blocks and `for` range loops) with zero hidden implicit type conversions.
2. **Purity & Determinism Analyzer (`@pure`, `@determinism`):**
   Walks the call graph to verify effect isolation. A `@pure` function is statically forbidden from calling side-effecting operations like `println!` or mutating external state. A `@determinism` function is verified to produce bit-identical results across all platforms and runs.
3. **Static Contract & Edge-Case Prover (`arrow prove`):**
   Evaluates `@contract(requires: ..., ensures: ...)` predicates alongside arithmetic boundary checks?detecting division-by-zero risks, signed `i64::MIN` overflow, and out-of-range bit shifts before generating any machine code.
4. **Dual Native Code Generation Backends:**
   * **Cranelift JIT (`arrow run`):** Compiles ArrowLang IR directly into native x86_64 or ARM64 machine code in milliseconds for instant local execution.
   * **Auto-Vectorized C23 Backend (`arrow run --turbo`):** Lowers ArrowLang IR into standards-compliant C23 annotated with OpenMP multi-core parallel loops and SIMD alignment hints for maximum CPU throughput.
5. **Verilog RTL Hardware Synthesizer (`arrow emit-verilog`):**
   Translates `@pure @determinism` arithmetic and conditional data paths directly into synthesizable Verilog `module` definitions (`input`, `output`, `wire`, `assign` / combinational logic) ready for FPGA or ASIC deployment.

---

## 3. Installation Guide

### Method A: Download Pre-Built Binary (Recommended for Users)
1. Open the [ArrowLang Releases Page](https://github.com) and download `arrow.exe` (Windows) or `arrow` (Linux/macOS).
2. Place the binary inside a folder on your system `PATH` (for example, `C:\Tools\ArrowLang` on Windows or `/usr/local/bin` on Linux/macOS).
3. Open a terminal and verify the installation:
   ```bash
   arrow check examples/hello.arw
   ```

### Method B: Build from Source (Requires Rust Toolchain)
If you have `cargo` and `rustc` installed:
```bash
git clone https://github.com
cd ArrowLang
cargo build --release --bin arrow
```
The compiled executable will be generated at `target/release/arrow.exe` (Windows) or `target/release/arrow` (Linux/macOS).

---

## 4. How to Learn ArrowLang Using AI (Interactive Tutor Method)

Instead of shipping a static, outdated textbook, ArrowLang is designed to be **AI-native**. This repository includes machine-readable grammar specifications (`llms.txt`, `llms-full.txt`, `arrow-spec.json`), coding agent rules (`AGENTS.md`), and a zero-dependency **Model Context Protocol (MCP)** compiler server (`tools/arrow_mcp_server.py`).

### Step 1: Learn in Any AI Chat (ChatGPT, Gemini, Claude)
1. Open your favorite AI chat interface and paste this specification link:
   `https://githubusercontent.com`
2. Ask the AI:
   > *"Read the ArrowLang specification from this link and teach me ArrowLang step-by-step from Lesson 1 to Lesson 5. Give me small `.arw` coding exercises and verify my answers against the language rules."*

### Step 2: Live Compiler-Verified Tutoring (Cursor, Claude Desktop, Windsurf)
Connect the built-in MCP server to your AI editor:
```bash
python tools/arrow_mcp_server.py
```
When connected, the AI assistant can directly call `arrow_check`, `arrow_prove`, `arrow_run`, and `arrow_emit_verilog` behind the scenes?testing every code snippet against your real compiler before showing it to you.

---

## 5. Core Syntax & Practical Examples

### Example 1: Functions, Mutability, and Loops
Functions are declared using `func`. Variables are immutable by default (`let`) and must be declared `let mut` to be modified.

```arrow
func fibonacci(n: i64) -> i64 {
    let mut a = 0;
    let mut b = 1;
    for i in 0..n {
        let next = a + b;
        a = b;
        b = next;
    }
    return a;
}

func main() {
    let value = fibonacci(10);
    println!(value);
}
```

### Example 2: Lexical Arena Memory (`region`)
Memory allocated inside a `region` block is reclaimed in bulk in $O(1)$ constant time as soon as execution exits the block, avoiding garbage-collection pauses in real-time loops.

```arrow
func process_frame(samples: i64) -> i64 {
    region frame_arena {
        let mut energy = 0;
        for i in 0..samples {
            energy += (i * i) + 1;
        }
        return energy;
    }
}
```

### Example 3: Purity & Mathematical Contracts (`@pure`, `@contract`)
Combining `@pure` with `@contract` lets `arrow prove` statically verify preconditions and postconditions at compile time.

```arrow
@pure
@contract(requires: divisor > 0, ensures: result >= 0)
func safe_divide(numerator: i64, divisor: i64) -> i64 {
    return numerator / divisor;
}
```

### Example 4: Silicon Hardware Circuit Synthesis (`@determinism` + `arrow emit-verilog`)
Deterministic pure functions map directly to hardware logic gates and can be exported to Verilog RTL.

```arrow
@pure @determinism
func alu_core(opcode: i64, a: i64, b: i64) -> i64 {
    if opcode == 0 {
        return a + b;
    } else if opcode == 1 {
        return a - b;
    } else {
        return a * b;
    }
}
```

---

## 6. Command-Line Toolchain Reference

```bash
arrow check examples/hello.arw                        # Type-check and validate purity rules
arrow prove examples/riscv_alu_chip.arw               # Run static contract and edge-case prover
arrow run examples/hello.arw                          # Compile and run via Cranelift JIT
arrow run --turbo examples/hello.arw                  # Compile via C23/SIMD backend and run
arrow emit-verilog examples/riscv_alu_chip.arw > alu.v # Synthesize Verilog RTL hardware module
arrow add github:owner/repo                           # Install and cryptographically lock a package
```

---

## 7. Built-in Zero-Dependency Runtimes

ArrowLang ships with lightweight, self-contained C headers requiring zero external SDKs:
* `src/arrow_3d_runtime.h` ? Software Z-buffer rasterizer, vector/matrix algebra, and 4D projection math (`ArrowGFX`).
* `src/arrow_audio_runtime.h` ? Procedural 48kHz PCM and formant audio synthesis.
* `src/arrow_net_runtime.h` ? Cross-platform sockets, zero-copy ring batching, and consensus primitives.

---

## Author

**ArrowLang** is designed and built by **Ifaz** (age 14), a systems programmer from Bangladesh focused on compiler construction, computer architecture, formal verification, 3D/4D graphics, and silicon hardware design.
