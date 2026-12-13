/* ArrowLang Offline Multilingual Smart Tutor Knowledge Base */
const TUTOR_KB = {
    "hello": "Hello! Welcome to ArrowLang. You can run code in the live IDE playground or ask me about syntax, regions, and optimization.",
    "region": "Lexical regions in ArrowLang (`region r { ... }`) scope memory allocations deterministically. When the region scope exits, memory is reclaimed instantly with zero garbage collection overhead.",
    "pipe": "The pipe operator (`|>`) passes the result of the left expression as the first argument to the right function, e.g., `let sum = nums |> vec_sum();`.",
    "turbo": "The `--turbo` flag compiles ArrowLang IR to portable C23 and invokes GCC with `-O3 -flto -fopenmp -ftree-vectorize -fwrapv` for maximum hardware performance.",
    "gpu": "Functions annotated with `@gpu` (`@gpu func kernel(...)`) are compiled directly into CUDA (.cu) and OpenCL (.cl) kernels for high-throughput parallel execution.",
    "autodiff": "The `@autodiff` annotation automatically generates gradient and derivative functions for scientific computing and neural network backpropagation.",
    "contract": "Compile-time contracts (`@contract(x > 0)`) verify mathematical and logical invariants before binary generation.",
    "soa": "Structure-of-Arrays (`@soa`) transforms struct layouts into contiguous parallel arrays for cache-friendly SIMD vectorization.",
    "fuzz": "ArrowLang includes a built-in differential fuzzer (`arrow fuzz --iterations 250`) comparing native Cranelift execution against --turbo C23 output."
};
