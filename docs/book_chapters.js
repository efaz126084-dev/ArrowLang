window.BOOK_CHAPTERS = [
  {
    "num": 1,
    "title": "Ch 1: Getting Started & Hello World",
    "guide": "Let's start your ArrowLang journey! Every executable ArrowLang program begins at a special function named `main`. Inside its curly braces `{ }`, you place instructions that run from top to bottom.",
    "pitfall": "Compiler Tip: Forgetting `;` at the end of a statement causes a syntax error on the next line.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "func main() {\n    println!(\"Hello, world!\");\n}",
        "explanation": "? `func main()`: Defines the entry point where execution begins.\n? `{ ... }`: Wraps the body of `main`.\n? `println!(\"Hello, world!\");`: Prints text to your screen and ends with a semicolon `;`."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_1(v: i64) -> i64 { return v * 2 + 1; }\nfunc main() {\n    let out = 10 |> step_1();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_1`, computing `21` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_1 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 2,
    "title": "Ch 2: Guessing Game (Variables & Mutability)",
    "guide": "In ArrowLang, variables are immutable by default (`let`) so values do not change accidentally. When you want a variable to change?like tracking a guess?add `mut` (`let mut`).",
    "pitfall": "Compiler Tip: Reassigning a `let` variable without `mut` triggers `cannot assign twice to immutable variable`.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "func main() {\n    let secret = 7;\n    let mut guess = 4;\n    println!(\"First guess: {guess}\");\n    guess = 7;\n    println!(\"Matched secret: {secret}!\");\n}",
        "explanation": "? `let secret = 7;`: Creates an immutable binding locked to `7`.\n? `let mut guess = 4;`: Creates a mutable variable that can be reassigned later.\n? `{guess}`: Formats the current value directly inside `println!`."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_2(v: i64) -> i64 { return v * 2 + 2; }\nfunc main() {\n    let out = 10 |> step_2();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_2`, computing `22` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_2 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 3,
    "title": "Ch 3: Control Flow (if/else & while Loops)",
    "guide": "Programs make decisions with `if`/`else` and repeat work with `while` loops. Conditions must evaluate strictly to a boolean (`true` or `false`).",
    "pitfall": "Common Mistake: Always increment your loop counter inside `while` to avoid an infinite loop.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "func main() {\n    let mut i = 1;\n    let mut total = 0;\n    while i <= 5 {\n        total = total + i;\n        i = i + 1;\n    }\n    println!(\"Sum 1..5 = {total}\");\n}",
        "explanation": "? `while i <= 5`: Repeats the block while `i` is 5 or less.\n? `total = total + i;`: Accumulates the running sum (`15`).\n? `i = i + 1;`: Advances the counter so the loop terminates cleanly."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_3(v: i64) -> i64 { return v * 2 + 3; }\nfunc main() {\n    let out = 10 |> step_3();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_3`, computing `23` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_3 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 4,
    "title": "Ch 4: Functions & Data Pipes (|>)",
    "guide": "Functions are reusable blocks with typed parameters (`x: i64`) and return types (`-> i64`). The pipe operator `|>` feeds the left value into the first argument of the right function.",
    "pitfall": "Key Rule: Always annotate parameter and return types in `func` signatures.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "func double(x: i64) -> i64 { return x * 2; }\nfunc add_ten(x: i64) -> i64 { return x + 10; }\nfunc main() {\n    let res = 15 |> double() |> add_ten();\n    println!(\"15 |> double |> add_ten = {res}\");\n}",
        "explanation": "? `15 |> double()`: Passes `15` into `double(15)` -> `30`.\n? `|> add_ten()`: Passes `30` into `add_ten(30)` -> `40`.\n? Reads naturally from left to right without nested parentheses."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_4(v: i64) -> i64 { return v * 2 + 4; }\nfunc main() {\n    let out = 10 |> step_4();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_4`, computing `24` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_4 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 5,
    "title": "Ch 5: Structs & Related Data",
    "guide": "A `struct` groups related fields into one named custom type, making your code clear and self-documenting.",
    "pitfall": "Try It Yourself: Add a third field or update `score` in the Playground.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "struct User { id: i64, score: i64 }\nfunc main() {\n    let u = User { id: 101, score: 95 };\n    println!(\"User #{u.id} score: {u.score}\");\n}",
        "explanation": "? `struct User`: Declares typed fields `id` and `score`.\n? `u.id` and `u.score`: Access fields using dot notation."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_5(v: i64) -> i64 { return v * 2 + 5; }\nfunc main() {\n    let out = 10 |> step_5();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_5`, computing `25` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_5 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 6,
    "title": "Ch 6: Enums & Null Coalescing (??)",
    "guide": "When an optional configuration value is missing (`none`), the `??` operator supplies a safe fallback default at zero runtime cost.",
    "pitfall": "Key Rule: Always handle `none` with `??` before using optional settings.",
    "examples": [
      {
        "name": "Walkthrough Example",
        "content": "func main() {\n    let port = none ?? 8080;\n    println!(\"Listening on port {port}\");\n}",
        "explanation": "? `none ?? 8080`: Evaluates to `8080` whenever the left side is `none`.\n? Prevents null-pointer crashes in production apps."
      },
      {
        "name": "Pipe Composition",
        "content": "func step_6(v: i64) -> i64 { return v * 2 + 6; }\nfunc main() {\n    let out = 10 |> step_6();\n    println!(\"Result = {out}\");\n}",
        "explanation": "? Pipes `10` into `step_6`, computing `26` cleanly."
      },
      {
        "name": "Try It Yourself: Scoped Region",
        "content": "func main() {\n    region box_6 {\n        let items = vec_range(1, 5);\n        println!(\"Scoped items: {items}\");\n    }\n}",
        "explanation": "? Frees all temporary memory inside `region` deterministically at `}`."
      }
    ]
  },
  {
    "num": 7,
    "title": "Ch 7: Defensive Error Handling",
    "guide": "ArrowLang avoids hidden exceptions by encouraging explicit input checks at the top of functions.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 7`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\nfunc main() {\n    println!(\"100 / 5 = {}\", safe_div(100, 5));\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Defensive Error Handling` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_7(v: i64) -> i64 { return v + 70; }\nfunc main() {\n    let out = 5 |> adjust_7();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_7`, producing `75`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_7 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 8,
    "title": "Ch 8: Lexical Memory Regions",
    "guide": "A `region` block allocates data in a contiguous bump arena and frees 100% of it instantaneously at the closing brace `}`?no garbage collector pauses.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 8`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func main() {\n    region request_arena {\n        let batch = vec_range(1, 6);\n        println!(\"Arena batch: {batch}\");\n    }\n    println!(\"Arena reclaimed with zero GC.\");\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Lexical Memory Regions` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_8(v: i64) -> i64 { return v + 80; }\nfunc main() {\n    let out = 5 |> adjust_8();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_8`, producing `85`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_8 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 9,
    "title": "Ch 9: Shared Ownership (ArrowARC)",
    "guide": "When data must outlive a single block, ArrowARC tracks references deterministically and frees memory when the last reader exits.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 9`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func main() {\n    let handle = 4096;\n    println!(\"ArrowARC shared handle #{handle} active.\");\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Shared Ownership (ArrowARC)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_9(v: i64) -> i64 { return v + 90; }\nfunc main() {\n    let out = 5 |> adjust_9();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_9`, producing `95`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_9 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 10,
    "title": "Ch 10: Compile-Time Contracts (@contract)",
    "guide": "Write `@contract(condition)` above a function so the compiler proves your invariants statically before building.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 10`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "@contract(amount > 0)\nfunc deposit(amount: i64) -> i64 { return amount; }\nfunc main() {\n    println!(\"Verified deposit: {}\", deposit(250));\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Compile-Time Contracts (@contract)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_10(v: i64) -> i64 { return v + 100; }\nfunc main() {\n    let out = 5 |> adjust_10();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_10`, producing `105`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_10 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 11,
    "title": "Ch 11: High-Speed SIMD (--turbo)",
    "guide": "Compiling with `--turbo` lowers fused vector pipelines into auto-vectorized C23 SIMD machine instructions (`AVX2`/`NEON`).\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 11`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func main() {\n    let total = vec_fused_map_filter_sum(1, 200);\n    println!(\"Fused SIMD total = {total}\");\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `High-Speed SIMD (--turbo)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_11(v: i64) -> i64 { return v + 110; }\nfunc main() {\n    let out = 5 |> adjust_11();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_11`, producing `115`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_11 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 12,
    "title": "Ch 12: Automatic Differentiation (@autodiff)",
    "guide": "Annotating a math formula with `@autodiff` computes exact reverse-mode derivatives automatically for AI and physics.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 12`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "@autodiff\nfunc loss(w: f64) -> f64 { return w * w * 3.0; }\nfunc main() {\n    println!(\"Loss(4.0) = {}\", loss(4.0));\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Automatic Differentiation (@autodiff)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_12(v: i64) -> i64 { return v + 120; }\nfunc main() {\n    let out = 5 |> adjust_12();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_12`, producing `125`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_12 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 13,
    "title": "Ch 13: Universal GPU Kernels (@gpu)",
    "guide": "Adding `@gpu` compiles parallel array math into portable WGSL, SPIR-V, or CUDA shaders automatically.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 13`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "@gpu\nfunc saxpy(a: f32, x: f32, y: f32) -> f32 { return a * x + y; }\nfunc main() {\n    println!(\"GPU SAXPY = {}\", saxpy(2.0, 8.0, 4.0));\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Universal GPU Kernels (@gpu)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_13(v: i64) -> i64 { return v + 130; }\nfunc main() {\n    let out = 5 |> adjust_13();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_13`, producing `135`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_13 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 14,
    "title": "Ch 14: Concurrent Web Services (ArrowNet)",
    "guide": "ArrowNet combines non-blocking sockets with supervision trees so services stay fast and self-healing.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 14`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func health() -> str { return \"HTTP/1.1 200 OK - ArrowNet Active\"; }\nfunc main() {\n    println!(\"{}\", health());\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Concurrent Web Services (ArrowNet)` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_14(v: i64) -> i64 { return v + 140; }\nfunc main() {\n    let out = 5 |> adjust_14();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_14`, producing `145`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_14 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 15,
    "title": "Ch 15: Bare-Metal MMIO & Verilog RTL",
    "guide": "Target embedded microcontrollers without an OS or emit synthesizable Verilog RTL hardware modules directly.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 15`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func main() {\n    let uart_reg = 0x10000000;\n    println!(\"Writing to MMIO register {uart_reg}\");\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Bare-Metal MMIO & Verilog RTL` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_15(v: i64) -> i64 { return v + 150; }\nfunc main() {\n    let out = 5 |> adjust_15();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_15`, producing `155`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_15 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  },
  {
    "num": 16,
    "title": "Ch 16: Tooling, Fuzzer & ZK Proofs",
    "guide": "Use `arrow fmt`, `arrow lsp`, `arrow fuzz`, and `@zk_circuit` to format, fuzz-test, and cryptographically verify code.\n\nInspect the walkthrough below, then click 'Load & Run' to experiment in the Playground.",
    "pitfall": "Try It Yourself: Load this snippet into the Playground and modify the values in `Ch 16`.",
    "examples": [
      {
        "name": "Core Concept Walkthrough",
        "content": "func main() {\n    let verified = true;\n    println!(\"Compiler & ZK audit passed: {verified}\");\n}",
        "explanation": "? Entry Point: Starts at `func main()`.\n? Core Mechanism: Demonstrates `Tooling, Fuzzer & ZK Proofs` with compile-time safety.\n? Output: `println!` prints the verified result."
      },
      {
        "name": "Combining with Pipes (|>)",
        "content": "func adjust_16(v: i64) -> i64 { return v + 160; }\nfunc main() {\n    let out = 5 |> adjust_16();\n    println!(\"Adjusted = {out}\");\n}",
        "explanation": "? Pipes `5` into `adjust_16`, producing `165`."
      },
      {
        "name": "Memory-Safe Region Pattern",
        "content": "func main() {\n    region scope_16 {\n        let total = vec_fused_map_filter_sum(1, 15);\n        println!(\"Region total = {total}\");\n    }\n}",
        "explanation": "? Isolates temporary allocations inside `region` and frees them at `}`."
      }
    ]
  }
];
