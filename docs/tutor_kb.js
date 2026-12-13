window.TUTOR_KB = {
    "hello": "ArrowLang entry point programs start with `func main()`. The `println!` macro prints formatted text to stdout with a trailing newline.",
    "region": "Lexical regions (`region r { ... }`) scope memory allocations deterministically. When the region block exits, all contained memory is instantly reclaimed without garbage collection pauses.",
    "pipe": "The pipe operator (`|>`) passes the left-hand expression as the first argument to the right-hand function, enabling clean functional chaining like `nums |> vec_sum()`.",
    "turbo": "The `--turbo` flag compiles ArrowLang IR into portable C23 and invokes GCC with `-O3 -flto -fopenmp -ftree-vectorize` for hardware optimization.",
    "gpu": "Functions annotated with `@gpu` (`@gpu func kernel(...)`) compile directly into CUDA and OpenCL compute kernels for massively parallel thread execution.",
    "autodiff": "The `@autodiff` annotation automatically generates exact gradient and derivative functions for scientific computing and neural network backpropagation.",
    "contract": "Compile-time contracts (`@contract(x > 0)`) verify mathematical and logical invariants before binary generation, eliminating runtime check overhead.",
    "soa": "Structure-of-Arrays (`@soa`) transforms struct memory layouts into contiguous parallel arrays for cache-friendly SIMD vectorization.",
    "loop": "ArrowLang supports standard `for` and `while` loops alongside high-performance vector iterator methods like `vec_map` and `vec_filter`.",
    "func": "Functions are declared using `func name(param: type) -> return_type { ... }` with static type checking and zero runtime abstraction penalty.",
    "বাংলা": "অ্যারোলাং (ArrowLang) একটি স্ট্যাটিক্যালি টাইপড সিস্টেম ল্যাঙ্গুয়েজ যা লেক্সিক্যাল রিজিয়ন ও পাইপ সিনট্যাক্স সমর্থন করে।",
    "explain": "I can analyze your code line-by-line to explain its structural behavior and memory safety characteristics.",
    "bug": "I can help identify syntax errors and potential logical flaws in your ArrowLang code."
};
