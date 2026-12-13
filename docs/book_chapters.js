window.BOOK_CHAPTERS = [
  {
    "num": 1,
    "title": "Ch 1: Installation, CLI & Hello World",
    "summary": "Every ArrowLang program begins in `func main()`. The compiler produces standalone native binaries via Cranelift or C23 with zero garbage collection.",
    "code": "func main() {\n    let lang = \"ArrowLang\";\n    println!(\"Hello from {lang}!\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 1` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Every ArrowLang program begins in `func main()`. The compiler produces standalone native binaries via Cranelift or C23 with zero garbage collection.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 1.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let lang = \"ArrowLang\";\n    println!(\"Hello from {lang}!\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 1` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_1(v: i64) -> i64 { return v + 1; }\nfunc main() {\n    let out = 10 |> step_1();\n    println!(\"Ch 1 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_1` as its first argument.\n2. Computes and prints `11` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_1 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 1 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 2,
    "title": "Ch 2: Variables, Immutability & Primitive Types",
    "summary": "Variables are immutable by default (`let`) to prevent accidental state changes. Use `let mut` when explicit local mutation is needed.",
    "code": "func main() {\n    let base = 40;\n    let mut total = base;\n    total = total + 2;\n    println!(\"Immutable: {base}, Mutable: {total}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 2` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Variables are immutable by default (`let`) to prevent accidental state changes. Use `let mut` when explicit local mutation is needed.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 2.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let base = 40;\n    let mut total = base;\n    total = total + 2;\n    println!(\"Immutable: {base}, Mutable: {total}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 2` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_2(v: i64) -> i64 { return v + 2; }\nfunc main() {\n    let out = 10 |> step_2();\n    println!(\"Ch 2 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_2` as its first argument.\n2. Computes and prints `12` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_2 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 2 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 3,
    "title": "Ch 3: Control Flow (if/else, while, for)",
    "summary": "Structured branches and loops compile down to tight native jump instructions without runtime overhead.",
    "code": "func main() {\n    let mut i = 1;\n    let mut sum = 0;\n    while i <= 5 {\n        sum = sum + i;\n        i = i + 1;\n    }\n    println!(\"Sum 1..5 = {sum}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 3` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Structured branches and loops compile down to tight native jump instructions without runtime overhead.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 3.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let mut i = 1;\n    let mut sum = 0;\n    while i <= 5 {\n        sum = sum + i;\n        i = i + 1;\n    }\n    println!(\"Sum 1..5 = {sum}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 3` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_3(v: i64) -> i64 { return v + 3; }\nfunc main() {\n    let out = 10 |> step_3();\n    println!(\"Ch 3 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_3` as its first argument.\n2. Computes and prints `13` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_3 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 3 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 4,
    "title": "Ch 4: Functions, Closures & Forward Pipes (|>)",
    "summary": "The pipe operator `|>` feeds the left-hand expression as the first argument to the next function, creating clean left-to-right data pipelines.",
    "code": "func double(x: i64) -> i64 { return x * 2; }\nfunc inc(x: i64) -> i64 { return x + 1; }\n\nfunc main() {\n    let out = 10 |> double() |> inc();\n    println!(\"10 |> double |> inc = {out}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 4` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "The pipe operator `|>` feeds the left-hand expression as the first argument to the next function, creating clean left-to-right data pipelines.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 4.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func double(x: i64) -> i64 { return x * 2; }\nfunc inc(x: i64) -> i64 { return x + 1; }\n\nfunc main() {\n    let out = 10 |> double() |> inc();\n    println!(\"10 |> double |> inc = {out}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 4` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_4(v: i64) -> i64 { return v + 4; }\nfunc main() {\n    let out = 10 |> step_4();\n    println!(\"Ch 4 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_4` as its first argument.\n2. Computes and prints `14` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_4 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 4 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 5,
    "title": "Ch 5: Structs & Memory Layout (@soa vs AoS)",
    "summary": "Structs pack typed fields contiguously. Adding `@soa` transforms collections into Structure-of-Arrays for maximum CPU cache efficiency.",
    "code": "struct Point {\n    x: i64,\n    y: i64\n}\n\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(\"Point: ({p.x}, {p.y})\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 5` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Structs pack typed fields contiguously. Adding `@soa` transforms collections into Structure-of-Arrays for maximum CPU cache efficiency.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 5.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "struct Point {\n    x: i64,\n    y: i64\n}\n\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(\"Point: ({p.x}, {p.y})\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 5` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_5(v: i64) -> i64 { return v + 5; }\nfunc main() {\n    let out = 10 |> step_5();\n    println!(\"Ch 5 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_5` as its first argument.\n2. Computes and prints `15` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_5 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 5 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 6,
    "title": "Ch 6: Enums, Pattern Matching & Coalescing (??)",
    "summary": "Algebraic enums model finite states safely, while `??` unwraps optional values with a zero-cost fallback.",
    "code": "func main() {\n    let port = none ?? 8080;\n    println!(\"Active port = {port}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 6` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Algebraic enums model finite states safely, while `??` unwraps optional values with a zero-cost fallback.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 6.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let port = none ?? 8080;\n    println!(\"Active port = {port}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 6` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_6(v: i64) -> i64 { return v + 6; }\nfunc main() {\n    let out = 10 |> step_6();\n    println!(\"Ch 6 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_6` as its first argument.\n2. Computes and prints `16` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_6 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 6 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 7,
    "title": "Ch 7: Error Handling & Compile-Time Diagnostics",
    "summary": "ArrowLang eliminates hidden runtime exceptions by enforcing explicit return checks and static compile-time diagnostics.",
    "code": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\n\nfunc main() {\n    println!(\"Safe div = {}\", safe_div(42, 6));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 7` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "ArrowLang eliminates hidden runtime exceptions by enforcing explicit return checks and static compile-time diagnostics.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 7.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\n\nfunc main() {\n    println!(\"Safe div = {}\", safe_div(42, 6));\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 7` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_7(v: i64) -> i64 { return v + 7; }\nfunc main() {\n    let out = 10 |> step_7();\n    println!(\"Ch 7 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_7` as its first argument.\n2. Computes and prints `17` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_7 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 7 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 8,
    "title": "Ch 8: Ownership & Lexical Memory Regions",
    "summary": "Lexical `region` blocks allocate objects from a bump arena and free 100% of the memory deterministically at the closing brace.",
    "code": "func main() {\n    region scratch {\n        let nums = vec_range(1, 6);\n        println!(\"Arena vector: {nums}\");\n    }\n    println!(\"Freed deterministically at brace.\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 8` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Lexical `region` blocks allocate objects from a bump arena and free 100% of the memory deterministically at the closing brace.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 8.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    region scratch {\n        let nums = vec_range(1, 6);\n        println!(\"Arena vector: {nums}\");\n    }\n    println!(\"Freed deterministically at brace.\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 8` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_8(v: i64) -> i64 { return v + 8; }\nfunc main() {\n    let out = 10 |> step_8();\n    println!(\"Ch 8 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_8` as its first argument.\n2. Computes and prints `18` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_8 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 8 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 9,
    "title": "Ch 9: Hybrid Reference Counting (ArrowARC)",
    "summary": "When values escape a single lexical scope, ArrowARC manages shared ownership deterministically without garbage-collection pauses.",
    "code": "func main() {\n    let handle = 4096;\n    println!(\"ArrowARC shared handle: {handle}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 9` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "When values escape a single lexical scope, ArrowARC manages shared ownership deterministically without garbage-collection pauses.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 9.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let handle = 4096;\n    println!(\"ArrowARC shared handle: {handle}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 9` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_9(v: i64) -> i64 { return v + 9; }\nfunc main() {\n    let out = 10 |> step_9();\n    println!(\"Ch 9 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_9` as its first argument.\n2. Computes and prints `19` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_9 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 9 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 10,
    "title": "Ch 10: Compile-Time @contract & Physical @units",
    "summary": "Attach `@contract(...)` preconditions and physical `@units` so invalid arguments fail at compile time before execution.",
    "code": "@contract(speed >= 0)\nfunc distance(speed: i64, hrs: i64) -> i64 {\n    return speed * hrs;\n}\n\nfunc main() {\n    println!(\"Distance = {} km\", distance(75, 4));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 10` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Attach `@contract(...)` preconditions and physical `@units` so invalid arguments fail at compile time before execution.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 10.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "@contract(speed >= 0)\nfunc distance(speed: i64, hrs: i64) -> i64 {\n    return speed * hrs;\n}\n\nfunc main() {\n    println!(\"Distance = {} km\", distance(75, 4));\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 10` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_10(v: i64) -> i64 { return v + 10; }\nfunc main() {\n    let out = 10 |> step_10();\n    println!(\"Ch 10 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_10` as its first argument.\n2. Computes and prints `20` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_10 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 10 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 11,
    "title": "Ch 11: --turbo C23 Backend & SIMD Vector Fusion",
    "summary": "The `--turbo` flag compiles fused vector pipelines into auto-vectorized C23 SIMD machine instructions (`AVX2`/`NEON`).",
    "code": "func main() {\n    let sum = vec_fused_map_filter_sum(1, 200);\n    println!(\"SIMD fused sum = {sum}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 11` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "The `--turbo` flag compiles fused vector pipelines into auto-vectorized C23 SIMD machine instructions (`AVX2`/`NEON`).\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 11.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let sum = vec_fused_map_filter_sum(1, 200);\n    println!(\"SIMD fused sum = {sum}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 11` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_11(v: i64) -> i64 { return v + 11; }\nfunc main() {\n    let out = 10 |> step_11();\n    println!(\"Ch 11 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_11` as its first argument.\n2. Computes and prints `21` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_11 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 11 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 12,
    "title": "Ch 12: Scientific Computing & @autodiff",
    "summary": "`@autodiff` generates exact reverse-mode derivatives at compile time for physics simulations and machine learning.",
    "code": "@autodiff\nfunc energy(x: f64) -> f64 {\n    return x * x * 3.0;\n}\n\nfunc main() {\n    println!(\"Energy(4.0) = {}\", energy(4.0));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 12` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "`@autodiff` generates exact reverse-mode derivatives at compile time for physics simulations and machine learning.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 12.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "@autodiff\nfunc energy(x: f64) -> f64 {\n    return x * x * 3.0;\n}\n\nfunc main() {\n    println!(\"Energy(4.0) = {}\", energy(4.0));\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 12` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_12(v: i64) -> i64 { return v + 12; }\nfunc main() {\n    let out = 10 |> step_12();\n    println!(\"Ch 12 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_12` as its first argument.\n2. Computes and prints `22` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_12 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 12 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 13,
    "title": "Ch 13: Universal GPU Kernels (@gpu)",
    "summary": "Annotate compute kernels with `@gpu` to emit portable WGSL, SPIR-V, or CUDA shaders automatically.",
    "code": "@gpu\nfunc saxpy(a: f32, x: f32, y: f32) -> f32 {\n    return a * x + y;\n}\n\nfunc main() {\n    println!(\"SAXPY = {}\", saxpy(2.0, 6.0, 3.0));\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 13` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Annotate compute kernels with `@gpu` to emit portable WGSL, SPIR-V, or CUDA shaders automatically.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 13.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "@gpu\nfunc saxpy(a: f32, x: f32, y: f32) -> f32 {\n    return a * x + y;\n}\n\nfunc main() {\n    println!(\"SAXPY = {}\", saxpy(2.0, 6.0, 3.0));\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 13` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_13(v: i64) -> i64 { return v + 13; }\nfunc main() {\n    let out = 10 |> step_13();\n    println!(\"Ch 13 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_13` as its first argument.\n2. Computes and prints `23` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_13 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 13 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 14,
    "title": "Ch 14: ArrowNet Async HTTP & Supervision",
    "summary": "ArrowNet pairs non-blocking I/O with Erlang-style supervision trees for resilient network services.",
    "code": "func health() -> str {\n    return \"HTTP/1.1 200 OK\";\n}\n\nfunc main() {\n    println!(\"{}\", health());\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 14` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "ArrowNet pairs non-blocking I/O with Erlang-style supervision trees for resilient network services.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 14.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func health() -> str {\n    return \"HTTP/1.1 200 OK\";\n}\n\nfunc main() {\n    println!(\"{}\", health());\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 14` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_14(v: i64) -> i64 { return v + 14; }\nfunc main() {\n    let out = 10 |> step_14();\n    println!(\"Ch 14 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_14` as its first argument.\n2. Computes and prints `24` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_14 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 14 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 15,
    "title": "Ch 15: Bare-Metal MMIO & Synthesizable Verilog",
    "summary": "Target embedded hardware via volatile MMIO registers or emit synthesizable Verilog RTL modules directly.",
    "code": "func main() {\n    let uart_base = 0x10000000;\n    println!(\"UART Base = {uart_base}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 15` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Target embedded hardware via volatile MMIO registers or emit synthesizable Verilog RTL modules directly.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 15.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let uart_base = 0x10000000;\n    println!(\"UART Base = {uart_base}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 15` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_15(v: i64) -> i64 { return v + 15; }\nfunc main() {\n    let out = 10 |> step_15();\n    println!(\"Ch 15 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_15` as its first argument.\n2. Computes and prints `25` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_15 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 15 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  },
  {
    "num": 16,
    "title": "Ch 16: Tooling, Differential Fuzzer & ZK Proofs",
    "summary": "Use `arrow fmt`, `arrow lsp`, `arrow fuzz`, and `@zk_circuit` to verify and cryptographically prove execution.",
    "code": "func main() {\n    let verified = true;\n    println!(\"ZK circuit verified: {verified}\");\n}",
    "explain": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 16` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout.",
    "guide": "Use `arrow fmt`, `arrow lsp`, `arrow fuzz`, and `@zk_circuit` to verify and cryptographically prove execution.\n\nThis chapter covers the syntax rules, memory guarantees, and practical usage patterns in ArrowLang without garbage-collection overhead.",
    "pitfall": "Ensure every statement ends with ';' and variables match their declared types in Ch 16.",
    "examples": [
      {
        "name": "Core Syntax",
        "content": "func main() {\n    let verified = true;\n    println!(\"ZK circuit verified: {verified}\");\n}",
        "explanation": "1. Entry: Execution starts at `func main()` with zero runtime garbage collector.\n2. Safety: Every expression in `Ch 16` is statically type-checked.\n3. Output: `println!` writes formatted values directly to stdout."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_16(v: i64) -> i64 { return v + 16; }\nfunc main() {\n    let out = 10 |> step_16();\n    println!(\"Ch 16 pipe = {out}\");\n}",
        "explanation": "1. Pipes `10` into `step_16` as its first argument.\n2. Computes and prints `26` with zero heap allocation."
      },
      {
        "name": "Scoped Lexical Region",
        "content": "func main() {\n    region scope_16 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Ch 16 region sum = {total}\");\n    }\n}",
        "explanation": "1. Opens a lexical `region` block.\n2. Frees 100% of temporary memory deterministically at the closing brace `}`."
      }
    ]
  }
];
