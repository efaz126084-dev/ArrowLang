window.TUTOR_KB = {
    "hello": {
        topic: "hello",
        title: "Ch 1: Installation, CLI & Hello World",
        concept: "ArrowLang entry point programs start with the mandatory `func main()` declaration. The `println!` macro prints formatted text to stdout with a trailing newline character. At compile time, the Cranelift or C23 backend statically resolves all format specifiers and string interpolations, guaranteeing zero runtime formatting overhead, zero virtual machine warmup pauses, and zero string injection vulnerabilities.",
        code: "func main() {\n    let greeting = \"Hello, ArrowLang Systems!\";\n    println!(greeting);\n}",
        walkthrough: [
            "Line 1: `func main()` declares the standard program entry point without parameters or return type, resolved entirely at compile time.",
            "Line 2: `let greeting = ...` binds an immutable string literal to stack storage with static type inference (`str`).",
            "Line 3: `println!` is a compile-time macro that verifies formatting arguments and emits optimized direct system write instructions.",
            "Line 4: Closing brace terminates the main function scope and stack frame."
        ],
        pitfall: "Common Mistake: Forgetting statement-terminating semicolons (;) or defining a binary executable without `func main()`."
    },
    "region": {
        topic: "region",
        title: "Ch 8: Ownership & Lexical Memory Regions",
        concept: "Lexical memory regions (`region r { ... }`) scope memory allocations deterministically without garbage collection. When execution exits the lexical region block, all memory allocated within that scope is instantly reclaimed in O(1) time. This eliminates GC pauses, use-after-free bugs, and data races while maintaining predictable real-time performance guarantees.",
        code: "func main() {\n    region worker {\n        let mut batch_sum = 0;\n        batch_sum += 1500;\n        println!(batch_sum);\n    }\n}",
        walkthrough: [
            "Line 1: `func main()` initializes the program execution entry point.",
            "Line 2: `region worker` opens a deterministic lexical memory lifetime scope.",
            "Line 3: `let mut batch_sum = 0` allocates a mutable integer variable inside the region arena.",
            "Line 4: Accumulates calculation data directly in scoped memory.",
            "Line 5: `println!` outputs the evaluated sum.",
            "Line 6-7: Region scope terminates, triggering instant O(1) bulk memory reclamation."
        ],
        pitfall: "Common Mistake: Attempting to return pointers or references allocated inside a lexical region to outer scopes, which violates ownership lifetime rules."
    },
    "pipe": {
        topic: "pipe",
        title: "Ch 4: Functions, Closures & Forward Pipes",
        concept: "The forward pipe operator (`| >`) passes the left-hand expression as the first argument to the right-hand function call, enabling clean, readable functional data transformation chaining like `nums |> vec_sum()`. This eliminates deeply nested function calls and enhances readability while maintaining zero abstraction cost.",
        code: "func main() {\n    let nums = vec_range(1, 6);\n    let total = nums |> vec_sum();\n    println!(total);\n}",
        walkthrough: [
            "Line 1: Entry point initialization.",
            "Line 2: `vec_range(1, 6)` generates an immutable numeric vector sequence from 1 to 5.",
            "Line 3: `nums |> vec_sum()` pipes the vector into `vec_sum()`, equivalent to `vec_sum(nums)` but read left-to-right.",
            "Line 4: `println!` outputs the calculated summation result."
        ],
        pitfall: "Common Mistake: Piping into a function whose first parameter type does not match the left-hand expression type."
    }
};
