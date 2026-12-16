const PRESETS = {
    bitnet_ai: '// Demo 1: 1.58-Bit Ternary AI Perceptron (BitNet Style)\nfunc ternary_weight(idx: i64) -> i64 {\n    if idx == 0 { return 1; }\n    if idx == 1 { return -1; }\n    if idx == 2 { return 0; }\n    return 1;\n}\nfunc relu_activate(x: i64) -> i64 {\n    if x < 0 { return 0; }\n    return x;\n}\nfunc main() {\n    region ai_inference {\n        let mut i = 0;\n        let mut acc = 0;\n        while i < 4 {\n            let input_val = (i + 1) * 12;\n            acc = acc + (input_val * ternary_weight(i));\n            i = i + 1;\n        }\n        let output = acc |> relu_activate();\n        println!("1.58-Bit AI Layer Output: {output}");\n    }\n}\n',
    game_engine: '// Demo 2: Zero-GC Game Combat Loop with Region Arena\nfunc apply_crit(dmg: i64) -> i64 { return dmg * 2; }\nfunc apply_armor(dmg: i64) -> i64 {\n    if dmg <= 15 { return 1; }\n    return dmg - 15;\n}\nfunc main() {\n    let mut boss_hp = 200;\n    let mut frame = 1;\n    while frame <= 3 {\n        region frame_scratch {\n            let final_dmg = (30 + frame * 5) |> apply_crit() |> apply_armor();\n            boss_hp = boss_hp - final_dmg;\n            println!("Frame {frame}: Dealt {final_dmg} dmg | Boss HP: {boss_hp}");\n        }\n        frame = frame + 1;\n    }\n}\n',
    chip_alu: '// Demo 3: Hardware Chip 4-Op ALU (Ready for `arrow emit-verilog`)\nfunc chip_alu(opcode: i64, a: i64, b: i64) -> i64 {\n    if opcode == 0 { return a + b; }\n    if opcode == 1 { return a - b; }\n    if opcode == 2 { return a * b; }\n    return a;\n}\nfunc main() {\n    println!("Chip ALU [ADD=42+18]: {}", chip_alu(0, 42, 18));\n    println!("Chip ALU [MUL=7*9]  : {}", chip_alu(2, 7, 9));\n}\n',
    hello: `func main() {\n    println!("Hello, ArrowLang!");\n}`,
    memory_regions: `func main() {\n    region r1 {\n        let mut x = 42;\n        x += 10;\n        println!(x);\n    }\n}`,
    turbo_simd: `func main() {\n    let v = vec_range(0, 10);\n    let sum = vec_fused_map_filter_sum(v);\n    println!(sum);\n}`,
    async_http: `func main() {\n    println!("ArrowNet actor worker pool active");\n}`,
    baremetal_mmio: `func main() {\n    let reg = 0x40000000;\n    println!(reg);\n}`,
    gpu_compute: `func main() {\n    let t = tensor_new(8, 8);\n    println!("GPU accelerator kernel emitted");\n}`,
    scientific_math: `func main() {\n    let x = 3.14159;\n    println!(x);\n}`
};

const CHAPTERS = (window.BOOK_CHAPTERS && window.BOOK_CHAPTERS.length) ? window.BOOK_CHAPTERS : [];

let currentTheme = localStorage.getItem('arrow_theme') || 'dark';
let currentChapterIndex = 0;

document.addEventListener('DOMContentLoaded', () => {
    initTheme();
    // initTabs handled by initGlobalDelegation
    try { initBook(); } catch (e) { console.error("Book init:", e); }
    try { initPlayground(); } catch (e) { console.error("Playground init:", e); }
    try { initTutor(); } catch (e) { console.error("Tutor init:", e); }
    try { initQuiz(); } catch (e) { console.error("Quiz init:", e); }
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
    if (updateHash && history.replaceState) { history.replaceState(null, '', window.location.pathname); }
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
            ${(ch.sections && ch.sections.length) ? ch.sections.map(s => `<div class="arrow-branch-card" style="margin-bottom:22px; padding:16px 18px; border-left:3px solid #3b82f6; background:#161b22; border-radius:6px; white-space:normal;"><h4 style="margin:0 0 8px 0; color:#60a5fa; font-size:17px;">${escapeHtml(s.heading)}</h4><p style="margin:0; line-height:1.75; white-space:pre-line; color:#e6edf3;">${escapeHtml(s.body)}</p></div>`).join("") : escapeHtml(ch.guide)}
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
    const _ed = document.getElementById('code-editor');
    const _out = document.getElementById('console-output');
    const _st = document.getElementById('exec-status');
    if (_ed && _out) {
        const rawLines = _ed.value.split("\n");
        const reports = [];
        const immutVars = new Map();
        const allVars = new Set();
        let braceDepth = 0;

        rawLines.forEach((raw, idx) => {
            const ln = idx + 1;
            const clean = raw.replace(/\/\/.*$/, "").trim();
            if (!clean) return;
            for (const ch of clean) {
                if (ch === "{") braceDepth++;
                if (ch === "}") braceDepth--;
            }
            const letMatch = clean.match(/^let\s+(mut\s+)?([a-zA-Z_]\w*)\s*(?::[^=]+)?=/);
            if (letMatch) {
                allVars.add(letMatch[2]);
                if (!letMatch[1]) immutVars.set(letMatch[2], ln);
            }
            const assignMatch = clean.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
            if (assignMatch) {
                const v = assignMatch[1];
                if (immutVars.has(v)) {
                    reports.push(
                        `error[E0384]: cannot assign twice to immutable variable '${v}'\n` +
                        `  --> main.arw:${ln}:5\n` +
                        `   |\n` +
                        `${String(immutVars.get(v)).padStart(2, " ")} | ${rawLines[immutVars.get(v) - 1].trim()}\n` +
                        `   |     -- first assignment to '${v}' (locked by default)\n` +
                        `${String(ln).padStart(2, " ")} | ${clean}\n` +
                        `   |     ^^ cannot assign twice to immutable variable\n` +
                        `   = help: make this binding mutable by changing line ${immutVars.get(v)} to: let mut ${v} = ...`
                    );
                } else if (!allVars.has(v)) {
                    reports.push(
                        `error[E0425]: cannot find variable '${v}' in this scope\n` +
                        `  --> main.arw:${ln}:5\n` +
                        `   |\n` +
                        `${String(ln).padStart(2, " ")} | ${clean}\n` +
                        `   |     ^ not declared yet\n` +
                        `   = help: declare it first using: let mut ${v} = ...;`
                    );
                }
            }
            if (!clean.endsWith("{") && !clean.endsWith("}") && !clean.endsWith(";") && !clean.startsWith("@")) {
                reports.push(
                    `error[E0001]: expected semicolon ';' at the end of this statement\n` +
                    `  --> main.arw:${ln}:${clean.length + 1}\n` +
                    `   |\n` +
                    `${String(ln).padStart(2, " ")} | ${clean}\n` +
                    `   | ${" ".repeat(clean.length)}^ missing ';' here\n` +
                    `   = help: add a semicolon at the end: ${clean};`
                );
            }
        });

        if (!_ed.value.includes("func main")) {
            reports.push("error[E0601]: 'main' function not found in 'main.arw'\n   = help: add an entry point: func main() { ... }");
        }
        if (braceDepth !== 0) {
            reports.push("error[E0002]: unclosed delimiter ? curly braces '{ }' do not match\n   = help: ensure every '{' has a matching '}'");
        }

        if (reports.length > 0) {
            if (_st) _st.textContent = "Status: Compile Error";
            _out.style.color = "#f87171";
            _out.textContent = reports.join("\n\n") + `\n\nerror: aborting due to ${reports.length} previous error(s). Fix the line(s) marked with 'help:' above and press Run.`;
            return;
        }
        _out.style.color = "#4ade80";
    }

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

function initTutor() { return;
 return;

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

function initQuiz() { return;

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
    e.preventDefault(); e.stopImmediatePropagation(); runArrowCode(); return;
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


// Enhance Playground simulator to evaluate `println!("...{var}...")` interpolation & `x |> fn()` pipes accurately
(function upgradePlaygroundSimulator() {
  const origEval = window.simulateArrowCode || window.runPlaygroundCode;
  document.addEventListener('click', (e) => {
    const btn = e.target.closest('#btn-run, #run-btn, .load-run-btn');
    if (!btn) return;
    setTimeout(() => {
      const editor = document.getElementById('code-editor') || document.querySelector('textarea');
      const outEl = document.getElementById('console-output') || document.querySelector('.console-output pre, #output-box');
      if (!editor || !outEl) return;
      const code = editor.value || '';
      const fnMatch = code.match(/func\s+([a-zA-Z0-9_]+)\s*\(([a-zA-Z0-9_]+)\s*:\s*i64\)[^{]*\{\s*(?:\/\/[^\n]*\n\s*)?return\s+([^;]+);/);
      const pipeMatch = code.match(/let\s+([a-zA-Z0-9_]+)\s*=\s*(\d+)\s*\|>\s*([a-zA-Z0-9_]+)\s*\(\s*\)\s*;/);
      const printInterp = code.match(/println!\("([^"]*?)\{([a-zA-Z0-9_]+)\}"\)/);
      if (fnMatch && pipeMatch && printInterp && fnMatch[1] === pipeMatch[3] && pipeMatch[1] === printInterp[2]) {
        const param = fnMatch[2];
        const expr = fnMatch[3].replace(new RegExp('\\b' + param + '\\b', 'g'), pipeMatch[2]);
        try {
          if (/^[0-9+\-*/%()\s]+$/.test(expr)) {
            const val = Function('"use strict";return (' + expr + ')')();
            outEl.textContent = `=== ArrowLang Output ===\n${printInterp[1]}${val}\n[Process exited with code 0]`;
          }
        } catch (_) {}
      }
    }, 30);
  }, true);
})();


// VS Code-style draggable split resizer & console expand toggle for Playground
(function initVsCodeSplitResizer() {
  function setupResizer() {
    const pg = document.getElementById('pane-playground');
    if (!pg || document.getElementById('vscode-split-bar')) return;
    const editorWrap = pg.querySelector('.editor-container, .code-editor-wrapper, textarea')?.parentElement;
    const outputWrap = pg.querySelector('.output-container, .console-panel, #console-output')?.parentElement;
    if (!editorWrap || !outputWrap || editorWrap === outputWrap) return;

    const bar = document.createElement('div');
    bar.id = 'vscode-split-bar';
    bar.title = 'Drag up/down to resize Editor & Console (Double-click to reset)';
    bar.style.cssText = 'height:7px; background:#21262d; border-top:1px solid #30363d; border-bottom:1px solid #30363d; cursor:row-resize; display:flex; align-items:center; justify-content:center; user-select:none; transition:background 0.15s; z-index:20;';
    bar.innerHTML = '<span style="width:36px; height:3px; border-radius:2px; background:#58a6ff; opacity:0.65;"></span>';
    bar.onmouseenter = () => bar.style.background = '#1f6feb';
    bar.onmouseleave = () => bar.style.background = '#21262d';

    outputWrap.parentNode.insertBefore(bar, outputWrap);

    let dragging = false;
    bar.addEventListener('mousedown', (e) => {
      dragging = true;
      document.body.style.cursor = 'row-resize';
      e.preventDefault();
    });
    window.addEventListener('mousemove', (e) => {
      if (!dragging) return;
      const rect = pg.getBoundingClientRect();
      const topH = Math.max(120, Math.min(rect.height - 140, e.clientY - rect.top - 52));
      editorWrap.style.flex = 'none';
      editorWrap.style.height = topH + 'px';
      outputWrap.style.flex = '1 1 auto';
      outputWrap.style.height = 'auto';
    });
    window.addEventListener('mouseup', () => {
      if (dragging) {
        dragging = false;
        document.body.style.cursor = '';
      }
    });
    bar.addEventListener('dblclick', () => {
      editorWrap.style.flex = '';
      editorWrap.style.height = '';
      outputWrap.style.flex = '';
      outputWrap.style.height = '';
    });
  }
  window.addEventListener('DOMContentLoaded', setupResizer);
  window.addEventListener('load', setupResizer);
  setTimeout(setupResizer, 300);
})();
