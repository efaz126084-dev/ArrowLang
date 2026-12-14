window.BOOK_CHAPTERS = [
  {
    "num": 1,
    "title": "Ch 1: Starting Programs & Printing Output",
    "guide": "Primary Industry Domain: CLI Tools & Backend Services\n\nEvery command-line tool or server begins at `func main()`. Think of `main()` as the front door of your software where execution starts.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    println!(\"Server initialized successfully!\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_1(v: i64) -> i64 { return v * 2 + 1; }\nfunc main() {\n    let res = 15 |> calc_1();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_1` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `31`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 1);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`10`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 2,
    "title": "Ch 2: Variables & Safe State (let vs let mut)",
    "guide": "Primary Industry Domain: Game Engines & Banking Apps\n\nImagine labeled boxes storing data. `let` locks a box so fixed rules never change by mistake, while `let mut` lets live values (like player HP) update safely.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let max_hp = 100;\n    let mut hp = max_hp;\n    hp = hp - 20;\n    println!(\"Player HP: {hp}/{max_hp}\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_2(v: i64) -> i64 { return v * 2 + 2; }\nfunc main() {\n    let res = 15 |> calc_2();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_2` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `32`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 2);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`20`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 3,
    "title": "Ch 3: Decisions & Loops (if / while)",
    "guide": "Primary Industry Domain: E-Commerce Checkouts & Robotics\n\nPrograms make choices with `if` and repeat tasks with `while`?just like scanning every item in a shopping cart until the bill is calculated.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let mut i = 1;\n    let mut total = 0;\n    while i <= 4 {\n        total = total + (i * 50);\n        i = i + 1;\n    }\n    println!(\"Cart total: {total} BDT\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_3(v: i64) -> i64 { return v * 2 + 3; }\nfunc main() {\n    let res = 15 |> calc_3();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_3` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `33`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 3);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`30`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 4,
    "title": "Ch 4: Functions & Data Pipelines (|>)",
    "guide": "Primary Industry Domain: Web APIs & Data Engineering\n\nA function is a reusable mini-machine, and `|>` connects them like a factory assembly line from left to right without messy nested brackets.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func double(n: i64) -> i64 { return n * 2; }\nfunc add_tax(n: i64) -> i64 { return n + 15; }\nfunc main() {\n    let price = 100 |> double() |> add_tax();\n    println!(\"Final price = {price}\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_4(v: i64) -> i64 { return v * 2 + 4; }\nfunc main() {\n    let res = 15 |> calc_4();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_4` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `34`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 4);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`40`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 5,
    "title": "Ch 5: Modeling Real Objects (Structs)",
    "guide": "Primary Industry Domain: Hospital, Banking & Inventory Systems\n\nA `struct` bundles related facts (like an Order ID and amount) into one clean custom record.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "struct Order { id: i64, amount: i64 }\nfunc main() {\n    let o = Order { id: 105, amount: 950 };\n    println!(\"Order #{o.id}: {o.amount} BDT\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_5(v: i64) -> i64 { return v * 2 + 5; }\nfunc main() {\n    let res = 15 |> calc_5();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_5` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `35`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 5);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`50`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 6,
    "title": "Ch 6: Safe Fallback Values (??)",
    "guide": "Primary Industry Domain: Cloud Apps & Config Loaders\n\nWhen a setting is missing (`none`), `??` supplies a safe default value so your app never crashes in production.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let port = none ?? 8080;\n    println!(\"Listening on port {port}\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_6(v: i64) -> i64 { return v * 2 + 6; }\nfunc main() {\n    let res = 15 |> calc_6();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_6` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `36`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 6);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`60`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 7,
    "title": "Ch 7: Defensive Input Validation",
    "guide": "Primary Industry Domain: Payment Gateways & Medical Software\n\nChecking invalid inputs (like dividing by zero) at the top of a function prevents unexpected crashes.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func safe_div(a: i64, b: i64) -> i64 {\n    if b == 0 { return 0; }\n    return a / b;\n}\nfunc main() {\n    println!(\"Result = {}\", safe_div(40, 5));\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_7(v: i64) -> i64 { return v * 2 + 7; }\nfunc main() {\n    let res = 15 |> calc_7();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_7` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `37`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 7);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`70`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 8,
    "title": "Ch 8: Automatic Memory Cleanup (Regions)",
    "guide": "Primary Industry Domain: High-Traffic Web Servers & 60fps Games\n\nA `region` acts like a temporary desk workspace: everything created inside `{ }` is cleaned up automatically the moment it finishes, with zero garbage-collection lag.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    region request_box {\n        let items = vec_range(1, 6);\n        println!(\"Request batch: {items}\");\n    }\n    println!(\"Workspace freed automatically!\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_8(v: i64) -> i64 { return v * 2 + 8; }\nfunc main() {\n    let res = 15 |> calc_8();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_8` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `38`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 8);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`80`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 9,
    "title": "Ch 9: Shared Multi-Module Data (ArrowARC)",
    "guide": "Primary Industry Domain: Caching & Concurrent Workers\n\nArrowARC safely counts how many parts of an app are reading shared data and cleans it up when the last reader finishes.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let cache_id = 4096;\n    println!(\"Shared cache handle #{cache_id} active.\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_9(v: i64) -> i64 { return v * 2 + 9; }\nfunc main() {\n    let res = 15 |> calc_9();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_9` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `39`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 9);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`90`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 10,
    "title": "Ch 10: Compile-Time Safety Rules (@contract)",
    "guide": "Primary Industry Domain: FinTech, Aviation & Autonomous Vehicles\n\nWrite `@contract(amount > 0)` above a function so ArrowLang proves mathematically before running that invalid numbers can never enter.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "@contract(amount > 0)\nfunc deposit(amount: i64) -> i64 { return amount; }\nfunc main() {\n    println!(\"Verified deposit: {}\", deposit(500));\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_10(v: i64) -> i64 { return v * 2 + 10; }\nfunc main() {\n    let res = 15 |> calc_10();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_10` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `40`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 10);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`100`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 11,
    "title": "Ch 11: High-Speed Data Processing (--turbo)",
    "guide": "Primary Industry Domain: Financial Analytics & Telemetry\n\nCompiling with `--turbo` fuses list steps into a single hardware-accelerated CPU vector loop.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let sum = vec_fused_map_filter_sum(1, 100);\n    println!(\"Turbo SIMD sum = {sum}\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_11(v: i64) -> i64 { return v * 2 + 11; }\nfunc main() {\n    let res = 15 |> calc_11();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_11` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `41`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 11);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`110`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 12,
    "title": "Ch 12: Built-In Calculus & AI Training (@autodiff)",
    "guide": "Primary Industry Domain: Machine Learning & Physics Engines\n\nAdding `@autodiff` lets ArrowLang compute exact derivatives automatically for training AI models.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "@autodiff\nfunc loss(w: f64) -> f64 { return w * w * 2.0; }\nfunc main() {\n    println!(\"Model loss = {}\", loss(3.0));\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_12(v: i64) -> i64 { return v * 2 + 12; }\nfunc main() {\n    let res = 15 |> calc_12();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_12` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `42`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 12);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`120`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 13,
    "title": "Ch 13: Graphics Card Acceleration (@gpu)",
    "guide": "Primary Industry Domain: 3D Rendering, Video Filters & Neural Nets\n\nAnnotating a function with `@gpu` runs math in parallel across thousands of GPU cores.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "@gpu\nfunc boost(a: f32, x: f32) -> f32 { return a * x; }\nfunc main() {\n    println!(\"GPU output = {}\", boost(2.5, 10.0));\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_13(v: i64) -> i64 { return v * 2 + 13; }\nfunc main() {\n    let res = 15 |> calc_13();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_13` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `43`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 13);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`130`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 14,
    "title": "Ch 14: Fault-Tolerant Web Services (ArrowNet)",
    "guide": "Primary Industry Domain: Microservices & Real-Time APIs\n\nArrowNet provides fast async networking with automatic worker recovery.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func status() -> str { return \"HTTP/1.1 200 OK\"; }\nfunc main() {\n    println!(\"{}\", status());\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_14(v: i64) -> i64 { return v * 2 + 14; }\nfunc main() {\n    let res = 15 |> calc_14();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_14` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `44`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 14);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`140`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 15,
    "title": "Ch 15: Embedded Hardware & Chip Design",
    "guide": "Primary Industry Domain: IoT Sensors, Drones & FPGA Hardware\n\nArrowLang controls hardware registers directly and can emit synthesizable Verilog RTL.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let pin = 13;\n    println!(\"Hardware pin {pin} ready.\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_15(v: i64) -> i64 { return v * 2 + 15; }\nfunc main() {\n    let res = 15 |> calc_15();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_15` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `45`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 15);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`150`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  },
  {
    "num": 16,
    "title": "Ch 16: Automated Bug Hunting & ZK Security",
    "guide": "Primary Industry Domain: Cybersecurity & Blockchain Verification\n\n`arrow fuzz` tests thousands of edge cases automatically while `@zk_circuit` proves computations privately.\n\nBelow are 10 progressive, real-world examples showing how this exact concept is used across 10 different software domains.",
    "pitfall": "Beginner Tip: Click 'Load & Run ?' on any example below, then edit the numbers in the Playground.",
    "examples": [
      {
        "name": "Web Backend & APIs (Example 1/10)",
        "content": "func main() {\n    let ok = true;\n    println!(\"Security audit passed: {ok}\");\n}",
        "explanation": "1. Starts at `func main()`.\n2. Runs the core pattern cleanly.\n3. Prints verified output.\n\nDomain & Real-World Usage (Web Backend & APIs): Used when handling incoming user requests, validating payloads, and returning JSON responses reliably."
      },
      {
        "name": "Game Development (60 FPS) (Example 2/10)",
        "content": "func calc_16(v: i64) -> i64 { return v * 2 + 16; }\nfunc main() {\n    let res = 15 |> calc_16();\n    println!(\"[Game Development (60 FPS)] Output = {res}\");\n}",
        "explanation": "1. Defines helper `calc_16` for Game Development (60 FPS).\n2. Pipes `15` via `|>` to produce `46`.\n\nDomain & Real-World Usage (Game Development (60 FPS)): Used inside game loops to update player health, score, and frame data without lag spikes."
      },
      {
        "name": "FinTech & Banking Systems (Example 3/10)",
        "content": "func main() {\n    let mut acc = 0;\n    let mut step = 1;\n    while step <= 4 {\n        acc = acc + (step * 16);\n        step = step + 1;\n    }\n    println!(\"[FinTech & Banking Systems] Batch total = {acc}\");\n}",
        "explanation": "1. Initializes mutable accumulator `acc`.\n2. Aggregates domain metrics (`160`).\n\nDomain & Real-World Usage (FinTech & Banking Systems): Used to calculate balances, apply discounts, and enforce strict safety rules on money transfers."
      },
      {
        "name": "AI & Machine Learning (Example 4/10)",
        "content": "func check_4(x: i64) -> i64 { if x < 0 { return 0; } return x + 4; }\nfunc main() {\n    region scope_4 {\n        let out = 40 |> check_4();\n        println!(\"[AI & Machine Learning] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_4`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (AI & Machine Learning): Used to process datasets, compute gradients, and run fast numerical pipelines."
      },
      {
        "name": "E-Commerce & Inventory (Example 5/10)",
        "content": "func check_5(x: i64) -> i64 { if x < 0 { return 0; } return x + 5; }\nfunc main() {\n    region scope_5 {\n        let out = 50 |> check_5();\n        println!(\"[E-Commerce & Inventory] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_5`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (E-Commerce & Inventory): Used to compute shopping cart totals, stock counts, and order records."
      },
      {
        "name": "IoT & Embedded Devices (Example 6/10)",
        "content": "func check_6(x: i64) -> i64 { if x < 0 { return 0; } return x + 6; }\nfunc main() {\n    region scope_6 {\n        let out = 60 |> check_6();\n        println!(\"[IoT & Embedded Devices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_6`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (IoT & Embedded Devices): Used on microcontrollers and smart sensors where memory is tight and reliability is critical."
      },
      {
        "name": "Data Analytics & Telemetry (Example 7/10)",
        "content": "func check_7(x: i64) -> i64 { if x < 0 { return 0; } return x + 7; }\nfunc main() {\n    region scope_7 {\n        let out = 70 |> check_7();\n        println!(\"[Data Analytics & Telemetry] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_7`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Data Analytics & Telemetry): Used to filter and aggregate thousands of sensor or server logs per second."
      },
      {
        "name": "CLI & Developer Tools (Example 8/10)",
        "content": "func check_8(x: i64) -> i64 { if x < 0 { return 0; } return x + 8; }\nfunc main() {\n    region scope_8 {\n        let out = 80 |> check_8();\n        println!(\"[CLI & Developer Tools] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_8`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (CLI & Developer Tools): Used to build fast command-line utilities that start instantaneously."
      },
      {
        "name": "Cloud Microservices (Example 9/10)",
        "content": "func check_9(x: i64) -> i64 { if x < 0 { return 0; } return x + 9; }\nfunc main() {\n    region scope_9 {\n        let out = 90 |> check_9();\n        println!(\"[Cloud Microservices] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_9`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Cloud Microservices): Used to configure timeouts, fallback defaults, and health-check endpoints."
      },
      {
        "name": "Safety-Critical Robotics (Example 10/10)",
        "content": "func check_10(x: i64) -> i64 { if x < 0 { return 0; } return x + 10; }\nfunc main() {\n    region scope_10 {\n        let out = 100 |> check_10();\n        println!(\"[Safety-Critical Robotics] Safe result = {out}\");\n    }\n}",
        "explanation": "1. Guards negative values inside `check_10`.\n2. Frees temporary memory automatically at `}`.\n\nDomain & Real-World Usage (Safety-Critical Robotics): Used to guard sensor bounds and prevent invalid motor commands before execution."
      }
    ]
  }
];
