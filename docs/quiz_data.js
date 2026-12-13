/* ArrowLang Mastery Quiz & Certification Questions */
window.QUIZ_DATA = {
    "1": [
        { question: "What command compiles and runs an ArrowLang file natively?", options: ["arrow build", "arrow run file.arw", "cargo run", "gcc main.c"], correct: 1, explanation: "CLI command 'arrow run' invokes frontend and Cranelift backend." },
        { question: "Which keyword defines a main entry point function?", options: ["fn main()", "func main()", "def main()", "function main()"], correct: 1, explanation: "ArrowLang uses 'func main()'." },
        { question: "What macro prints values to standard output?", options: ["print!()", "println!()", "console.log()", "fmt::print()"], correct: 1, explanation: "'println!()' macro handles formatted output." }
    ],
    "2": [
        { question: "What does the pipe operator `|>` accomplish?", options: ["Bitwise OR", "Passes left expression as argument to right function", "Network redirection", "Thread spawn"], correct: 1, explanation: "Pipe operator '|>' enables functional chaining." },
        { question: "How do you declare a mutable variable?", options: ["var x = 10;", "let mut x = 10;", "mutable x = 10;", "mut x = 10;"], correct: 1, explanation: "'let mut' permits variable mutation." }
    ],
    "3": [
        { question: "How do you define a custom data structure?", options: ["class Point", "struct Point", "type Point", "record Point"], correct: 1, explanation: "'struct' keyword defines typed data containers." },
        { question: "Which keyword handles exhaustive pattern matching?", options: ["switch", "match", "case", "select"], correct: 1, explanation: "'match' construct ensures compile-time exhaustiveness." }
    ],
    "4": [
        { question: "What mechanism provides deterministic memory management without GC?", options: ["Reference counting and lexical regions", "Manual free()", "Global Arena", "Tracing GC"], correct: 0, explanation: "Lexical regions reclaim memory at scope exit without GC pauses." },
        { question: "Lexical regions are defined using which block syntax?", options: ["block r { }", "region r { }", "scope r { }", "lifetime r { }"], correct: 1, explanation: "'region r { ... }' scopes temporary allocations securely." }
    ],
    "5": [
        { question: "Which annotation enforces compile-time invariant contracts?", options: ["@verify", "@contract", "@assert", "@check"], correct: 1, explanation: "@contract(expression) verifies preconditions at compile time." }
    ],
    "6": [
        { question: "What backend does `--turbo` invoke?", options: ["C23 portable emission + GCC -O3 -flto", "LLVM bytecode", "Wasmtime JIT", "Python interpreter"], correct: 0, explanation: "--turbo emits C23 and compiles via GCC with optimization." },
        { question: "Which annotation transforms struct memory layout into Structure-of-Arrays?", options: ["@vector", "@soa", "@simd", "@parallel"], correct: 1, explanation: "@soa reorganizes structs into contiguous arrays for SIMD." }
    ],
    "7": [
        { question: "What does `@autodiff` automatically generate?", options: ["Unit tests", "Gradient/derivative functions", "GPU shaders", "JSON schema"], correct: 1, explanation: "@autodiff produces exact derivative functions." }
    ],
    "8": [
        { question: "What kernels are emitted for `@gpu` functions?", options: ["CUDA (.cu) and OpenCL (.cl)", "DirectX shaders", "Vulkan SPIR-V", "Metal MSL"], correct: 0, explanation: "@gpu generates native CUDA and OpenCL compute kernels." }
    ],
    "9": [
        { question: "What architectural feature powers ArrowNet async networking?", options: ["Supervised actor worker pools", "Single-threaded callbacks", "Blocking sockets", "OS threads"], correct: 0, explanation: "ArrowNet provides async networking backed by actor workers." }
    ],
    "10": [
        { question: "What hardware targets can ArrowLang emit directly?", options: ["Synthesizable Verilog RTL and bare-metal MMIO", "Java Bytecode", ".NET CLR", "JVM class files"], correct: 0, explanation: "ArrowLang supports Verilog hardware synthesis and MMIO." }
    ],
    "11": [
        { question: "What does the differential fuzzer (`arrow fuzz`) compare?", options: ["Native Cranelift backend vs --turbo C23 backend", "Debug vs Release builds", "Windows vs Linux", "Rust vs C"], correct: 0, explanation: "Differential fuzzing ensures semantic equivalence between compiler backends." }
    ],
    "12": [
        { question: "What cryptographic primitives are built into ArrowLang Ch 12?", options: ["Post-quantum lattice encryption and ZK-SNARKs", "MD5 hashing", "ROT13 cipher", "DES encryption"], correct: 0, explanation: "Chapter 12 covers post-quantum cryptography and zero-knowledge proofs." }
    ],
    "all": [
        { question: "1. Entry function signature?", options: ["fn main()", "func main()", "def main()", "main()"], correct: 1, explanation: "ArrowLang uses 'func main()'." },
        { question: "2. Memory management?", options: ["Lexical regions and deterministic lifetimes", "Manual delete", "Reference cycles", "Tracing GC"], correct: 0, explanation: "Lexical regions reclaim memory deterministically." },
        { question: "3. Pipe operator?", options: ["Functional data flow transformation", "Logical XOR", "Bit shift", "File redirection"], correct: 0, explanation: "Pipe operator chains data transformations." },
        { question: "4. --turbo backend?", options: ["C23 portable source + optimized GCC binary", "Assembly", "WebAssembly", "LLVM IR"], correct: 0, explanation: "--turbo emits C23 and compiles via GCC -O3." }
    ]
};
window.QUIZ_QUESTIONS = window.QUIZ_DATA;
