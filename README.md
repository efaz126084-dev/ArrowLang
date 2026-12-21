# ArrowLang

**ArrowLang** is a statically typed systems programming language and hardware description language (HDL) written in Rust. It compiles directly to native machine code via **Cranelift JIT** and **C23/SIMD (`--turbo`)** without a garbage collector, verifies contracts statically (`arrow prove`), and synthesizes deterministic logic into **Verilog RTL** (`arrow emit-verilog`).

## Key Features

| Capability | ArrowLang Mechanism | Benefit |
| :--- | :--- | :--- |
| **Zero-GC Memory** | Lexical `region` arenas | $O(1)$ bulk deallocation with zero runtime pauses |
| **Native Performance** | Cranelift JIT & C23/OpenMP (`--turbo`) | Fast local builds and auto-vectorized machine code |
| **Static Proofs** | `@pure`, `@contract`, `arrow prove` | Catches division-by-zero and bounds errors at compile time |
| **Hardware Synthesis** | `@pure @determinism`, `arrow emit-verilog` | Generates synthesizable Verilog modules for FPGA/ASIC |
| **AI & MCP Native** | `llms.txt`, `arrow-spec.json`, MCP Server | Direct compiler-verified tutoring in ChatGPT, Claude & Cursor |

## Installation

Download `arrow.exe` (Windows) or `arrow` (Linux/macOS) from [Releases](https://github.com/releases) and add it to `PATH`, or build from source:

```bash
git clone https://github.com.git
cd ArrowLang && cargo build --release --bin arrow
```

## Syntax Example

```arrow
@pure
@contract(requires: b > 0, ensures: result >= 0)
func div_safe(a: i64, b: i64) -> i64 {
    return a / b;
}

func main() {
    region scratch {
        println!(div_safe(42, 6));
    }
}
```

## Learn ArrowLang with AI

Paste `https://githubusercontent.com/llms-full.txt` into ChatGPT, Gemini, or Claude for step-by-step lessons, or run `python tools/arrow_mcp_server.py` in Cursor/Claude Desktop for live compiler verification.

## Author

Created by **Ifaz** (age 14), Bangladesh.
