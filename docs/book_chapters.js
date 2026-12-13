window.BOOK_CHAPTERS = [
  {
    "num": 1,
    "title": "Ch 1: Your Very First Program (Hello World)",
    "guide": "Welcome to programming! You do not need to know any other language to learn ArrowLang.\n\nThink of a computer program like a cooking recipe: the computer reads your instructions from top to bottom, one line at a time. Every ArrowLang program starts inside a block called `func main() { ... }`.",
    "pitfall": "Beginner Tip: Put double quotes around text, and end every instruction line with a semicolon `;`.",
    "examples": [
      {
        "name": "Printing Text",
        "content": "func main() {\n    println!(\"Hello! I am learning to code.\");\n}",
        "explanation": "Line 1 starts the program at `main()`. Line 2 prints your message on screen."
      },
      {
        "name": "Multiple Lines",
        "content": "func main() {\n    println!(\"Step 1: Wake up\");\n    println!(\"Step 2: Write ArrowLang\");\n}",
        "explanation": "Each `println!` prints one line in order from top to bottom."
      },
      {
        "name": "Simple Math",
        "content": "func main() {\n    println!(\"10 + 25 = {}\", 10 + 25);\n}",
        "explanation": "`{}` is a placeholder box where the answer `35` gets placed."
      }
    ]
  },
  {
    "num": 2,
    "title": "Ch 2: Variables (Storing Data in Boxes)",
    "guide": "Imagine cardboard boxes with labels on them to remember what is inside. In programming, those labeled boxes are called Variables.\n\nUse `let` to create a locked box whose value cannot change by mistake, or `let mut` when you want a changeable box (like a game score).",
    "pitfall": "Beginner Tip: Add `mut` (`let mut score = 0;`) whenever you plan to update a variable later.",
    "examples": [
      {
        "name": "Locked Box (let)",
        "content": "func main() {\n    let age = 20;\n    println!(\"My age is {age}\");\n}",
        "explanation": "`let age = 20` stores `20` in a box named `age`, and `{age}` prints it."
      },
      {
        "name": "Changeable Box (let mut)",
        "content": "func main() {\n    let mut score = 0;\n    score = score + 10;\n    println!(\"New score: {score}\");\n}",
        "explanation": "`let mut` lets you add `10` to `score` and save the updated number."
      },
      {
        "name": "Text and Numbers",
        "content": "func main() {\n    let city = \"Dhaka\";\n    let temp = 28;\n    println!(\"Weather in {city}: {temp}C\");\n}",
        "explanation": "`city` stores words and `temp` stores a whole number."
      }
    ]
  },
  {
    "num": 3,
    "title": "Ch 3: Making Decisions & Loops (if & while)",
    "guide": "Programs become smart when they can make choices (`if` / `else`) and repeat tasks automatically (`while`).\n\nAn `if` block runs only when a rule is true, and a `while` loop keeps repeating until its condition becomes false.",
    "pitfall": "Beginner Tip: Inside a `while` loop, always update your counter (`count = count + 1;`) so the loop finishes.",
    "examples": [
      {
        "name": "Checking a Score (if/else)",
        "content": "func main() {\n    let marks = 85;\n    if marks >= 50 {\n        println!(\"You passed!\");\n    } else {\n        println!(\"Try again.\");\n    }\n}",
        "explanation": "Since `85 >= 50` is true, the first block runs."
      },
      {
        "name": "Counting Loop (while)",
        "content": "func main() {\n    let mut i = 1;\n    while i <= 5 {\n        println!(\"Count: {i}\");\n        i = i + 1;\n    }\n}",
        "explanation": "Prints numbers `1` through `5` by adding `1` on each turn."
      },
      {
        "name": "Adding 1 to 5",
        "content": "func main() {\n    let mut i = 1;\n    let mut sum = 0;\n    while i <= 5 {\n        sum = sum + i;\n        i = i + 1;\n    }\n    println!(\"Total = {sum}\");\n}",
        "explanation": "Accumulates `1 + 2 + 3 + 4 + 5` into `sum` to print `15`."
      }
    ]
  },
  {
    "num": 4,
    "title": "Ch 4: Functions & Pipes (|>)",
    "guide": "A Function is a reusable mini-machine: give it an input, and it returns an answer (`return`).\n\nThe Pipe Operator (`|>`) connects functions like an assembly line from left to right: `10 |> double() |> add_five()`.",
    "pitfall": "Beginner Tip: Write `-> i64` after `()` when a function returns a whole number.",
    "examples": [
      {
        "name": "Simple Function",
        "content": "func double(n: i64) -> i64 {\n    return n * 2;\n}\nfunc main() {\n    println!(\"Double 7 = {}\", double(7));\n}",
        "explanation": "`double(7)` multiplies `7 * 2` and returns `14`."
      },
      {
        "name": "Left-to-Right Pipe (|>)",
        "content": "func double(n: i64) -> i64 { return n * 2; }\nfunc add_five(n: i64) -> i64 { return n + 5; }\nfunc main() {\n    let ans = 10 |> double() |> add_five();\n    println!(\"Result = {ans}\");\n}",
        "explanation": "`10` becomes `20` in `double()`, then `25` in `add_five()`."
      },
      {
        "name": "Pipe with Arguments",
        "content": "func mul(a: i64, b: i64) -> i64 { return a * b; }\nfunc main() {\n    println!(\"6 * 4 = {}\", 6 |> mul(4));\n}",
        "explanation": "`|>` passes `6` as the first input (`a`) and `4` as `b`."
      }
    ]
  },
  {
    "num": 5,
    "title": "Ch 5: Grouping Data (Structs)",
    "guide": "A `struct` bundles related information (like a Student's `id` and `score`) into one neat custom object.",
    "pitfall": "Beginner Tip: Access fields inside a struct using a dot, like `s.score`.",
    "examples": [
      {
        "name": "Student Struct",
        "content": "struct Student { id: i64, score: i64 }\nfunc main() {\n    let s = Student { id: 1, score: 95 };\n    println!(\"Student #{s.id} score: {s.score}\");\n}",
        "explanation": "Creates a `Student` object and reads `id` and `score`."
      },
      {
        "name": "Point Coordinates",
        "content": "struct Point { x: i64, y: i64 }\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(\"({p.x}, {p.y})\");\n}",
        "explanation": "Groups `x` and `y` together cleanly."
      },
      {
        "name": "Rectangle Area",
        "content": "struct Rect { w: i64, h: i64 }\nfunc main() {\n    let r = Rect { w: 8, h: 5 };\n    println!(\"Area = {}\", r.w * r.h);\n}",
        "explanation": "Multiplies `r.w` and `r.h` to print `40`."
      }
    ]
  },
  {
    "num": 6,
    "title": "Ch 6: Handling Missing Values (??)",
    "guide": "When a value is missing (`none`), the `??` operator safely substitutes a default backup value without crashing.",
    "pitfall": "Beginner Tip: Always provide a fallback after `??` for optional values.",
    "examples": [
      {
        "name": "Default Port",
        "content": "func main() {\n    let port = none ?? 8080;\n    println!(\"Port = {port}\");\n}",
        "explanation": "Since the left side is `none`, `port` becomes `8080`."
      },
      {
        "name": "Default Timeout",
        "content": "func main() {\n    let ms = none ?? 5000;\n    println!(\"Timeout = {ms} ms\");\n}",
        "explanation": "Falls back cleanly to `5000`."
      },
      {
        "name": "Default Retries",
        "content": "func main() {\n    let tries = none ?? 3;\n    println!(\"Tries = {tries}\");\n}",
        "explanation": "Uses `3` when no custom retry count is given."
      }
    ]
  },
  {
    "num": 7,
    "title": "Ch 7: Safe Functions & Error Checks",
    "guide": "Checking invalid inputs (such as dividing by zero) inside a function keeps your program safe from unexpected crashes.",
    "pitfall": "Beginner Tip: Check edge cases at the top of your function with an `if` statement.",
    "examples": [
      {
        "name": "Safe Division",
        "content": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\nfunc main() {\n    println!(\"20 / 4 = {}\", safe_div(20, 4));\n}",
        "explanation": "Returns `0` safely if `b` is zero instead of crashing."
      },
      {
        "name": "Clamping Numbers",
        "content": "func clamp(v: i64, max: i64) -> i64 {\n    if v > max { return max; }\n    return v;\n}\nfunc main() {\n    println!(\"Clamped = {}\", clamp(150, 100));\n}",
        "explanation": "Caps values above `100` down to `100`."
      },
      {
        "name": "Positive Guard",
        "content": "func abs_val(n: i64) -> i64 {\n    if n < 0 { return 0 - n; }\n    return n;\n}\nfunc main() {\n    println!(\"Abs(-9) = {}\", abs_val(-9));\n}",
        "explanation": "Converts negative numbers into positive ones."
      }
    ]
  },
  {
    "num": 8,
    "title": "Ch 8: Automatic Memory Cleanup (Regions)",
    "guide": "A `region` block works like a temporary workspace: everything created inside `{ }` is automatically cleaned up the instant the block ends?no manual `free()` or slow garbage collector needed.",
    "pitfall": "Beginner Tip: Keep temporary lists inside a `region` so memory stays clean.",
    "examples": [
      {
        "name": "Temporary Workspace",
        "content": "func main() {\n    region workspace {\n        let items = vec_range(1, 5);\n        println!(\"Items: {items}\");\n    }\n    println!(\"Workspace cleaned automatically!\");\n}",
        "explanation": "All memory inside `workspace` is freed at `}`."
      },
      {
        "name": "Fused Calculation",
        "content": "func main() {\n    region scratch {\n        let sum = vec_fused_map_filter_sum(1, 15);\n        println!(\"Sum = {sum}\");\n    }\n}",
        "explanation": "Computes inside a temporary region with zero leftover memory."
      },
      {
        "name": "Scoped List",
        "content": "func main() {\n    region batch {\n        let ids = vec_range(10, 14);\n        println!(\"Batch: {ids}\");\n    }\n}",
        "explanation": "Deterministic cleanup on scope exit."
      }
    ]
  },
  {
    "num": 9,
    "title": "Ch 9: Sharing Data Safely (ArrowARC)",
    "guide": "When two parts of a program need to read the same data, ArrowARC counts how many places use it and cleans it up when everyone is done.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "func main() {\n    let doc_id = 101;\n    println!(\"Document #{doc_id} shared safely.\");\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 9; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `19`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_9 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 10,
    "title": "Ch 10: Rules Checked Before Running (@contract)",
    "guide": "Write `@contract(price > 0)` above a function so ArrowLang verifies your rule before the program even starts.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "@contract(price > 0)\nfunc add_tax(price: i64) -> i64 {\n    return price + 5;\n}\nfunc main() {\n    println!(\"Total = {}\", add_tax(100));\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 10; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `20`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_10 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 11,
    "title": "Ch 11: Fast List Processing (--turbo)",
    "guide": "ArrowLang fuses multiple list operations into a single fast loop so your CPU finishes in microseconds.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "func main() {\n    let total = vec_fused_map_filter_sum(1, 50);\n    println!(\"Fast total = {total}\");\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 11; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `21`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_11 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 12,
    "title": "Ch 12: Built-In AI & Calculus Math (@autodiff)",
    "guide": "Writing `@autodiff` above a math formula lets ArrowLang compute exact slopes (derivatives) automatically for AI training.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "@autodiff\nfunc curve(x: f64) -> f64 {\n    return x * x;\n}\nfunc main() {\n    println!(\"Curve(5.0) = {}\", curve(5.0));\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 12; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `22`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_12 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 13,
    "title": "Ch 13: Running Code on Graphics Cards (@gpu)",
    "guide": "Adding `@gpu` runs your math across thousands of GPU cores in parallel.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "@gpu\nfunc boost(a: f32, x: f32) -> f32 {\n    return a * x;\n}\nfunc main() {\n    println!(\"GPU output = {}\", boost(3.0, 12.0));\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 13; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `23`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_13 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 14,
    "title": "Ch 14: Building Web Servers (ArrowNet)",
    "guide": "ArrowNet makes it simple to handle web requests quickly and reliably.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "func home() -> str {\n    return \"HTTP/1.1 200 OK - Hello!\";\n}\nfunc main() {\n    println!(\"{}\", home());\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 14; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `24`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_14 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 15,
    "title": "Ch 15: Hardware & Chip Design (Embedded & Verilog)",
    "guide": "ArrowLang talks directly to hardware pins and can even output Verilog chip designs.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "func main() {\n    let pin = 13;\n    println!(\"Hardware pin {pin} active.\");\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 15; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `25`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_15 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  },
  {
    "num": 16,
    "title": "Ch 16: Formatting, Bug Hunting & Security",
    "guide": "Use `arrow fmt` to format code, `arrow fuzz` to hunt bugs, and `@zk_circuit` for cryptographic proofs.",
    "pitfall": "Beginner Tip: Click Load & Run below to test and modify the numbers yourself.",
    "examples": [
      {
        "name": "Basic Example",
        "content": "func main() {\n    let secure = true;\n    println!(\"Verified: {secure}\");\n}",
        "explanation": "Runs inside `func main()` and prints the output clearly."
      },
      {
        "name": "Pipe Variation",
        "content": "func step(v: i64) -> i64 { return v + 16; }\nfunc main() {\n    println!(\"Result = {}\", 10 |> step());\n}",
        "explanation": "Pipes `10` into `step()` to get `26`."
      },
      {
        "name": "Clean Workspace",
        "content": "func main() {\n    region r_16 {\n        let s = vec_fused_map_filter_sum(1, 10);\n        println!(\"Sum = {s}\");\n    }\n}",
        "explanation": "Uses a `region` for automatic cleanup."
      }
    ]
  }
];
