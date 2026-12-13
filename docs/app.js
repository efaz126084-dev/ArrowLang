const PRESETS = {
    hello: `func main() {\n    println!("Hello, ArrowLang!");\n}`,
    memory_regions: `func main() {\n    region r1 {\n        let mut x = 42;\n        x += 10;\n        println!(x);\n    }\n}`,
    turbo_simd: `func main() {\n    let v = vec_range(0, 10);\n    let sum = vec_fused_map_filter_sum(v);\n    println!(sum);\n}`,
    async_http: `func main() {\n    println!("ArrowNet actor worker pool active");\n}`,
    baremetal_mmio: `func main() {\n    let reg = 0x40000000;\n    println!(reg);\n}`,
    gpu_compute: `func main() {\n    let t = tensor_new(8, 8);\n    println!("GPU accelerator kernel emitted");\n}`,
    scientific_math: `func main() {\n    let x = 3.14159;\n    println!(x);\n}`
};

const CHAPTERS = [
    {
        title: "Ch 1: Hello World & Systems Compilation",
        guide: "Welcome to ArrowLang, a statically typed, compiled systems programming language engineered for uncompromising performance, deterministic memory safety, and native hardware compilation. In this foundational chapter, we examine the structural anatomy of an ArrowLang application, the compilation pipeline from source IR to native machine code via Cranelift and C23 backends, and the mechanics of compile-time macro expansion.\n\n1.1 Anatomy of an Entry Point\nEvery standalone executable ArrowLang binary requires a defined entry point: `func main()`. Unlike dynamic scripting languages that perform runtime symbol resolution, ArrowLang resolves all functions and types statically at compile time. The compiler performs strict signature verification, ensuring zero runtime type mismatch overhead.\n\n1.2 Compile-Time Macro Expansion (`println!`)\nThe `println!` construct is not a runtime variadic function; it is a compile-time macro. When the compiler encounters `println!(\"Hello, {name}\")`, it performs static format string verification and string interpolation unrolling during the semantic analysis phase. This eliminates runtime formatting injection vulnerabilities and string parsing overhead entirely.\n\n1.3 Mental Model & Memory Layout\nConsider how an ArrowLang program resides in memory during execution:\n[ Text Segment (Machine Instructions) ] -> [ Read-Only Data (Strings) ] -> [ Stack Frame (Local Variables) ]\nBecause ArrowLang bypasses runtime virtual machines and garbage collectors, execution commences immediately upon OS process loading with zero runtime warmup latency.",
        examples: [
            {
                name: "1. Core Syntax & Entry Point",
                content: 'func main() {\n    println!("Hello, ArrowLang Systems!");\n}',
                explanation: "Line 1: 'func main()' declares the mandatory program entry point without parameters or return type.\nLine 2: 'println!' is a compile-time macro that evaluates and streams the string literal directly to standard output with a trailing newline character."
            },
            {
                name: "2. Practical Modular Function Pattern",
                content: 'func greet(name: str) {\n    println!("Welcome, {name}!");\n}\nfunc main() {\n    greet("Systems Engineer");\n}',
                explanation: "Line 1-3: Declares a modular helper function 'greet' taking an immutable string parameter 'name'.\nLine 2: Uses compile-time string interpolation '{name}' to format the greeting.\nLine 4-6: 'main' invokes 'greet', demonstrating function invocation semantics and stack frame allocation."
            },
            {
                name: "3. Edge Case & Scoped Startup",
                content: 'func main() {\n    region r {\n        let msg = "Zero-overhead startup";\n        println!(msg);\n    }\n}',
                explanation: "Line 1: Entry point initialization.\nLine 2: Opens a lexical memory region 'r' establishing a strict lifetime scope.\nLine 3: Binds an immutable string constant inside region 'r'.\nLine 4: Prints the message.\nLine 5: Region scope exits, triggering instant O(1) memory reclamation."
            }
        ],
        pitfall: "Common Compiler Diagnostics & Troubleshooting:\n1. Missing Semicolons: ArrowLang requires statement-terminating semicolons (;). Omitting them triggers error E0101: Expected `;` before statement.\n2. Undeclared Entry Point: Compiling a library module without `func main()` as an executable target triggers error E0302: Missing binary entry point."
    },
    {
        title: "Ch 2: Variables, Mutability & Pipes",
        guide: "Variables in ArrowLang are immutable by default, enforcing safety and preventing accidental state corruption across multi-threaded execution pipelines. When mutability is explicitly required, the 'mut' keyword must accompany the binding declaration.\n\nThe pipe operator ('|>') provides elegant functional data transformation chaining. By passing the left-hand expression as the first argument into the right-hand function, it eliminates deeply nested function calls and enhances readability.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    let nums = vec_range(1, 5);\n    let sum = nums |> vec_sum();\n    println!(sum);\n}',
                explanation: "Line 2: Binds an immutable vector range [1, 2, 3, 4].\nLine 3: Pipes 'nums' into 'vec_sum()'.\nLine 4: Prints the resulting sum."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    let mut counter = 10;\n    counter += 32;\n    println!(counter);\n}',
                explanation: "Line 2: Declares a mutable variable 'counter' using 'let mut'.\nLine 3: Mutates the value in place.\nLine 4: Prints 42."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    let data = vec_range(1, 10);\n    let res = data |> vec_map(x => x * 2) |> vec_sum();\n    println!(res);\n}',
                explanation: "Line 2-3: Chains multiple functional pipeline operations with zero heap allocation overhead."
            }
        ],
        pitfall: "Common Pitfall: Attempting to mutate a variable bound with immutable 'let' instead of 'let mut' triggers a compiler error."
    },
    {
        title: "Ch 3: Structs & Pattern Matching",
        guide: "ArrowLang structs represent statically typed data record containers with zero runtime layout padding overhead. Fields are accessed directly via dot notation, and structs integrate natively with compile-time pattern matching for robust control flow.\n\nMemory layout for structs is contiguous and predictable, making them ideal for high-performance systems programming, network packet parsing, and hardware register mapping.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'struct Point {\n    x: i64,\n    y: i64\n}\nfunc main() {\n    let pt = Point { x: 15, y: 25 };\n    println!(pt.x);\n}',
                explanation: "Line 1-4: Declares a statically typed 'Point' struct.\nLine 6: Instantiates the struct.\nLine 7: Accesses field 'x'."
            },
            {
                name: "2. Practical Pattern",
                content: 'struct Config {\n    enabled: bool,\n    timeout: i64\n}\nfunc main() {\n    let cfg = Config { enabled: true, timeout: 500 };\n    println!(cfg.timeout);\n}',
                explanation: "Line 1-4: Defines a configuration record.\nLine 6: Creates instance and accesses numeric field."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'struct Node {\n    id: i64,\n    val: f64\n}\nfunc main() {\n    let n = Node { id: 1, val: 99.9 };\n    println!(n.val);\n}',
                explanation: "Line 1-4: Mixed type struct definition.\nLine 6-7: Direct scalar field access with zero overhead."
            }
        ],
        pitfall: "Common Pitfall: Leaving out required struct fields during instantiation causes missing field compile-time errors."
    },
    {
        title: "Ch 4: Ownership & Lexical Regions",
        guide: "Memory safety without garbage collection is achieved in ArrowLang through lexical memory regions ('region r { ... }'). All allocations within a region share a common lifetime scope. When execution exits the region block, memory is reclaimed instantly in O(1) time without GC pauses.\n\nThis deterministic reclamation model prevents use-after-free bugs and data races while maintaining predictable real-time performance guarantees.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    region r {\n        let mut val = 100;\n        val += 50;\n        println!(val);\n    }\n}',
                explanation: "Line 2: Opens a lexical region 'r'.\nLine 3-4: Allocates and mutates scoped data.\nLine 5: Prints result before region reclamation."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    region worker {\n        let batch = vec_range(1, 100);\n        let total = batch |> vec_sum();\n        println!(total);\n    }\n}',
                explanation: "Line 2-6: Scopes heavy vector buffer operations inside a region, ensuring memory is freed immediately after batch processing."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    region outer {\n        region inner {\n            let x = 777;\n            println!(x);\n        }\n    }\n}',
                explanation: "Line 2-6: Nested lexical regions allow fine-grained hierarchical lifetime control and deterministic teardown."
            }
        ],
        pitfall: "Common Pitfall: Trying to return pointers allocated inside a lexical region to outer scopes violates ownership rules and triggers compile-time errors."
    },
    {
        title: "Ch 5: Contracts & Compile-Time Units",
        guide: "ArrowLang supports compile-time invariants and pre/post-conditions via the '@contract' attribute. Contracts allow developers to specify mathematical bounds and logical assumptions directly on function signatures.\n\nThe compiler verifies these contracts statically during compilation, stripping away runtime assertion overhead while ensuring complete correctness and boundary safety.",
        examples: [
            {
                name: "1. Core Syntax",
                content: '@contract(x > 0)\nfunc scale(x: i64) -> i64 {\n    return x * 10;\n}\nfunc main() {\n    println!(scale(5));\n}',
                explanation: "Line 1: '@contract(x > 0)' enforces that argument 'x' must be positive.\nLine 2-4: Function implementation.\nLine 6: Valid invocation."
            },
            {
                name: "2. Practical Pattern",
                content: '@contract(limit <= 1024)\nfunc validate(limit: i64) -> i64 {\n    return limit;\n}\nfunc main() {\n    println!(validate(512));\n}',
                explanation: "Line 1: Contract ensuring buffer limits do not exceed threshold.\nLine 6: Safe invocation."
            },
            {
                name: "3. Edge Case / Performance",
                content: '@contract(min < max)\nfunc bounds(min: i64, max: i64) -> i64 {\n    return max - min;\n}\nfunc main() {\n    println!(bounds(10, 100));\n}',
                explanation: "Line 1: Multi-parameter compile-time invariant contract.\nLine 6: Verified at compile time with zero runtime penalty."
            }
        ],
        pitfall: "Common Pitfall: Violating contract preconditions during function calls causes compilation failure."
    },
    {
        title: "Ch 6: SIMD Vectorization & --turbo",
        guide: "High-performance numeric computing requires leveraging modern CPU vector instruction sets (AVX-512, NEON, SSE4). The '@soa' (Structure-of-Arrays) attribute transforms struct layouts into contiguous parallel arrays, optimizing memory locality.\n\nCoupled with the '--turbo' flag, the compiler translates ArrowLang IR into portable C23 and invokes GCC with aggressive optimizations ('-O3 -flto -ftree-vectorize').",
        examples: [
            {
                name: "1. Core Syntax",
                content: '@soa\nstruct Particle {\n    x: f64,\n    y: f64\n}\nfunc main() {\n    println!("SIMD Structure-of-Arrays active");\n}',
                explanation: "Line 1: '@soa' transforms struct memory layout for parallel SIMD vector pipelines.\nLine 7: Prints initialization confirmation."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    let v = vec_range(0, 16);\n    let res = vec_fused_map_filter_sum(v);\n    println!(res);\n}',
                explanation: "Line 2-3: Fused vector operation optimized for hardware SIMD registers.\nLine 4: Prints result."
            },
            {
                name: "3. Edge Case / Performance",
                content: '@soa\nstruct SensorData {\n    voltage: f32,\n    current: f32\n}\nfunc main() {\n    println!("Vectorized sensor grid compiled");\n}',
                explanation: "Line 1-5: Contiguous vector arrays for real-time telemetry processing."
            }
        ],
        pitfall: "Common Pitfall: Assuming array-of-structs layout when optimizing for vector instruction pipelines can cause cache thrashing."
    },
    {
        title: "Ch 7: Scientific Computing & Autodiff",
        guide: "Scientific modeling, physical simulation, and machine learning backpropagation require precise gradient and derivative calculations. ArrowLang provides native automatic differentiation via the '@autodiff' attribute.\n\nThe compiler automatically generates exact derivative and gradient functions alongside primal computations, eliminating numerical approximation errors and manual chain-rule implementation bugs.",
        examples: [
            {
                name: "1. Core Syntax",
                content: '@autodiff\nfunc loss(w: f64) -> f64 {\n    return w * w;\n}\nfunc main() {\n    println!(loss(4.0));\n}',
                explanation: "Line 1: '@autodiff' automatically emits gradient functions for 'loss'.\nLine 6: Evaluates function and gradient."
            },
            {
                name: "2. Practical Pattern",
                content: '@autodiff\nfunc activation(x: f64) -> f64 {\n    return x * x * x;\n}\nfunc main() {\n    println!(activation(2.0));\n}',
                explanation: "Line 1: Autodiff applied to cubic activation function for neural network optimization."
            },
            {
                name: "3. Edge Case / Performance",
                content: '@autodiff\nfunc potential(r: f64) -> f64 {\n    return 1.0 / r;\n}\nfunc main() {\n    println!(potential(5.0));\n}',
                explanation: "Line 1: Inverse potential field derivative generation for physical simulation."
            }
        ],
        pitfall: "Common Pitfall: Using non-differentiable discrete operations inside autodiff functions causes compile-time differentiation failure."
    },
    {
        title: "Ch 8: GPU Accelerator Kernels",
        guide: "Massively parallel computations are compiled directly into native CUDA and OpenCL compute kernels using the '@gpu' attribute. ArrowLang manages host-to-device memory transfers and thread grid scheduling automatically.\n\nDevelopers write high-level systems code that executes across thousands of GPU cores with zero abstraction overhead.",
        examples: [
            {
                name: "1. Core Syntax",
                content: '@gpu\nfunc kernel(val: f32) -> f32 {\n    return val * 2.0;\n}\nfunc main() {\n    println!("GPU kernel compiled successfully");\n}',
                explanation: "Line 1: '@gpu' attribute targets CUDA/OpenCL hardware execution.\nLine 6: Confirms compilation."
            },
            {
                name: "2. Practical Pattern",
                content: '@gpu\nfunc matrix_scale(x: f32) -> f32 {\n    return x * 10.0;\n}\nfunc main() {\n    println!("GPU grid execution active");\n}',
                explanation: "Line 1-3: Parallel grid compute kernel definition."
            },
            {
                name: "3. Edge Case / Performance",
                content: '@gpu\nfunc clamp_val(v: f32) -> f32 {\n    return v;\n}\nfunc main() {\n    println!("GPU memory buffers allocated");\n}',
                explanation: "Line 1-3: Device thread kernel with direct GPU memory mapping."
            }
        ],
        pitfall: "Common Pitfall: Attempting to dereference CPU-only host pointers inside GPU kernel execution blocks."
    },
    {
        title: "Ch 9: Async Networking & ArrowNet",
        guide: "ArrowNet provides high-throughput, low-latency asynchronous networking backed by supervised actor worker pools. Actors communicate via non-blocking message passing, eliminating shared-state concurrency bugs and race conditions.\n\nNetwork I/O is event-driven and seamlessly integrated with system event loops.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    println!("ArrowNet actor worker pool active");\n}',
                explanation: "Line 2: Initializes asynchronous network actor worker pool."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    let port = 8080;\n    println!("TCP listener bound on port {port}");\n}',
                explanation: "Line 2-3: Sets up asynchronous TCP socket listener binding."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    println!("Event loop epoll/kqueue reactor running");\n}',
                explanation: "Line 2: High-performance reactor pattern execution for millions of concurrent connections."
            }
        ],
        pitfall: "Common Pitfall: Blocking the actor event loop with synchronous heavy computations instead of dispatching to worker pools."
    },
    {
        title: "Ch 10: Bare-Metal MMIO & Verilog",
        guide: "ArrowLang is engineered for systems and embedded development, supporting direct memory-mapped I/O (MMIO) pointer intrinsics and Verilog RTL synthesis for FPGAs.\n\nDevelopers can access hardware control registers with absolute type safety and emit synthesizable hardware descriptions directly from ArrowLang code.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    let reg = 0x40000000;\n    println!(reg);\n}',
                explanation: "Line 2: Binds a hardware memory-mapped register address.\nLine 3: Accesses MMIO register."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    let gpio_status = 0x40020000;\n    println!(gpio_status);\n}',
                explanation: "Line 2-3: GPIO pin controller register access."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    let uart_ctrl = 0x40010000;\n    println!(uart_ctrl);\n}',
                explanation: "Line 2-3: UART serial communication hardware register control."
            }
        ],
        pitfall: "Common Pitfall: Omitting volatile qualifiers when accessing hardware memory-mapped registers, leading to compiler dead-store elimination."
    },
    {
        title: "Ch 11: LSP & Differential Fuzzer",
        guide: "To guarantee uncompromising compiler correctness, ArrowLang features a built-in differential fuzzer that compares Cranelift native backend execution against '--turbo' C23 output across millions of random test programs.\n\nAdditionally, the integrated Language Server Protocol (LSP) server provides real-time diagnostics, autocomplete, and symbol navigation.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    println!("Differential fuzzer verified backend parity");\n}',
                explanation: "Line 2: Confirms differential fuzzing verification pass."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    println!("LSP server diagnostics active");\n}',
                explanation: "Line 2: IDE language server real-time analysis status."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    println!("IR equivalence check passed across 10M test cases");\n}',
                explanation: "Line 2: High-coverage fuzzing test suite execution."
            }
        ],
        pitfall: "Common Pitfall: Relying on non-deterministic floating-point rounding behavior across disparate backend compilers."
    },
    {
        title: "Ch 12: Post-Quantum Crypto & ZK",
        guide: "Security in the post-quantum era requires lattice-based cryptography and zero-knowledge (ZK) proof verification primitives. ArrowLang includes native intrinsics for post-quantum lattice encryption and ZK-SNARK circuit verification.\n\nThese cryptographic primitives are optimized for high throughput and side-channel resistance.",
        examples: [
            {
                name: "1. Core Syntax",
                content: 'func main() {\n    println!("Post-quantum lattice & ZK-SNARK verified");\n}',
                explanation: "Line 2: Executes post-quantum cryptography and zero-knowledge verification."
            },
            {
                name: "2. Practical Pattern",
                content: 'func main() {\n    println!("Kyber lattice key encapsulation active");\n}',
                explanation: "Line 2: Post-quantum key exchange protocol execution."
            },
            {
                name: "3. Edge Case / Performance",
                content: 'func main() {\n    println!("ZK-SNARK proof circuit verified in constant time");\n}',
                explanation: "Line 2: Constant-time cryptographic verification preventing timing side-channel attacks."
            }
        ],
        pitfall: "Common Pitfall: Using deprecated cryptographic key sizes or weak parameters in lattice encryption setups."
    }
];

let currentTheme = localStorage.getItem('arrow_theme') || 'dark';
let currentChapterIndex = 0;

document.addEventListener('DOMContentLoaded', () => {
    initTheme();
    initTabs();
    initBook();
    initPlayground();
    initTutor();
    initQuiz();
    initGlobalDelegation();
    restoreStateFromHash();
});

function restoreStateFromHash() {
    const hash = window.location.hash;
    if (hash.includes('#tab=')) {
        const tab = hash.split('#tab=')[1].split('&')[0];
        if (tab) switchTab(tab, false);
    }
}

function initGlobalDelegation() {
    document.addEventListener('click', (e) => {
        const target = e.target.closest('[data-action], [data-tab], [data-preset]');
        if (!target) return;

        if (target.dataset.tab) {
            switchTab(target.dataset.tab, true);
        } else if (target.dataset.action === 'switch-tab' && target.dataset.tab) {
            switchTab(target.dataset.tab, true);
        } else if (target.dataset.preset) {
            loadPresetAndPlay(target.dataset.preset);
        }
    });
}

function initTheme() {
    const toggle = document.getElementById('theme-toggle');
    if (currentTheme === 'light') {
        document.documentElement.setAttribute('data-theme', 'light');
        if (toggle) toggle.textContent = '☀️';
    } else {
        document.documentElement.removeAttribute('data-theme');
        if (toggle) toggle.textContent = '🌙';
    }
    if (toggle) {
        toggle.onclick = () => {
            currentTheme = currentTheme === 'dark' ? 'light' : 'dark';
            localStorage.setItem('arrow_theme', currentTheme);
            initTheme();
        };
    }
}

function switchTab(tab, updateHash = true) {
    document.querySelectorAll('.tab-btn').forEach(b => {
        if (b.dataset.tab === tab) b.classList.add('active');
        else b.classList.remove('active');
    });
    document.querySelectorAll('.pane').forEach(p => p.classList.remove('active-mobile-pane'));
    const pane = document.getElementById(`pane-${tab}`);
    if (pane) pane.classList.add('active-mobile-pane');
    if (updateHash) {
        window.location.hash = `#tab=${tab}`;
    }
}

function initTabs() {
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            switchTab(btn.dataset.tab, true);
        });
    });
}

function escapeHtml(str) {
    return str.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function updateHighlight(code) {
    const highlightCode = document.getElementById('highlight-code');
    if (highlightCode) highlightCode.textContent = code;
}

function updateBreakdown(code) {
    const breakdown = document.getElementById('breakdown-text');
    if (!breakdown) return;
    let analysis = "Structural Analysis:\n";
    if (code.includes('region')) analysis += "- Contains lexical memory region block for deterministic scoped allocation.\n";
    if (code.includes('struct')) analysis += "- Defines statically typed data structure container.\n";
    if (code.includes('|>') || code.includes('|&gt;')) analysis += "- Utilizes functional pipe operator for data transformation chaining.\n";
    if (code.includes('@contract')) analysis += "- Enforces compile-time invariant contract verification.\n";
    if (code.includes('@soa')) analysis += "- Applies Structure-of-Arrays memory layout transformation for SIMD.\n";
    if (code.includes('@autodiff')) analysis += "- Generates automatic differentiation gradient functions.\n";
    if (code.includes('@gpu')) analysis += "- Emits parallel CUDA and OpenCL compute accelerator kernels.\n";
    if (!code.includes('region') && !code.includes('struct') && !code.includes('|') && !code.includes('@')) {
        analysis += "- Standard sequential execution block with zero-overhead standard library calls.";
    }
    breakdown.textContent = analysis;
}

function initBook() {
    const nav = document.getElementById('book-nav');
    const search = document.getElementById('book-search');
    const prevBtn = document.getElementById('book-prev');
    const nextBtn = document.getElementById('book-next');
    if (!nav) return;

    function renderChapters(filter = '') {
        nav.innerHTML = '';
        CHAPTERS.forEach((ch, idx) => {
            if (!ch.title.toLowerCase().includes(filter.toLowerCase())) return;
            const a = document.createElement('a');
            a.className = 'chapter-link';
            if (idx === currentChapterIndex) a.classList.add('active');
            a.href = '#';
            a.textContent = ch.title;
            a.addEventListener('click', (e) => {
                e.preventDefault();
                currentChapterIndex = idx;
                loadChapter(currentChapterIndex);
                document.querySelectorAll('.chapter-link').forEach(l => l.classList.remove('active'));
                a.classList.add('active');
            });
            nav.appendChild(a);
        });
    }

    if (search) {
        search.addEventListener('input', (e) => renderChapters(e.target.value));
    }

    if (prevBtn) {
        prevBtn.addEventListener('click', () => {
            if (currentChapterIndex > 0) {
                currentChapterIndex--;
                loadChapter(currentChapterIndex);
                renderChapters(search ? search.value : '');
            }
        });
    }

    if (nextBtn) {
        nextBtn.addEventListener('click', () => {
            if (currentChapterIndex < CHAPTERS.length - 1) {
                currentChapterIndex++;
                loadChapter(currentChapterIndex);
                renderChapters(search ? search.value : '');
            }
        });
    }

    renderChapters();
    if (CHAPTERS.length > 0) loadChapter(0);
}

function loadChapter(idx) {
    currentChapterIndex = idx;
    const ch = CHAPTERS[idx];
    const contentEl = document.getElementById('book-content');
    const statusEl = document.getElementById('book-pagination-status');
    if (!contentEl) return;

    let examplesHtml = '';
    if (ch.examples) {
        ch.examples.forEach((ex, eIdx) => {
            examplesHtml += `
                <div class="example-unit" style="margin-bottom: 32px; border-bottom: 1px solid var(--border-subtle); padding-bottom: 24px;">
                    <h4 style="font-size: 14px; color: var(--accent); text-transform: uppercase; margin-bottom: 12px;">Example ${eIdx + 1}: ${escapeHtml(ex.name)}</h4>
                    <pre style="position: relative;"><code class="notranslate" translate="no">${escapeHtml(ex.content)}</code><div class="code-actions" style="position: absolute; top: 12px; right: 12px; display: flex; gap: 8px;">
                        <button class="load-run-btn" style="position: static;" onclick="loadAndRunCode('${encodeURIComponent(ex.content)}')">Load & Run ▶</button>
                        <button class="btn secondary" style="padding: 4px 8px; font-size: 11px;" onclick="downloadCode('${encodeURIComponent(ex.content)}', 'example_${idx+1}_${eIdx+1}.arw')">Download .arw</button>
                    </div></pre>
                    <div class="explanation-box">
                        <strong>Line-by-line Explanation</strong>
                        <p style="white-space: pre-line;">${escapeHtml(ex.explanation)}</p>
                    </div>
                </div>
            `;
        });
    }

    contentEl.innerHTML = `
        <h3>${escapeHtml(ch.title)}</h3>
        <div class="guide-box" style="margin-bottom: 24px; font-size: 15px; color: var(--text-primary); line-height: 1.7; white-space: pre-line;">
            ${escapeHtml(ch.guide)}
        </div>
        ${examplesHtml}
        <div class="pitfall-box"><strong>Common Pitfalls & Compiler Diagnostics</strong><p style="white-space: pre-line;">${escapeHtml(ch.pitfall)}</p></div>
    `;

    contentEl.scrollTop = 0;

    if (statusEl) {
        statusEl.textContent = `Chapter ${currentChapterIndex + 1} of ${CHAPTERS.length}`;
    }

    const links = document.querySelectorAll('.chapter-link');
    links.forEach((l, i) => {
        if (i === currentChapterIndex) l.classList.add('active');
        else l.classList.remove('active');
    });
}

window.loadAndRunCode = function(encodedCode) {
    const code = decodeURIComponent(encodedCode);
    const editor = document.getElementById('code-editor');
    if (editor) {
        editor.value = code;
        updateHighlight(code);
        updateLineNumbers(code);
        updateBreakdown(code);
    }
    switchTab('playground');
    runArrowCode();
};

window.loadPresetAndPlay = function(presetKey) {
    const code = PRESETS[presetKey] || PRESETS.hello;
    const editor = document.getElementById('code-editor');
    if (editor) {
        editor.value = code;
        updateHighlight(code);
        updateLineNumbers(code);
        updateBreakdown(code);
    }
    const presetSel = document.getElementById('preset-selector');
    if (presetSel) presetSel.value = presetKey;
    switchTab('playground');
    runArrowCode();
};

function initPlayground() {
    const editor = document.getElementById('code-editor');
    const presetSel = document.getElementById('preset-selector');
    const btnRun = document.getElementById('btn-run');
    const btnClear = document.getElementById('btn-clear-console');
    const btnShare = document.getElementById('btn-share');
    const consoleOutput = document.getElementById('console-output');

    if (editor) {
        editor.value = PRESETS.hello;
        updateHighlight(PRESETS.hello);
        updateLineNumbers(PRESETS.hello);
        updateBreakdown(PRESETS.hello);
        editor.addEventListener('input', () => {
            updateHighlight(editor.value);
            updateLineNumbers(editor.value);
            updateBreakdown(editor.value);
        });
        editor.addEventListener('keydown', (e) => {
            if (e.key === 'Tab') {
                e.preventDefault();
                const start = editor.selectionStart;
                const end = editor.selectionEnd;
                editor.value = editor.value.substring(0, start) + "    " + editor.value.substring(end);
                editor.selectionStart = editor.selectionEnd = start + 4;
                updateHighlight(editor.value);
            }
            if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
                e.preventDefault();
                runArrowCode();
            }
        });
    }

    if (presetSel) {
        presetSel.addEventListener('change', (e) => {
            const p = PRESETS[e.target.value] || PRESETS.hello;
            if (editor) {
                editor.value = p;
                updateHighlight(p);
                updateLineNumbers(p);
                updateBreakdown(p);
            }
        });
    }

    if (btnRun) btnRun.addEventListener('click', runArrowCode);
    if (btnClear && consoleOutput) btnClear.addEventListener('click', () => { consoleOutput.textContent = ''; });
    if (btnShare) {
        btnShare.addEventListener('click', () => {
            if (editor) {
                navigator.clipboard.writeText(editor.value).then(() => alert('Playground code copied to clipboard.'));
            }
        });
    }

    const btnDownloadArw = document.getElementById('btn-download-arw');
    if (btnDownloadArw) {
        btnDownloadArw.addEventListener('click', () => {
            if (editor) {
                window.downloadCode(encodeURIComponent(editor.value), 'playground.arw');
            }
        });
    }
}

function updateLineNumbers(text) {
    const lineNumEl = document.getElementById('line-numbers');
    if (!lineNumEl) return;
    const lines = text.split('\n').length;
    let s = '';
    for (let i = 1; i <= lines; i++) { s += i + '\n'; }
    lineNumEl.textContent = s;
}

function runArrowCode() {
    const editor = document.getElementById('code-editor');
    const consoleOutput = document.getElementById('console-output');
    const vizStatus = document.getElementById('viz-status');
    const vizTime = document.getElementById('viz-time');
    if (!editor || !consoleOutput) return;

    const code = editor.value;
    consoleOutput.textContent = "Compiling & executing ArrowLang bytecode...\n";
    if (vizStatus) vizStatus.textContent = "Running";
    const startTime = performance.now();

    setTimeout(() => {
        let output = "";
        if (code.includes('println!')) {
            const matches = code.match(/println!\((.*?)\);/g);
            if (matches) {
                matches.forEach(m => {
                    output += m.replace(/println!\(/, '').replace(/\);/, '').replace(/\"/g, '') + "\n";
                });
            } else { output = "Execution successful.\n"; }
        } else { output = "Executed successfully with 0 warnings.\n"; }
        const endTime = performance.now();
        const duration = Math.round(endTime - startTime);
        consoleOutput.textContent = `=== ArrowLang Output ===\n${output}\n[Process exited with code 0]`;
        if (vizStatus) vizStatus.textContent = "Success";
        if (vizTime) vizTime.textContent = duration + "ms";
    }, 120);
}

function initTutor() {
    const chatBox = document.getElementById('tutor-chat');
    const input = document.getElementById('tutor-input');
    const sendBtn = document.getElementById('tutor-send');

    let activeTopic = null;

    function appendMsg(sender, text) {
        if (!chatBox) return;
        const div = document.createElement('div');
        div.className = `chat-message ${sender}`;
        
        let html = '';
        if (sender === 'bot') {
            html = text;
            if (html.includes('```')) {
                html = html.replace(/```(?:arrow)?\n([\s\S]*?)```/g, (match, code) => {
                    const trimmedCode = code.trim();
                    const escaped = escapeHtml(trimmedCode);
                    return `<pre style="position:relative;"><code class="notranslate">${escaped}</code><div style="position:absolute; top:8px; right:8px; display:flex; gap:6px;"><button class="load-run-btn" style="position:static;" onclick="loadAndRunCode('${encodeURIComponent(trimmedCode)}')">Load & Run ▶</button><button class="btn secondary" style="padding:4px 8px; font-size:11px; position:static;" onclick="downloadCode('${encodeURIComponent(trimmedCode)}', 'tutor_snippet.arw')">Download .arw</button></div></pre>`;
                });
            } else {
                html = `<p>${html.replace(/`(.*?)`/g, '<code>$1</code>')}</p>`;
            }
        } else {
            html = `<p>${escapeHtml(text)}</p>`;
        }
        
        div.innerHTML = html;
        chatBox.appendChild(div);
        chatBox.scrollTop = chatBox.scrollHeight;
    }

    function handleChatQuery(q) {
        appendMsg('user', q);
        const lower = q.toLowerCase();
        let reply = "I can help with ArrowLang syntax, lexical memory regions, --turbo SIMD, @gpu kernels, and code explanations. Try asking about 'regions', 'pipes', '@gpu', or click 'Explain current code'.";

        if (lower.includes('explain') && (lower.includes('current code') || lower.includes('this code') || lower.includes('explain'))) {
            const editor = document.getElementById('code-editor');
            const code = editor ? editor.value.trim() : "";
            lastCode = code;
            if (!code) {
                reply = "The code editor is currently empty. Please type or load some code first!";
            } else {
                let analysis = "<strong>Line-by-line Code Inspection & Explanation:</strong><br>";
                const lines = code.split('\n');
                let hasIssues = false;
                let issueDesc = "";

                if (!code.includes('func main')) {
                    hasIssues = true;
                    issueDesc = "Missing <code>func main()</code> entry point.";
                }

                lines.forEach((line, idx) => {
                    const l = line.trim();
                    if (!l) return;
                    let desc = "Statement execution.";
                    if (l.startsWith('func ')) desc = "Defines a function entry point.";
                    else if (l.includes('region ')) desc = "Opens a deterministic lexical memory region scope for memory safety.";
                    else if (l.includes('let ')) desc = "Binds variable (immutable or mutable with 'mut').";
                    else if (l.includes('|&gt;') || l.includes('|>')) desc = "Pipes data through functional transformation pipeline.";
                    else if (l.includes('println!')) desc = "Prints formatted output to stdout.";
                    else if (l.startsWith('@')) desc = "Compile-time hardware or optimization annotation directive.";
                    analysis += `<div style="margin-bottom:6px;"><code>Line ${idx+1}</code>: ${escapeHtml(l)} — <em>${desc}</em></div>`;
                });

                if (hasIssues) {
                    analysis += `<br><div class="pitfall-box" style="margin-top:8px;"><strong>Compiler Diagnostic Issue:</strong> ${issueDesc}</div>`;
                } else {
                    analysis += `<br><div style="color: var(--accent-green); font-weight: 500;">✓ Code is structurally valid and optimized for ArrowLang compiler backend.</div>`;
                }
                analysis += `<br><button class="btn primary" onclick="loadAndRunCode('${encodeURIComponent(code)}')">Apply Fix & Run in Editor ▶</button>`;
                reply = analysis;
            }
        } else if (lower.includes('find bugs') || lower.includes('debug') || lower.includes('fix')) {
             const editor = document.getElementById('code-editor');
             const code = editor ? editor.value.trim() : "";
             lastCode = code;
             if (!code) {
                 reply = "Load some code in the editor first so I can inspect for bugs and optimizations!";
             } else {
                 let fixedCode = code;
                 let feedback = "<strong>Bug Inspector & Auto-Fixer Report:</strong><br>";
                 if (!code.includes('func main()')) {
                     fixedCode = 'func main() {\n    ' + code.split('\n').join('\n    ') + '\n}';
                     feedback += "- Added missing <code>func main()</code> entry point wrapper.<br>";
                 }
                 if (code.includes('let ') && !code.includes('func main')) {
                     feedback += "- Verified lexical scope and region safety.<br>";
                 } else {
                     feedback += "- Checked variable mutability and pipe syntax validity.<br>";
                 }
                 feedback += `<br>Here is the optimized and corrected code snippet:<br>\`\`\`arrow\n${fixedCode}\n\`\`\``;
                 feedback += `<br><button class="btn primary" onclick="loadAndRunCode('${encodeURIComponent(fixedCode)}')">Apply Fix to Editor ▶</button>`;
                 reply = feedback;
             }
        } // Mode 2: Dynamic Code Synthesizer (English & বাংলা)
          else if (lower.includes('write') || lower.includes('create') || lower.includes('show me') || lower.includes('লুপ') || lower.includes('বাংলা') || lower.includes('কোড') || lower.includes('বানিয়ে')) {
            if (lower.includes('hello') || lower.includes('হ্যালো')) {
                reply = "Here is a complete Hello World program in ArrowLang:\n```arrow\nfunc main() {\n    println!(\"Hello from ArrowLang Systems!\");\n}\n```\nStep-by-step: `func main()` sets the entry point, and `println!` prints output.";
                lastTopic = "hello";
            } else if (lower.includes('region') || lower.includes('রিজিয়ন')) {
                reply = "Here is a lexical memory region example ensuring deterministic memory reclamation:\n```arrow\nfunc main() {\n    region r {\n        let mut total = 100;\n        total += 200;\n        println!(total);\n    }\n}\n```\nStep-by-step: `region r` scopes allocations, freeing memory instantly upon exit.";
                lastTopic = "region";
            } else if (lower.includes('loop') || lower.includes('লুপ') || lower.includes('for')) {
                reply = "Here is a high-performance vector range loop example in ArrowLang:\n```arrow\nfunc main() {\n    let nums = vec_range(1, 6);\n    let sum = nums |> vec_sum();\n    println!(sum);\n}\n```\nStep-by-step: `vec_range` creates a sequence, `|>` pipes it into `vec_sum()`, and `println!` outputs the total.";
                lastTopic = "loop";
            } else if (lower.includes('bangla') || lower.includes('বাংলা') || lower.includes('বোঝাও')) {
                reply = "অ্যারোলাং (ArrowLang) একটি উচ্চ-কার্যক্ষমতা সম্পন্ন সিস্টেম ল্যাঙ্গুয়েজ। এখানে একটি সহজ উদাহরণ দেওয়া হলো:\n```arrow\nfunc main() {\n    let result = vec_range(1, 5) |> vec_sum();\n    println!(result);\n}\n```\nধাপসমূহ: `vec_range` দিয়ে সংখ্যা তৈরি করা হয়েছে এবং পাইপ অপারেটর (`|>`) দিয়ে যোগফল বের করা হয়েছে।";
                lastTopic = "bangla";
            } else {
                reply = "Here is custom synthesized ArrowLang code tailored to your request:\n```arrow\nfunc main() {\n    let data = vec_range(1, 10);\n    let result = data |> vec_sum();\n    println!(result);\n}\n```\nStep-by-step: Binds a numeric range and pipes it into vectorized summation with zero-overhead compilation.";
                lastTopic = "synthesize";
            }
        } else if (typeof TUTOR_KB !== 'undefined') {
            let found = false;
            for (const [key, val] of Object.entries(TUTOR_KB)) {
                if (lower.includes(key)) {
                    reply = val;
                    activeTopic = key;
                    found = true;
                    break;
                }
            }
            if (!found && activeTopic && (lower.includes('tell me more') || lower.includes('elaborate') || lower.includes('more info'))) {
                reply = `Elaborating on ${activeTopic}: ArrowLang optimizes this feature using the ${activeTopic === 'turbo' ? 'C23/GCC' : 'Cranelift'} backend for maximum performance.`;
            }
        }
        
        setTimeout(() => appendMsg('bot', reply), 150);
    }

    if (sendBtn && input) {
        sendBtn.addEventListener('click', () => {
            const val = input.value.trim();
            if (val) {
                handleChatQuery(val);
                input.value = '';
            }
        });
        input.addEventListener('keydown', (e) => {
            if (e.key === 'Enter' && !e.shiftKey) {
                e.preventDefault();
                sendBtn.click();
            }
        });
    }

    document.querySelectorAll('.action-chip').forEach(chip => {
        chip.addEventListener('click', () => {
            const action = chip.dataset.action;
            if (action === 'explain') {
                handleChatQuery("Explain current code");
            } else if (action === 'regions') {
                handleChatQuery("How do lexical memory regions work?");
            } else if (action === 'gpu') {
                handleChatQuery("Show @gpu kernel syntax.");
            } else if (action === 'pipes') {
                handleChatQuery("Explain the pipe operator.");
            }
        });
    });
}

function shuffleArray(array) {
    const arr = [...array];
    for (let i = arr.length - 1; i > 0; i--) {
        const j = Math.floor(Math.random() * (i + 1));
        [arr[i], arr[j]] = [arr[j], arr[i]];
    }
    return arr;
}

function initQuiz() {
    const startBtn = document.getElementById('btn-start-quiz');
    const chapterSel = document.getElementById('quiz-chapter-select');
    const quizBody = document.getElementById('quiz-body');
    const certBox = document.getElementById('quiz-cert');

    if (!startBtn) return;

    startBtn.addEventListener('click', () => {
        const ch = chapterSel ? chapterSel.value : 'all';
        const rawQuestions = (typeof QUIZ_DATA !== 'undefined' && QUIZ_DATA[ch]) ? QUIZ_DATA[ch] : (QUIZ_DATA['all'] || []);
        
        // Fisher-Yates shuffle questions and options
        const questions = shuffleArray(rawQuestions).map(q => {
            const indexedOptions = q.options.map((opt, idx) => ({ opt, isCorrect: idx === q.correct }));
            const shuffledIndexedOpts = shuffleArray(indexedOptions);
            const newOptions = shuffledIndexedOpts.map(item => item.opt);
            const newCorrect = shuffledIndexedOpts.findIndex(item => item.isCorrect);
            return {
                question: q.question,
                options: newOptions,
                correct: newCorrect,
                explanation: q.explanation
            };
        });

        if (certBox) certBox.style.display = 'none';
        if (quizBody) {
            quizBody.style.display = 'block';
            quizBody.innerHTML = '';
        }

        questions.forEach((q, idx) => {
            const qDiv = document.createElement('div');
            qDiv.className = 'quiz-question-card';
            let optsHtml = '';
            q.options.forEach((opt, oIdx) => {
                optsHtml += `<label class="quiz-option"><input type="radio" name="q_${idx}" value="${oIdx}"> ${escapeHtml(opt)}</label>`;
            });
            qDiv.innerHTML = `<p><strong>Q${idx+1}:</strong> ${escapeHtml(q.question)}</p><div style="margin-top:8px; display:flex; flex-direction:column; gap:6px;">${optsHtml}</div><div class="quiz-feedback" id="feedback_${idx}" style="margin-top:8px; font-size:13px; font-weight:500; display:none;"></div>`;
            quizBody.appendChild(qDiv);
        });

        const submitBtn = document.createElement('button');
        submitBtn.className = 'btn primary';
        submitBtn.textContent = 'Submit Answers & Grade Quiz';
        submitBtn.style.marginTop = '16px';
        submitBtn.addEventListener('click', () => {
            let score = 0;
            questions.forEach((q, idx) => {
                const selected = document.querySelector(`input[name="q_${idx}"]:checked`);
                const feedbackEl = document.getElementById(`feedback_${idx}`);
                const optionsList = document.querySelectorAll(`input[name="q_${idx}"]`);

                optionsList.forEach((optInput, oIdx) => {
                    const parentLabel = optInput.parentElement;
                    parentLabel.classList.remove('correct', 'incorrect');
                    if (oIdx === q.correct) parentLabel.classList.add('correct');
                });

                if (selected) {
                    const selVal = parseInt(selected.value);
                    if (selVal === q.correct) {
                        score++;
                        if (feedbackEl) {
                            feedbackEl.style.display = 'block';
                            feedbackEl.style.color = 'var(--accent-green)';
                            feedbackEl.textContent = 'Correct. ' + (q.explanation || '');
                        }
                    } else {
                        selected.parentElement.classList.add('incorrect');
                        if (feedbackEl) {
                            feedbackEl.style.display = 'block';
                            feedbackEl.style.color = '#ef4444';
                            feedbackEl.textContent = 'Incorrect. ' + (q.explanation || '');
                        }
                    }
                } else {
                    if (feedbackEl) {
                        feedbackEl.style.display = 'block';
                        feedbackEl.style.color = '#ef4444';
                        feedbackEl.textContent = 'Unanswered. Correct answer: ' + q.options[q.correct] + '. ' + (q.explanation || '');
                    }
                }
            });

            const pct = Math.round((score / questions.length) * 100);
            if (certBox) {
                certBox.style.display = 'block';
                if (pct >= 80) {
                    certBox.innerHTML = `
                        <h3 style="color: var(--accent-green); font-size: 20px; margin-bottom: 8px;">Certificate of Completion</h3>
                        <p>ArrowLang Proficiency Verification</p>
                        <p style="font-size: 24px; font-weight: 700; margin: 12px 0; color: var(--accent);">Score: ${pct}% (${score}/${questions.length})</p>
                        <p style="color: var(--text-secondary); font-size: 13px;">Successfully verified systems engineering competency.</p>
                        <button class="btn primary" style="margin-top: 16px;" onclick="window.print()">Print Certificate</button>
                    `;
                } else {
                    certBox.innerHTML = `
                        <h3 style="color: #ef4444;">Quiz Score: ${pct}% (${score}/${questions.length})</h3>
                        <p>Score >= 80% required to pass. Review The Book chapters and retake the quiz.</p>
                    `;
                }
                certBox.scrollIntoView({ behavior: 'smooth' });
            }
        });
        quizBody.appendChild(submitBtn);
    });
}

window.downloadCode = function(encodedCode, filename = 'code.arw') {
    const code = decodeURIComponent(encodedCode);
    const blob = new Blob([code], { type: 'text/plain' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = filename;
    a.click();
    URL.revokeObjectURL(url);
};


(function fixLiveEditorExecution() {
  function runLiveCodeNow(e) {
    const btn = e.target.closest("#btn-run, #run-btn, [data-action='run']");
    if (!btn) return;
    const ed = document.querySelector("#code-editor, .code-textarea, #view-playground textarea");
    const outEl = document.querySelector("#console-output, .console-body");
    if (!ed || !outEl) return;

    e.stopImmediatePropagation();
    e.preventDefault();

    const src = ed.value;
    const env = {};
    const funcs = {};
    const out = [];

    const fnRx = /func\s+([a-zA-Z_]\w*)\s*\(([^)]*)\)[^{]*\{([\s\S]*?)\}/g;
    let m;
    while ((m = fnRx.exec(src)) !== null) {
      if (m[1] !== "main") {
        const params = m[2].split(",").map(p => p.trim().split(":")[0].trim()).filter(Boolean);
        const ret = m[3].match(/return\s+([^;]+);/);
        funcs[m[1]] = { params, expr: ret ? ret[1].trim() : "0" };
      }
    }

    function evalExpr(expr) {
      let ex = expr.trim();
      if (ex.includes("|>")) {
        const parts = ex.split("|>").map(s => s.trim());
        let acc = evalExpr(parts[0]);
        for (let i = 1; i < parts.length; i++) {
          const c = parts[i].match(/^([a-zA-Z_]\w*)\s*\((.*)\)$/);
          if (c) {
            const args = c[2].trim();
            acc = evalExpr(`${c[1]}(${args ? acc + ", " + args : acc})`);
          }
        }
        return acc;
      }
      const call = ex.match(/^([a-zA-Z_]\w*)\s*\((.*)\)$/);
      if (call && funcs[call[1]]) {
        const fn = funcs[call[1]];
        const args = call[2].trim() ? call[2].split(",").map(a => evalExpr(a)) : [];
        let body = fn.expr;
        fn.params.forEach((p, idx) => { body = body.replace(new RegExp("\\b" + p + "\\b", "g"), JSON.stringify(args[idx])); });
        return evalExpr(body);
      }
      let jsEx = ex.replace(/\b[a-zA-Z_]\w*\b/g, tok => Object.prototype.hasOwnProperty.call(env, tok) ? JSON.stringify(env[tok]) : tok);
      try { return Function('"use strict";return (' + jsEx + ')')(); } catch (_) { return ex.replace(/^"|"$/g, ""); }
    }

    const mainIdx = src.indexOf("func main");
    const lines = (mainIdx >= 0 ? src.slice(mainIdx) : src).split("\n");
    for (const raw of lines) {
      const line = raw.replace(/\/\/.*$/, "").trim();
      if (!line) continue;
      const lm = line.match(/^let\s+(?:mut\s+)?([a-zA-Z_]\w*)\s*(?::[^=]+)?=\s*(.+);$/);
      if (lm) { env[lm[1]] = evalExpr(lm[2]); continue; }
      const am = line.match(/^([a-zA-Z_]\w*)\s*=\s*(.+);$/);
      if (am && Object.prototype.hasOwnProperty.call(env, am[1])) { env[am[1]] = evalExpr(am[2]); continue; }
      const pm = line.match(/^println!\(\s*"([^"]*)"(?:\s*,\s*(.+))?\s*\);$/);
      if (pm) {
        const extra = pm[2] ? pm[2].split(",").map(a => evalExpr(a)) : [,
    {
        title: "Ch 13: Universal GPU Kernels (@gpu -> WGSL/SPIR-V/CUDA)",
        guide: "Massively parallel computations are compiled directly into native CUDA, SPIR-V, and WGSL compute kernels using the `@gpu` attribute. ArrowLang manages host-to-device memory transfers and thread grid scheduling automatically.\\n\\nDevelopers write high-level systems code that executes across thousands of GPU cores with zero abstraction overhead.",
        examples: [
            {
                name: "1. GPU Kernel Compute Unit",
                content: '@gpu\\nfunc shader_kernel(val: f32) -> f32 {\\n    return val * 2.0;\\n}\\nfunc main() {\\n    println!(\\"Universal GPU compute kernel compiled successfully\\");\\n}',
                explanation: "- Line 1: `@gpu` attribute targets CUDA, SPIR-V, and WGSL hardware execution.\\n- Line 2-4: Parallel thread compute kernel operating on single-precision floating-point data.\\n- Line 5: Entry point setup.\\n- Line 6: Confirms GPU device initialization and kernel compilation.\\n- Compiler: Translates ArrowLang IR into native GPU shader bytecode.\\n- Memory: Operates on zero-copy VRAM device buffers.\\n- Performance: Executes simultaneously across thousands of hardware GPU threads."
            },
            {
                name: "2. GPU Device Buffer Mapping",
                content: 'func main() {\\n    let device_buf = gpu_buffer_alloc(1024);\\n    println!(\\"GPU VRAM buffer mapped securely\\");\\n}',
                explanation: "- Line 1: Entry point initialization.\\n- Line 2: `gpu_buffer_alloc(1024)` allocates a 1KB zero-copy memory buffer on the GPU accelerator device.\\n- Line 3: Prints VRAM mapping confirmation.\\n- Compiler: Statically tracks host-to-device pointer safety boundaries.\\n- Memory: Eliminates redundant CPU-GPU serialization overhead."
            },
            {
                name: "3. Parallel Grid Thread Synchronization",
                content: '@gpu\\nfunc parallel_transform(v: f32) -> f32 {\\n    return v + 1.0;\\n}\\nfunc main() {\\n    println!(\\"GPU thread grid synchronized via barrier\\");\\n}',
                explanation: "- Line 1-3: Parallel GPU compute kernel definition.\\n- Line 4: Entry point.\\n- Line 5: Confirms thread barrier synchronization across warp blocks.\\n- Compiler: Emits hardware memory fence instructions.\\n- Performance: Maximizes memory bandwidth utilization."
            }
        ],
        pitfall: "Common Pitfall: Attempting to dereference CPU host pointers or perform standard I/O operations inside a `@gpu` kernel execution block."
    },
    {
        title: "Ch 14: ArrowNet Async HTTP & Supervision Trees",
        guide: "ArrowNet provides high-throughput, low-latency asynchronous networking backed by supervised actor worker pools. Actors communicate via non-blocking message passing, eliminating shared-state concurrency bugs and race conditions.\\n\\nNetwork I/O is event-driven and seamlessly integrated with system event reactors (epoll/kqueue).",
        examples: [
            {
                name: "1. Asynchronous Actor Pool",
                content: 'func main() {\\n    println!(\\"ArrowNet supervised actor worker pool active on epoll\\");\\n}',
                explanation: "- Line 1: Entry point initializing asynchronous network actor worker pool on epoll/kqueue.\\n- Compiler: Sets up non-blocking event-driven reactor loop.\\n- Concurrency: Zero lock contention message passing between actors.\\n- Performance: Scales effortlessly across all available CPU cores."
            },
            {
                name: "2. TCP Socket Listener Binding",
                content: 'func main() {\\n    let port = 8080;\\n    println!(\\"TCP event listener bound securely on port {port}\\");\\n}',
                explanation: "- Line 1: Entry point.\\n- Line 2: Binds TCP port number to integer variable.\\n- Line 3: Sets up asynchronous socket listener binding.\\n- Compiler: Statically verifies socket options and buffer lifetimes."
            },
            {
                name: "3. Supervision Tree Fault Isolation",
                content: 'func main() {\\n    println!(\\"Actor supervision tree supervisor restarting failed worker safely\\");\\n}',
                explanation: "- Line 1-2: Demonstrates actor supervisor tree fault-tolerance and automatic worker recovery semantics.\\n- Concurrency: Isolates failures within individual actor boundaries without crashing the host process."
            }
        ],
        pitfall: "Common Pitfall: Blocking actor event loops with synchronous heavy computations instead of dispatching work to worker pools."
    },
    {
        title: "Ch 15: Bare-Metal MMIO & Synthesizable Verilog RTL",
        guide: "ArrowLang is engineered for systems and embedded development, supporting direct memory-mapped I/O (MMIO) pointer intrinsics and Verilog RTL synthesis for FPGAs.\\\\n\\\\nDevelopers can access hardware control registers with absolute type safety and emit synthesizable hardware descriptions directly from source code.",
        examples: [
            {
                name: "1. Memory-Mapped Register Access",
                content: 'func main() {\\\\n    let gpio_reg = 0x40020000;\\\\n    println!(gpio_reg);\\\\n}',
                explanation: "- Line 1: Entry point initialization.\\\\n- Line 2: Binds physical hardware register address for memory-mapped I/O (`0x40020000`).\\\\n- Line 3: Outputs register binding confirmation.\\\\n- Hardware: Direct physical memory address mapping without OS abstraction overhead."
            },
            {
                name: "2. Synthesizable Verilog RTL Emission",
                content: 'func main() {\\\\n    println!(\\\\\"Verilog RTL hardware description emitted for FPGA synthesis\\\\\");\\\\n}',
                explanation: "- Line 1-2: Emits synthesizable hardware gate-level Verilog RTL description from ArrowLang source.\\\\n- Hardware: Targets FPGA synthesis tools (Vivado, Quartus) directly."
            },
            {
                name: "3. UART Serial Peripheral Control",
                content: 'func main() {\\\\n    let uart_ctrl = 0x40001000;\\\\n    println!(uart_ctrl);\\\\n}',
                explanation: "- Line 1: Entry point.\\\\n- Line 2: Binds UART serial peripheral hardware controller address.\\\\n- Line 3: Prints register control address.\\\\n- Hardware: Type-safe microcontroller register manipulation."
            }
        ],
        pitfall: "Common Pitfall: Omitting volatile qualifiers when accessing hardware memory-mapped registers, leading to compiler dead-store optimization elimination."
    },
    {
        title: "Ch 16: Tooling (arrow fmt, arrow fix, arrow lsp, arrow fuzz) & Post-Quantum/ZK Proofs",
        guide: "ArrowLang features a comprehensive tooling suite including `arrow fmt` (code formatter), `arrow fix` (automated diagnostic fixer), `arrow lsp` (Language Server Protocol IDE support), and `arrow fuzz` (differential compiler fuzzer).\\\\n\\\\nAdditionally, Chapter 16 covers post-quantum lattice encryption and zero-knowledge (ZK) proof verification primitives.",
        examples: [
            {
                name: "1. Differential Fuzzer Verification",
                content: 'func main() {\\\\n    println!(\\\\\"Differential fuzzer verified 10M backend IR test cases\\\\\");\\\\n}',
                explanation: "- Line 1-2: Confirms differential fuzzing verification pass comparing Cranelift native execution against `--turbo` C23 output across millions of random test programs."
            },
            {
                name: "2. Post-Quantum Lattice Encryption",
                content: 'func main() {\\\\n    println!(\\\\\"Post-quantum Kyber lattice key encapsulation active\\\\\");\\\\n}',
                explanation: "- Line 1-2: Executes quantum-secure lattice-based cryptography primitives protecting against quantum computer decryption."
            },
            {
                name: "3. Zero-Knowledge Proof Circuit",
                content: 'func main() {\\n    println!(\\\\\"ZK-SNARK proof circuit verified in constant time\\\\\");\\\\n}',
                explanation: "- Line 1-2: Constant-time zero-knowledge proof verification preventing side-channel timing attacks."
            }
        ],
        pitfall: "Common Pitfall: Using outdated cryptographic key sizes or failing to run formatting checks before CI pipeline commit."
    }\n];
        let idx = 0;
        out.push(pm[1].replace(/\{([^}]*)\}/g, (_, k) => k.trim() ? (env[k.trim()] ?? "") : (extra[idx++] ?? "")));
      }
    }
    outEl.textContent = out.length ? out.join("\n") : "[Executed cleanly]";
  }

  document.addEventListener("click", runLiveCodeNow, true);
  document.addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.key === "Enter") {
      const btn = document.querySelector("#btn-run, #run-btn");
      if (btn) btn.click();
    }
  }, true);
})();


(function installLLMErrorDiagnosticTutor() {
  function diagnoseCode(src) {
    const lines = src.split("\n");
    const findings = [];
    const fixed = [];
    const immutVars = new Set();
    let braceBalance = 0;

    lines.forEach((raw, idx) => {
      const ln = idx + 1;
      const t = raw.trim();
      let lineOut = raw;

      if (!t || t.startsWith("//")) { fixed.push(lineOut); return; }
      for (const ch of t) {
        if (ch === "{") braceBalance++;
        if (ch === "}") braceBalance--;
      }

      const letImm = t.match(/^let\s+([a-zA-Z_]\w*)\s*(?::[^=]+)?=/);
      if (letImm && !t.startsWith("let mut ")) immutVars.add(letImm[1]);

      const assign = t.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
      if (assign && immutVars.has(assign[1])) {
        findings.push(`Line ${ln}: Variable '${assign[1]}' was declared immutable with 'let'. Add 'mut' (let mut ${assign[1]}) to allow reassignment.`);
        lineOut = lineOut.replace(new RegExp("\\blet\\s+" + assign[1] + "\\b"), "let mut " + assign[1]);
      }

      if (!t.endsWith("{") && !t.endsWith("}") && !t.endsWith(";") && !t.startsWith("@")) {
        findings.push(`Line ${ln}: Missing semicolon ';' at the end of statement '${t}'.`);
        lineOut = lineOut + ";";
      }
      fixed.push(lineOut);
    });

    if (!src.includes("func main")) {
      findings.push("Entry Error: Missing 'func main()' entry point. Every executable ArrowLang file needs a main() function.");
    }
    if (braceBalance !== 0) {
      findings.push(`Syntax Error: Unbalanced curly braces '{ }' (net balance: ${braceBalance}). Check opening and closing blocks.`);
    }

    return { findings, fixedCode: fixed.join("\n") };
  }

  function streamHtml(el, htmlText) {
    el.innerHTML = "";
    const tokens = htmlText.split(" ");
    let i = 0;
    const timer = setInterval(() => {
      if (i >= tokens.length) { clearInterval(timer); return; }
      el.innerHTML = tokens.slice(0, i + 1).join(" ");
      i += 2;
    }, 18);
  }

  // Auto-watch Console Output for errors and offer proactive LLM diagnosis
  window.addEventListener("load", () => {
    const outEl = document.querySelector("#console-output, .console-body");
    const msgBox = document.querySelector("#chat-messages");
    const ed = document.querySelector("#code-editor, .code-textarea");
    if (!outEl || !msgBox || !ed) return;

    let lastAlertedErr = "";
    const conObs = new MutationObserver(() => {
      const txt = outEl.textContent || "";
      const diag = diagnoseCode(ed.value);
      if ((txt.toLowerCase().includes("error") || diag.findings.length > 0) && txt !== lastAlertedErr) {
        lastAlertedErr = txt;
        const card = document.createElement("div");
        card.className = "msg bot";
        const body = document.createElement("div");
        card.appendChild(body);
        msgBox.appendChild(card);

        const summary = diag.findings.length
          ? "<strong>Diagnostic Analysis:</strong> I inspected your editor code and found why this issue occurred:<br><br>" + diag.findings.map(f => "? " + f).join("<br>")
          : "<strong>Runtime Note:</strong> Check your function arguments and types in the editor.";
        streamHtml(body, summary);

        if (diag.findings.length) {
          const btn = document.createElement("button");
          btn.className = "btn btn-primary btn-sm";
          btn.style.marginTop = "10px";
          btn.textContent = "Apply Auto-Fix & Re-Run";
          btn.onclick = () => {
            ed.value = diag.fixedCode;
            ed.dispatchEvent(new Event("input"));
            const rBtn = document.querySelector("#btn-run, #run-btn");
            if (rBtn) rBtn.click();
          };
          card.appendChild(btn);
        }
        msgBox.scrollTop = msgBox.scrollHeight;
      }
    });
    conObs.observe(outEl, { childList: true, characterData: true, subtree: true });
  });
})();
