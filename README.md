# ArrowLang

A statically typed systems and hardware-description language written in Rust. It compiles directly to native binaries via Cranelift JIT or C23/SIMD (`--turbo`) without a garbage collector, verifies contracts statically (`arrow prove`), and synthesizes deterministic functions into Verilog RTL (`arrow emit-verilog`).

## Install

1. Download `arrow.exe` (Windows) or `arrow` (Linux/macOS) from [Releases](https://github.com/releases) and add it to `PATH`.
2. Or build from source:
```bash
git clone https://github.com.git
cd ArrowLang && cargo build --release --bin arrow
```

## Learn Using Any AI

Paste `https://githubusercontent.com/llms-full.txt` into ChatGPT, Gemini, or Claude and ask it to teach ArrowLang step-by-step with `.arw` exercises. For live compiler-checked tutoring in Cursor or Claude Desktop, run `python tools/arrow_mcp_server.py`.

## Syntax Overview

```arrow
@pure
@contract(requires: b > 0, ensures: result >= 0)
func div_safe(a: i64, b: i64) -> i64 {
    return a / b;
}

func main() {
    region scratch {
        let mut total = 0;
        for i in 0..5 {
            total += div_safe(i * 10, 2);
        }
        println!(total);
    }
}
```

## CLI Commands

- `arrow check file.arw` ? Type and purity check
- `arrow prove file.arw` ? Static contract and bounds proof
- `arrow run --turbo file.arw` ? Native C23/SIMD execution
- `arrow emit-verilog file.arw` ? Generate Verilog RTL module

## Author

Created by **Ifaz** (age 14), Bangladesh.
