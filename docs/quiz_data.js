window.QUIZ_DATA = {
    "1": [
        { question: "What keyword defines the main entry point function in ArrowLang?", options: ["fn main()", "func main()", "def main()", "main()"], correct: 1, explanation: "ArrowLang uses 'func main()' as the standard program entry point." },
        { question: "Which macro outputs formatted text to standard output with a newline?", options: ["print!()", "println!()", "console.log()", "fmt::print()"], correct: 1, explanation: "println!() is the built-in macro for stdout printing." },
        { question: "How are inline comments written in ArrowLang?", options: ["# comment", "// comment", "/* comment */", "-- comment"], correct: 1, explanation: "ArrowLang uses C-style double-slash '//' for line comments." }
    ],
    "2": [
        { question: "What is the purpose of the pipe operator `|>`?", options: ["Bitwise OR", "Passes left-hand expression as first argument to right function", "Network socket redirection", "Thread spawning"], correct: 1, explanation: "The pipe operator '|>' chains functional data transformations." },
        { question: "How do you declare a mutable variable binding?", options: ["var x = 10;", "let mut x = 10;", "mutable x = 10;", "mut x = 10;"], correct: 1, explanation: "'let mut' explicitly permits subsequent variable mutation." },
        { question: "What happens when you reassign an immutable `let` binding without `mut`?", options: ["It mutates silently", "A compile-time error is triggered", "A runtime panic occurs", "Undefined behavior"], correct: 1, explanation: "Immutability is enforced at compile time." }
    ],
    "3": [
        { question: "Which keyword defines a custom structured data record?", options: ["class", "struct", "type", "record"], correct: 1, explanation: "'struct' defines statically typed data containers." },
        { question: "How do you access fields of a struct instance `p`?", options: ["p->x", "p.x", "p[x]", "p::x"], correct: 1, explanation: "ArrowLang uses dot notation 'p.x' for zero-overhead field access." },
        { question: "Which construct handles pattern matching exhaustively?", options: ["switch", "match", "case", "select"], correct: 1, explanation: "The 'match' expression ensures all possible variants are handled." }
    ],
    "4": [
        { question: "What mechanism provides deterministic memory management without garbage collection?", options: ["Reference counting and lexical memory regions", "Manual free() calls", "Global arena allocator", "Tracing garbage collector"], correct: 0, explanation: "Lexical regions reclaim memory deterministically at scope exit." },
        { question: "How are lexical memory regions scoped in code?", options: ["scope r { }", "region r { }", "lifetime r { }", "block r { }"], correct: 1, explanation: "'region r { ... }' bounds temporary allocations securely." },
        { question: "What is a common pitfall when using lexical regions?", options: ["Returning inner region references to outer scopes", "Allocating too fast", "Using too many threads", "Integer overflow"], correct: 0, explanation: "Pointers allocated inside a region cannot outlive that region scope." }
    ],
    "5": [
        { question: "Which annotation verifies mathematical and logical invariants at compile time?", options: ["@verify", "@contract", "@assert", "@check"], correct: 1, explanation: "@contract(expression) enforces preconditions before code emission." },
        { question: "What happens if a `@contract` precondition fails during compilation?", options: ["A runtime warning is logged", "Compilation fails with an error", "Code is optimized out", "Undefined behavior"], correct: 1, explanation: "Contract violations are compile-time errors." }
    ],
    "6": [
        { question: "What backend does the `--turbo` compilation flag invoke?", options: ["C23 portable source emission + optimized GCC -O3", "LLVM bytecode", "Wasmtime JIT", "Python interpreter"], correct: 0, explanation: "--turbo emits C23 and compiles via GCC with full vectorization." },
        { question: "Which annotation transforms struct memory layout into Structure-of-Arrays?", options: ["@vector", "@soa", "@simd", "@parallel"], correct: 1, explanation: "@soa reorganizes struct fields into contiguous arrays for SIMD units." }
    ],
    "7": [
        { question: "What does `@autodiff` automatically generate?", options: ["Unit tests", "Exact derivative and gradient functions", "GPU shaders", "JSON validation schemas"], correct: 1, explanation: "@autodiff produces derivative functions for scientific computing." }
    ],
    "8": [
        { question: "What hardware compute kernels are emitted for `@gpu` functions?", options: ["CUDA (.cu) and OpenCL (.cl)", "DirectX shaders", "Vulkan SPIR-V", "Metal MSL"], correct: 0, explanation: "@gpu generates native CUDA and OpenCL compute kernels." }
    ],
    "9": [
        { question: "What architecture powers ArrowNet asynchronous networking?", options: ["Supervised actor worker pools", "Single-threaded callbacks", "Blocking sockets", "OS threads per connection"], correct: 0, explanation: "ArrowNet provides high-throughput async networking via actor workers." }
    ],
    "10": [
        { question: "What hardware targets can ArrowLang emit directly besides CPU binaries?", options: ["Synthesizable Verilog RTL and bare-metal MMIO", "Java Bytecode", ".NET CLR", "JVM class files"], correct: 0, explanation: "ArrowLang supports Verilog hardware synthesis for FPGAs and MMIO." }
    ],
    "11": [
        { question: "What does the differential fuzzer (`arrow fuzz`) compare?", options: ["Native Cranelift execution against --turbo C23 output", "Debug vs Release builds", "Windows vs Linux execution", "Rust vs C performance"], correct: 0, explanation: "Differential fuzzing verifies semantic equivalence across compiler backends." }
    ],
    "12": [
        { question: "What cryptographic primitives are implemented in Chapter 12?", options: ["Post-quantum lattice encryption and zero-knowledge proofs", "MD5 hashing", "ROT13 cipher", "DES encryption"], correct: 0, explanation: "Chapter 12 covers post-quantum cryptography and ZK-SNARKs." }
    ],
    "13": [
        { question: "What hardware compute kernels are emitted for `@gpu` functions?", options: ["CUDA, SPIR-V, and WGSL compute kernels", "Java bytecode", "DirectX shaders", "Python bytecode"], correct: 0, explanation: "@gpu generates native CUDA, SPIR-V, and WGSL compute kernels for massively parallel execution." }
    ],
    "14": [
        { question: "What architecture powers ArrowNet asynchronous networking?", options: ["Supervised actor worker pools on epoll/kqueue", "Blocking socket threads", "Single-threaded callbacks", "OS thread per request"], correct: 0, explanation: "ArrowNet uses supervised actor worker pools for non-blocking message passing." }
    ],
    "15": [
        { question: "What low-level features does ArrowLang support for embedded systems?", options: ["Direct MMIO pointer intrinsics and Verilog RTL synthesis", "Assembly macros only", "Managed GC heap pointers", "Virtual machine bytecode"], correct: 0, explanation: "ArrowLang supports bare-metal MMIO registers and synthesizable Verilog RTL." }
    ],
    "16": [
        { question: "What tooling and security primitives are included in Chapter 16?", options: ["arrow fmt, arrow fix, arrow lsp, arrow fuzz, and post-quantum lattice crypto", "Garbage collection profiler", "Dynamic JIT debugger", "SQL database migrator"], correct: 0, explanation: "Chapter 16 covers ArrowLang compiler tooling and post-quantum cryptography / ZK proofs." }
    ],
    "all": []
};

// Populate 'all' with combined questions from chapters 1-16
window.QUIZ_DATA["all"] = [
    ...window.QUIZ_DATA["1"],
    ...window.QUIZ_DATA["2"],
    ...window.QUIZ_DATA["3"],
    ...window.QUIZ_DATA["4"],
    ...window.QUIZ_DATA["5"],
    ...window.QUIZ_DATA["6"],
    ...window.QUIZ_DATA["7"],
    ...window.QUIZ_DATA["8"],
    ...window.QUIZ_DATA["9"],
    ...window.QUIZ_DATA["10"],
    ...window.QUIZ_DATA["11"],
    ...window.QUIZ_DATA["12"],
    ...window.QUIZ_DATA["13"],
    ...window.QUIZ_DATA["14"],
    ...window.QUIZ_DATA["15"],
    ...window.QUIZ_DATA["16"]
];
window.QUIZ_QUESTIONS = window.QUIZ_DATA;
