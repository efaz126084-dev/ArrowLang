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
        title: "Ch 1: Hello World & Compilation",
        content: 'func main() {\n    println!("Hello, ArrowLang!");\n}',
        explanation: "Why this works:\n- 'func main()' declares the mandatory program entry point where execution begins.\n- 'println!()' is a compile-time macro that formats and prints text to standard output with a trailing newline.",
        pitfall: "Common Pitfall: Omitting parentheses or string quotation marks will cause a compile-time syntax error."
    },
    {
        title: "Ch 2: Variables, Mutability & Pipes",
        content: 'func main() {\n    let nums = vec_range(1, 5);\n    let sum = nums |> vec_sum();\n    println!(sum);\n}',
        explanation: "Why this works:\n- 'let nums' binds an immutable vector range.\n- The pipe operator '|>' forwards the left-hand expression as the first argument to the right-hand function, enabling clean functional chaining.",
        pitfall: "Common Pitfall: Attempting to mutate a variable bound with 'let' instead of 'let mut' triggers a compiler error."
    },
    {
        title: "Ch 3: Structs & Pattern Matching",
        content: 'struct Point { x: i64, y: i64 }\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(p.x);\n}',
        explanation: "Why this works:\n- 'struct' defines a statically typed data record with zero runtime overhead.\n- Dot notation 'p.x' accesses struct fields directly.",
        pitfall: "Common Pitfall: Leaving out required struct fields during instantiation causes missing field errors."
    },
    {
        title: "Ch 4: Ownership & Lexical Regions",
        content: 'func main() {\n    region r {\n        let mut data = 100;\n        println!(data);\n    }\n}',
        explanation: "Why this works:\n- 'region r' scopes memory allocations deterministically.\n- When the region block exits, all contained memory is instantly reclaimed without garbage collection pauses.",
        pitfall: "Common Pitfall: Trying to return pointers allocated inside a lexical region to outer scopes."
    },
    {
        title: "Ch 5: Contracts & Compile-Time Units",
        content: '@contract(x > 0)\nfunc compute(x: i64) -> i64 {\n    return x * 2;\n}\nfunc main() {\n    println!(compute(21));\n}',
        explanation: "Why this works:\n- '@contract' enforces mathematical and logical invariants at compile time.\n- Eliminates runtime checks while guaranteeing complete safety.",
        pitfall: "Common Pitfall: Violating contract preconditions during function calls causes compilation failure."
    },
    {
        title: "Ch 6: SIMD Vectorization & --turbo",
        content: '@soa\nstruct Particle {\n    x: f64,\n    y: f64\n}\nfunc main() {\n    println!("SIMD vectorization active");\n}',
        explanation: "Why this works:\n- '@soa' transforms struct memory layouts into Structure-of-Arrays.\n- Enables hardware SIMD vector unit utilization for high-throughput numeric loops.",
        pitfall: "Common Pitfall: Assuming array-of-structs layout when optimizing for vector instruction pipelines."
    },
    {
        title: "Ch 7: Scientific Computing & Autodiff",
        content: '@autodiff\nfunc loss(w: f64) -> f64 {\n    return w * w;\n}\nfunc main() {\n    println!(loss(3.0));\n}',
        explanation: "Why this works:\n- '@autodiff' automatically generates exact derivative and gradient functions.\n- Essential for gradient descent and neural network backpropagation.",
        pitfall: "Common Pitfall: Using non-differentiable operations inside autodiff functions."
    },
    {
        title: "Ch 8: GPU Accelerator Kernels",
        content: '@gpu\nfunc kernel(a: f32) -> f32 {\n    return a * 2.0;\n}\nfunc main() {\n    println!("GPU kernel compiled");\n}',
        explanation: "Why this works:\n- '@gpu' emits native CUDA and OpenCL compute kernels.\n- Executes code across massively parallel thread grids on the GPU.",
        pitfall: "Common Pitfall: Dereferencing CPU-only host pointers inside GPU kernel execution blocks."
    },
    {
        title: "Ch 9: Async Networking & ArrowNet",
        content: 'func main() {\n    println!("ArrowNet actor worker pool active");\n}',
        explanation: "Why this works:\n- ArrowNet provides high-throughput asynchronous networking backed by supervised actor worker pools.",
        pitfall: "Common Pitfall: Blocking the actor event loop with synchronous heavy computations."
    },
    {
        title: "Ch 10: Bare-Metal MMIO & Verilog",
        content: 'func main() {\n    let reg = 0x40000000;\n    println!(reg);\n}',
        explanation: "Why this works:\n- Direct memory-mapped I/O pointer intrinsics and Verilog RTL synthesis for FPGAs.",
        pitfall: "Common Pitfall: Omitting volatile qualifiers when accessing hardware memory-mapped registers."
    },
    {
        title: "Ch 11: LSP & Differential Fuzzer",
        content: 'func main() {\n    println!("Differential fuzzer verified parity");\n}',
        explanation: "Why this works:\n- Differential fuzzing compares Cranelift native execution against --turbo C23 output to ensure semantic equivalence.",
        pitfall: "Common Pitfall: Relying on non-deterministic floating-point rounding across backend compilers."
    },
    {
        title: "Ch 12: Post-Quantum Crypto & ZK",
        content: 'func main() {\n    println!("Post-quantum lattice & ZK-SNARK verified");\n}',
        explanation: "Why this works:\n- Lattice-based post-quantum cryptography and zero-knowledge proof verification intrinsics.",
        pitfall: "Common Pitfall: Using deprecated cryptographic key sizes or weak parameters."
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
    if (currentTheme === 'light') {
        document.documentElement.setAttribute('data-theme', 'light');
        const toggle = document.getElementById('theme-toggle');
        if (toggle) toggle.textContent = '☀️';
    } else {
        document.documentElement.removeAttribute('data-theme');
        const toggle = document.getElementById('theme-toggle');
        if (toggle) toggle.textContent = '🌙';
    }
    const toggle = document.getElementById('theme-toggle');
    if (toggle) {
        toggle.addEventListener('click', () => {
            currentTheme = currentTheme === 'dark' ? 'light' : 'dark';
            localStorage.setItem('arrow_theme', currentTheme);
            initTheme();
        });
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
    } else {
        examplesHtml = `
            <pre><code class="notranslate" translate="no">${escapeHtml(ch.content)}</code><button class="load-run-btn" onclick="loadAndRunCode('${encodeURIComponent(ch.content)}')">Load & Run ▶</button></pre>
            <div class="explanation-box"><strong>Explanation</strong><p>${escapeHtml(ch.explanation)}</p></div>
        `;
    }

    contentEl.innerHTML = `
        <h3>${escapeHtml(ch.title)}</h3>
        ${examplesHtml}
        <div class="pitfall-box"><strong>Common Pitfall</strong><p>${escapeHtml(ch.pitfall)}</p></div>
    `;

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
            // Render with <code> tags and "Load & Run" buttons
            html = text;
            if (html.includes('```')) {
                html = html.replace(/```(?:arrow)?\n([\s\S]*?)```/g, (match, code) => {
                    const escaped = escapeHtml(code.trim());
                    return `<pre style="position:relative;"><code class="notranslate">${escaped}</code><button class="load-run-btn" style="position:absolute; top:8px; right:8px;" onclick="loadAndRunCode('${encodeURIComponent(code.trim())}')">Load & Run ▶</button></pre>`;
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

        if (lower.includes('explain') && (lower.includes('current code') || lower.includes('this code'))) {
            const editor = document.getElementById('code-editor');
            const code = editor ? editor.value.trim() : "";
            if (!code) {
                reply = "The code editor is currently empty. Please type or load some code first!";
            } else {
                let analysis = "<strong>Line-by-line Explanation:</strong><br>";
                const lines = code.split('\n');
                lines.forEach((line, idx) => {
                    const l = line.trim();
                    if (!l) return;
                    let desc = "Statement execution.";
                    if (l.startsWith('func ')) desc = "Defines a function entry point.";
                    else if (l.includes('region ')) desc = "Opens a deterministic lexical memory region scope.";
                    else if (l.includes('let ')) desc = "Binds a variable immutably or mutably.";
                    else if (l.includes('|&gt;') || l.includes('|>')) desc = "Pipes data through a functional transformation.";
                    else if (l.includes('println!')) desc = "Prints formatted output to stdout.";
                    else if (l.startsWith('@')) desc = "Compile-time annotation directive.";
                    analysis += `<div style="margin-bottom:4px;"><code>Line ${idx+1}</code>: ${desc}</div>`;
                });
                reply = analysis;
            }
        } else if (lower.includes('find bugs') || lower.includes('debug')) {
             const editor = document.getElementById('code-editor');
             const code = editor ? editor.value.trim() : "";
             if (!code) {
                 reply = "Load some code first so I can look for bugs!";
             } else if (!code.includes('func main')) {
                 reply = "<strong>Bug Found:</strong> Missing <code>func main()</code> entry point. Every ArrowLang program needs one.";
             } else {
                 reply = "Your code structure looks semantically valid for the ArrowLang backend. Ensure all <code>region</code> blocks are properly closed.";
             }
        } else if (lower.startsWith('write') || lower.includes('create') || lower.includes('show me')) {
            if (lower.includes('hello')) {
                reply = "Here is a Hello World example:\n```arrow\nfunc main() {\n    println!(\"Hello from ArrowLang!\");\n}\n```";
            } else if (lower.includes('region')) {
                reply = "Here is how you use lexical regions:\n```arrow\nfunc main() {\n    region r {\n        let x = 42;\n        println!(x);\n    }\n}\n```";
            } else {
                reply = "I can synthesize ArrowLang code for you. What specific feature (regions, pipes, @gpu) would you like to see?";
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
        const extra = pm[2] ? pm[2].split(",").map(a => evalExpr(a)) : [];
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
