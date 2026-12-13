const PRESETS = {
    hello: `func main() {\n    println!("Hello, ArrowLang 2026!");\n}`,
    memory_regions: `func main() {\n    region r1 {\n        let mut x = 42;\n        x += 10;\n        println!(x);\n    }\n}`,
    turbo_simd: `func main() {\n    let v = vec_range(0, 10);\n    let sum = vec_fused_map_filter_sum(v);\n    println!(sum);\n}`,
    async_http: `func main() { println!("ArrowNet active"); }`,
    baremetal_mmio: `func main() { let reg = 0x40000000; println!(reg); }`,
    gpu_compute: `func main() { let t = tensor_new(8, 8); println!("GPU ready"); }`,
    scientific_math: `func main() { let x = 3.14159; println!(x); }`
};

const CHAPTERS = [
    {
        title: "Ch 1: Hello World & Compilation",
        content: 'func main() {\n    println!("Hello, ArrowLang!");\n}',
        explanation: "How this works:\n- 'func main()' defines the mandatory program entry point.\n- 'println!()' is a macro that prints formatted text to stdout with a trailing newline.",
        pitfall: "Common Pitfall: Forgetting parentheses or quotes in macro calls will trigger a compile-time syntax error."
    },
    {
        title: "Ch 2: Variables, Mutability & Pipes",
        content: 'func main() {\n    let nums = vec_range(1, 5);\n    let sum = nums |> vec_sum();\n    println!(sum);\n}',
        explanation: "How this works:\n- 'let nums' binds an immutable vector range.\n- The pipe operator '|>' forwards the left-hand expression as the first argument to the right-hand function.",
        pitfall: "Common Pitfall: Trying to mutate an immutable binding without 'let mut'."
    },
    {
        title: "Ch 3: Structs & Pattern Matching",
        content: 'struct Point { x: i64, y: i64 }\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(p.x);\n}',
        explanation: "How this works:\n- 'struct' defines a statically typed data record.\n- Field access uses dot notation 'p.x' with zero overhead.",
        pitfall: "Common Pitfall: Omitting struct fields during instantiation causes incomplete struct errors."
    },
    {
        title: "Ch 4: Ownership & Lexical Regions",
        content: 'func main() {\n    region r {\n        let mut data = 100;\n        println!(data);\n    }\n}',
        explanation: "How this works:\n- 'region r' scopes memory allocations deterministically.\n- When the region block exits, all contained memory is reclaimed instantly without GC pauses.",
        pitfall: "Common Pitfall: Attempting to return references allocated inside a short-lived region to outer scopes."
    },
    {
        title: "Ch 5: Contracts & Compile-Time Units",
        content: '@contract(x > 0)\nfunc compute(x: i64) -> i64 {\n    return x * 2;\n}\nfunc main() {\n    println!(compute(21));\n}',
        explanation: "How this works:\n- '@contract' enforces mathematical and logical invariants at compile time.\n- Eliminates runtime checks while guaranteeing safety.",
        pitfall: "Common Pitfall: Passing values that violate preconditions causes compilation failure."
    },
    {
        title: "Ch 6: SIMD Vectorization & --turbo",
        content: '@soa\nstruct Particle {\n    x: f64,\n    y: f64\n}\nfunc main() {\n    println!("SIMD vectorization active");\n}',
        explanation: "How this works:\n- '@soa' transforms struct memory layout into Structure-of-Arrays.\n- Enables hardware vector SIMD unit utilization.",
        pitfall: "Common Pitfall: Assuming AOS layout without @soa when targeting vector pipelines."
    },
    {
        title: "Ch 7: Scientific Computing & Autodiff",
        content: '@autodiff\nfunc loss(w: f64) -> f64 {\n    return w * w;\n}\nfunc main() {\n    println!(loss(3.0));\n}',
        explanation: "How this works:\n- '@autodiff' automatically generates exact derivative and gradient functions.\n- Essential for neural network backpropagation.",
        pitfall: "Common Pitfall: Using non-differentiable control flow inside autodiff blocks."
    },
    {
        title: "Ch 8: GPU Accelerator Kernels",
        content: '@gpu\nfunc kernel(a: f32) -> f32 {\n    return a * 2.0;\n}\nfunc main() {\n    println!("GPU kernel compiled");\n}',
        explanation: "How this works:\n- '@gpu' emits native CUDA and OpenCL compute kernels.\n- Executes across massively parallel thread grids.",
        pitfall: "Common Pitfall: Accessing host-only memory pointers inside GPU execution kernels."
    },
    {
        title: "Ch 9: Async Networking & ArrowNet",
        content: 'func main() {\n    println!("ArrowNet actor worker pool active");\n}',
        explanation: "How this works:\n- ArrowNet provides high-throughput async networking backed by supervised actor worker pools.",
        pitfall: "Common Pitfall: Blocking the event loop with synchronous heavy computation."
    },
    {
        title: "Ch 10: Bare-Metal MMIO & Verilog",
        content: 'func main() {\n    let reg = 0x40000000;\n    println!(reg);\n}',
        explanation: "How this works:\n- Direct memory-mapped I/O pointer intrinsics and Verilog RTL synthesis for FPGAs.",
        pitfall: "Common Pitfall: Missing volatile qualifiers on memory-mapped hardware registers."
    },
    {
        title: "Ch 11: LSP & Differential Fuzzer",
        content: 'func main() {\n    println!("Differential fuzzer verified parity");\n}',
        explanation: "How this works:\n- Differential fuzzing compares Cranelift native execution against --turbo C23 output.",
        pitfall: "Common Pitfall: Non-deterministic floating-point rounding across optimization levels."
    },
    {
        title: "Ch 12: Post-Quantum Crypto & ZK",
        content: 'func main() {\n    println!("Post-quantum lattice & ZK-SNARK verified");\n}',
        explanation: "How this works:\n- Lattice-based post-quantum cryptography and zero-knowledge proof verification.",
        pitfall: "Common Pitfall: Using deprecated cryptographic key lengths."
    }
];

let currentLanguage = localStorage.getItem('arrow_lang') || 'en';
let currentTheme = localStorage.getItem('arrow_theme') || 'dark';
let currentChapterIndex = 0;

document.addEventListener('DOMContentLoaded', () => {
    initTheme();
    initLanguage();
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

function initLanguage() {
    const sel = document.getElementById('lang-selector');
    if (!sel) return;
    sel.value = currentLanguage;
    if (currentLanguage === 'ar') document.documentElement.setAttribute('dir', 'rtl');
    else document.documentElement.setAttribute('dir', 'ltr');
    sel.addEventListener('change', (e) => {
        currentLanguage = e.target.value;
        localStorage.setItem('arrow_lang', currentLanguage);
        if (currentLanguage === 'ar') document.documentElement.setAttribute('dir', 'rtl');
        else document.documentElement.setAttribute('dir', 'ltr');
    });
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
    let analysis = "Structural Analysis:\\n";
    if (code.includes('region')) analysis += "- Contains lexical memory region block for deterministic scoped allocation.\\n";
    if (code.includes('struct')) analysis += "- Defines statically typed data structure container.\\n";
    if (code.includes('|&gt;') || code.includes('|>')) analysis += "- Utilizes functional pipe operator for data transformation chaining.\\n";
    if (code.includes('@contract')) analysis += "- Enforces compile-time invariant contract verification.\\n";
    if (code.includes('@soa')) analysis += "- Applies Structure-of-Arrays memory layout transformation for SIMD.\\n";
    if (code.includes('@autodiff')) analysis += "- Generates automatic differentiation gradient functions.\\n";
    if (code.includes('@gpu')) analysis += "- Emits parallel CUDA and OpenCL compute accelerator kernels.\\n";
    if (!code.includes('region') && !code.includes('struct') && !code.includes('|') && !code.includes('@')) {
        analysis += "- Standard sequential execution block with zero-overhead standard library calls.";
    }
    breakdown.textContent = analysis;
}

function initBook() {
    const nav = document.getElementById('book-nav');
    const search = document.getElementById('book-search');
    if (!nav) return;

    function renderChapters(filter = '') {
        nav.innerHTML = '';
        CHAPTERS.filter(ch => ch.title.toLowerCase().includes(filter.toLowerCase())).forEach((ch, idx) => {
            const a = document.createElement('a');
            a.className = 'chapter-link notranslate';
            a.href = '#';
            a.textContent = ch.title;
            a.addEventListener('click', (e) => {
                e.preventDefault();
                loadChapter(ch);
                document.querySelectorAll('.chapter-link').forEach(l => l.classList.remove('active'));
                a.classList.add('active');
            });
            nav.appendChild(a);
        });
    }

    if (search) {
        search.addEventListener('input', (e) => renderChapters(e.target.value));
    }
    renderChapters();
    if (CHAPTERS.length > 0) loadChapter(CHAPTERS[0]);
}

function loadChapter(ch) {
    const contentEl = document.getElementById('book-content');
    if (!contentEl) return;
    contentEl.innerHTML = `
        <h3 class="notranslate">${escapeHtml(ch.title)}</h3>
        <pre><code>${escapeHtml(ch.content)}</code><button class="load-run-btn" onclick="loadAndRunCode(\`${encodeURIComponent(ch.content)}\`)">Load & Run ▶</button></pre>
        <div class="explanation-box notranslate"><strong>Code Explanation:</strong><p>${escapeHtml(ch.explanation)}</p></div>
        <div class="pitfall-box notranslate"><strong>Engineering Note & Pitfalls:</strong><p>${escapeHtml(ch.pitfall)}</p></div>
    `;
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
                navigator.clipboard.writeText(editor.value).then(() => alert('Playground code copied to clipboard successfully.'));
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

    function appendMsg(sender, text) {
        if (!chatBox) return;
        const div = document.createElement('div');
        div.className = `chat-message ${sender} notranslate`;
        div.innerHTML = `<p class="notranslate">${escapeHtml(text)}</p>`;
        chatBox.appendChild(div);
        chatBox.scrollTop = chatBox.scrollHeight;
    }

    function handleQuery(q) {
        appendMsg('user', q);
        const lower = q.toLowerCase();
        let reply = "I am your ArrowLang Reference Assistant. Ask me about syntax, lexical regions, --turbo SIMD, @gpu, @contract, or autodiff!";
        if (typeof TUTOR_KB !== 'undefined') {
            for (const [key, val] of Object.entries(TUTOR_KB)) {
                if (lower.includes(key)) {
                    reply = val;
                    break;
                }
            }
        }
        setTimeout(() => appendMsg('bot', reply), 180);
    }

    if (sendBtn && input) {
        sendBtn.addEventListener('click', () => {
            const val = input.value.trim();
            if (val) {
                handleQuery(val);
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
                const editor = document.getElementById('code-editor');
                const code = editor ? editor.value : "func main() {}";
                handleQuery("Explain this code snippet: " + code);
            } else if (action === 'regions') {
                handleQuery("How do lexical memory regions work?");
            } else if (action === 'gpu') {
                handleQuery("Show @gpu kernel syntax and compilation.");
            } else if (action === 'bengali') {
                handleQuery("বাংলায় বোঝাও");
            }
        });
    });
}

function initQuiz() {
    const startBtn = document.getElementById('btn-start-quiz');
    const chapterSel = document.getElementById('quiz-chapter-select');
    const quizBody = document.getElementById('quiz-body');
    const certBox = document.getElementById('quiz-cert');

    if (!startBtn) return;

    startBtn.addEventListener('click', () => {
        const ch = chapterSel ? chapterSel.value : 'all';
        const questions = (typeof QUIZ_DATA !== 'undefined' && QUIZ_DATA[ch]) ? QUIZ_DATA[ch] : ((typeof QUIZ_QUESTIONS !== 'undefined' && QUIZ_QUESTIONS[ch]) ? QUIZ_QUESTIONS[ch] : (QUIZ_DATA['all'] || []));

        if (certBox) certBox.style.display = 'none';
        if (quizBody) {
            quizBody.style.display = 'block';
            quizBody.innerHTML = '';
        }

        questions.forEach((q, idx) => {
            const qDiv = document.createElement('div');
            qDiv.className = 'quiz-question-card notranslate';
            let optsHtml = '';
            q.options.forEach((opt, oIdx) => {
                optsHtml += `<label class="quiz-option notranslate"><input type="radio" name="q_${idx}" value="${oIdx}"> ${escapeHtml(opt)}</label>`;
            });
            qDiv.innerHTML = `<p class="notranslate"><strong>Q${idx+1}:</strong> ${escapeHtml(q.question)}</p><div class="quiz-options notranslate" style="margin-top:8px;">${optsHtml}</div><div class="quiz-feedback" id="feedback_${idx}" style="margin-top:8px; font-size:12px; font-weight:600; display:none;"></div>`;
            quizBody.appendChild(qDiv);
        });

        const submitBtn = document.createElement('button');
        submitBtn.className = 'btn primary';
        submitBtn.textContent = 'Submit Answers & Grade Exam';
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
                            feedbackEl.style.color = '#f85149';
                            feedbackEl.textContent = 'Incorrect. ' + (q.explanation || '');
                        }
                    }
                } else {
                    if (feedbackEl) {
                        feedbackEl.style.display = 'block';
                        feedbackEl.style.color = '#f85149';
                        feedbackEl.textContent = 'Unanswered. Correct answer: ' + q.options[q.correct] + '. ' + (q.explanation || '');
                    }
                }
            });

            const pct = Math.round((score / questions.length) * 100);
            if (certBox) {
                certBox.style.display = 'block';
                if (pct >= 80) {
                    certBox.innerHTML = `
                        <div class="cert-card notranslate">
                            <h3 style="color: var(--accent-green); font-size: 20px; margin-bottom: 8px;">Official Certificate of Mastery</h3>
                            <p>ArrowLang 2026 Mastery Suite Certification</p>
                            <p style="font-size: 24px; font-weight: 700; margin: 12px 0; color: var(--accent-blue);">Score: ${pct}% (${score}/${questions.length})</p>
                            <p style="color: var(--text-secondary); font-size: 13px;">Verified Systems Engineering Competency. Signed by ArrowLang Core Team.</p>
                            <button class="btn primary" style="margin-top: 16px;" onclick="window.print()">Print Certificate</button>
                        </div>
                    `;
                } else {
                    certBox.innerHTML = `
                        <h3 style="color: #f85149;">Exam Score: ${pct}% (${score}/${questions.length})</h3>
                        <p>Score >= 80% required to pass. Review The Book chapters and try again.</p>
                    `;
                }
                certBox.scrollIntoView({ behavior: 'smooth' });
            }
        });
        quizBody.appendChild(submitBtn);
    });
}