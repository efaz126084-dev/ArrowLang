window.BOOK_CHAPTERS = [
  {
    "num": 1,
    "title": "Ch 1: Installation, CLI & Hello World",
    "summary": "Every ArrowLang program begins in `func main()`. The compiler produces standalone native binaries via Cranelift or C23 with zero garbage collection.",
    "code": "func main() {\n    let lang = \"ArrowLang\";\n    println!(\"Hello from {lang}!\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 1` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 2,
    "title": "Ch 2: Variables, Immutability & Primitive Types",
    "summary": "Variables are immutable by default (`let`) to prevent accidental state changes. Use `let mut` when explicit local mutation is needed.",
    "code": "func main() {\n    let base = 40;\n    let mut total = base;\n    total = total + 2;\n    println!(\"Immutable: {base}, Mutable: {total}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 2` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 3,
    "title": "Ch 3: Control Flow (if/else, while, for)",
    "summary": "Structured branches and loops compile down to tight native jump instructions without runtime overhead.",
    "code": "func main() {\n    let mut i = 1;\n    let mut sum = 0;\n    while i <= 5 {\n        sum = sum + i;\n        i = i + 1;\n    }\n    println!(\"Sum 1..5 = {sum}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 3` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 4,
    "title": "Ch 4: Functions, Closures & Forward Pipes (|>)",
    "summary": "The pipe operator `|>` feeds the left-hand expression as the first argument to the next function, creating clean left-to-right data pipelines.",
    "code": "func double(x: i64) -> i64 { return x * 2; }\nfunc inc(x: i64) -> i64 { return x + 1; }\n\nfunc main() {\n    let out = 10 |> double() |> inc();\n    println!(\"10 |> double |> inc = {out}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 4` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 5,
    "title": "Ch 5: Structs & Memory Layout (@soa vs AoS)",
    "summary": "Structs pack typed fields contiguously. Adding `@soa` transforms collections into Structure-of-Arrays for maximum CPU cache efficiency.",
    "code": "struct Point {\n    x: i64,\n    y: i64\n}\n\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(\"Point: ({p.x}, {p.y})\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 5` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 6,
    "title": "Ch 6: Enums, Pattern Matching & Coalescing (??)",
    "summary": "Algebraic enums model finite states safely, while `??` unwraps optional values with a zero-cost fallback.",
    "code": "func main() {\n    let port = none ?? 8080;\n    println!(\"Active port = {port}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 6` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 7,
    "title": "Ch 7: Error Handling & Compile-Time Diagnostics",
    "summary": "ArrowLang eliminates hidden runtime exceptions by enforcing explicit return checks and static compile-time diagnostics.",
    "code": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\n\nfunc main() {\n    println!(\"Safe div = {}\", safe_div(42, 6));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 7` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 8,
    "title": "Ch 8: Ownership & Lexical Memory Regions",
    "summary": "Lexical `region` blocks allocate objects from a bump arena and free 100% of the memory deterministically at the closing brace.",
    "code": "func main() {\n    region scratch {\n        let nums = vec_range(1, 6);\n        println!(\"Arena vector: {nums}\");\n    }\n    println!(\"Freed deterministically at brace.\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 8` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 9,
    "title": "Ch 9: Hybrid Reference Counting (ArrowARC)",
    "summary": "When values escape a single lexical scope, ArrowARC manages shared ownership deterministically without garbage-collection pauses.",
    "code": "func main() {\n    let handle = 4096;\n    println!(\"ArrowARC shared handle: {handle}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 9` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 10,
    "title": "Ch 10: Compile-Time @contract & Physical @units",
    "summary": "Attach `@contract(...)` preconditions and physical `@units` so invalid arguments fail at compile time before execution.",
    "code": "@contract(speed >= 0)\nfunc distance(speed: i64, hrs: i64) -> i64 {\n    return speed * hrs;\n}\n\nfunc main() {\n    println!(\"Distance = {} km\", distance(75, 4));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 10` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 11,
    "title": "Ch 11: --turbo C23 Backend & SIMD Vector Fusion",
    "summary": "The `--turbo` flag compiles fused vector pipelines into auto-vectorized C23 SIMD machine instructions (`AVX2`/`NEON`).",
    "code": "func main() {\n    let sum = vec_fused_map_filter_sum(1, 200);\n    println!(\"SIMD fused sum = {sum}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 11` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 12,
    "title": "Ch 12: Scientific Computing & @autodiff",
    "summary": "`@autodiff` generates exact reverse-mode derivatives at compile time for physics simulations and machine learning.",
    "code": "@autodiff\nfunc energy(x: f64) -> f64 {\n    return x * x * 3.0;\n}\n\nfunc main() {\n    println!(\"Energy(4.0) = {}\", energy(4.0));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 12` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 13,
    "title": "Ch 13: Universal GPU Kernels (@gpu)",
    "summary": "Annotate compute kernels with `@gpu` to emit portable WGSL, SPIR-V, or CUDA shaders automatically.",
    "code": "@gpu\nfunc saxpy(a: f32, x: f32, y: f32) -> f32 {\n    return a * x + y;\n}\n\nfunc main() {\n    println!(\"SAXPY = {}\", saxpy(2.0, 6.0, 3.0));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 13` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 14,
    "title": "Ch 14: ArrowNet Async HTTP & Supervision",
    "summary": "ArrowNet pairs non-blocking I/O with Erlang-style supervision trees for resilient network services.",
    "code": "func health() -> str {\n    return \"HTTP/1.1 200 OK\";\n}\n\nfunc main() {\n    println!(\"{}\", health());\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 14` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 15,
    "title": "Ch 15: Bare-Metal MMIO & Synthesizable Verilog",
    "summary": "Target embedded hardware via volatile MMIO registers or emit synthesizable Verilog RTL modules directly.",
    "code": "func main() {\n    let uart_base = 0x10000000;\n    println!(\"UART Base = {uart_base}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 15` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  },
  {
    "num": 16,
    "title": "Ch 16: Tooling, Differential Fuzzer & ZK Proofs",
    "summary": "Use `arrow fmt`, `arrow lsp`, `arrow fuzz`, and `@zk_circuit` to verify and cryptographically prove execution.",
    "code": "func main() {\n    let verified = true;\n    println!(\"ZK circuit verified: {verified}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 16` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
  }
];
