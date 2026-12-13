/* ArrowLang Mastery Quiz & Certification Questions */
const QUIZ_QUESTIONS = {
    "1": [
        {
            question: "What command compiles and runs an ArrowLang file natively?",
            options: ["arrow build", "arrow run file.arw", "cargo run", "gcc main.c"],
            correct: 1
        },
        {
            question: "Which keyword defines a main entry point function in ArrowLang?",
            options: ["fn main()", "func main()", "def main()", "function main()"],
            correct: 1
        },
        {
            question: "What macro is used to print values to stdout?",
            options: ["print!()", "println!()", "console.log()", "fmt::print()"],
            correct: 1
        }
    ],
    "2": [
        {
            question: "What does the pipe operator `|>` do in ArrowLang?",
            options: ["Bitwise OR", "Passes left expression as argument to right function", "Network socket redirection", "Parallel thread spawn"],
            correct: 1
        },
        {
            question: "How do you declare a mutable variable?",
            options: ["var x = 10;", "let mut x = 10;", "mutable x = 10;", "mut x = 10;"],
            correct: 1
        }
    ],
    "3": [
        {
            question: "How do you define a custom data structure in ArrowLang?",
            options: ["class Point", "struct Point", "type Point", "record Point"],
            correct: 1
        },
        {
            question: "Which keyword handles exhaustive pattern matching?",
            options: ["switch", "match", "case", "select"],
            correct: 1
        }
    ],
    "4": [
        {
            question: "What mechanism provides deterministic memory management without GC?",
            options: ["Reference counting and lexical regions", "Garbage collection", "Manual free()", "Global Arena"],
            correct: 0
        },
        {
            question: "Lexical regions are defined using which keyword block?",
            options: ["block r { }", "region r { }", "scope r { }", "lifetime r { }"],
            correct: 1
        }
    ],
    "5": [
        {
            question: "Which annotation enforces compile-time invariant checks?",
            options: ["@verify", "@contract", "@assert", "@check"],
            correct: 1
        }
    ],
    "6": [
        {
            question: "What backend does `--turbo` invoke?",
            options: ["C23 portable emission + GCC -O3 -flto", "LLVM bytecode", "Wasmtime JIT", "Python interpreter"],
            correct: 0
        },
        {
            question: "Which annotation transforms struct memory layout into Structure-of-Arrays?",
            options: ["@vector", "@soa", "@simd", "@parallel"],
            correct: 1
        }
    ],
    "7": [
        {
            question: "What does `@autodiff` automatically generate?",
            options: ["Unit tests", "Gradient/derivative functions", "GPU shaders", "JSON schema"],
            correct: 1
        }
    ],
    "8": [
        {
            question: "What kernels are emitted for `@gpu` functions?",
            options: ["CUDA (.cu) and OpenCL (.cl)", "DirectX shaders", "Vulkan SPIR-V", "Metal MSL"],
            correct: 0
        }
    ],
    "9": [
        {
            question: "What architectural feature powers ArrowNet async networking?",
            options: ["Supervised actor worker pools", "Single-threaded callbacks", "Blocking sockets", "OS threads per connection"],
            correct: 0
        }
    ],
    "10": [
        {
            question: "What hardware targets can ArrowLang emit directly?",
            options: ["Synthesizable Verilog RTL and bare-metal MMIO", "Java Bytecode", ".NET CLR", "JVM class files"],
            correct: 0
        }
    ],
    "11": [
        {
            question: "What does the differential fuzzer (`arrow fuzz`) compare?",
            options: ["Native Cranelift backend vs --turbo C23 backend", "Debug vs Release builds", "Windows vs Linux", "Rust vs C"],
            correct: 0
        }
    ],
    "12": [
        {
            question: "What cryptographic primitives are built into ArrowLang Ch 12?",
            options: ["Post-quantum lattice encryption and ZK-SNARKs", "MD5 hashing", "ROT13 cipher", "DES encryption"],
            correct: 0
        }
    ],
    "all": [
        {
            question: "1. What is the entry function signature in ArrowLang?",
            options: ["fn main()", "func main()", "def main()", "main()"],
            correct: 1
        },
        {
            question: "2. How does ArrowLang manage memory safely without GC pauses?",
            options: ["Lexical regions and ArrowARC", "Manual delete", "Reference cycles", "Tracing GC"],
            correct: 0
        },
        {
            question: "3. What does the pipe operator `|>` accomplish?",
            options: ["Functional composition and data flow", "Logical XOR", "Bit shift", "File redirection"],
            correct: 0
        },
        {
            question: "4. What does `--turbo` compile IR into?",
            options: ["C23 portable source + optimized GCC object", "Assembly", "WebAssembly", "LLVM IR"],
            correct: 0
        },
        {
            question: "5. Which annotation targets GPU CUDA and OpenCL kernels?",
            options: ["@gpu", "@cuda", "@kernel", "@parallel"],
            correct: 0
        },
        {
            question: "6. What does `arrow fuzz` do?",
            options: ["Differential fuzzing of Native vs Turbo backends", "Web fuzzing", "Network port scanning", "Memory leak detection"],
            correct: 0
        }
    ]
};
