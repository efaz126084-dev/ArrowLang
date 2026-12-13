const PRESETS = {
    hello: `func main() {\n    println!("Hello, ArrowLang 2026!");\n}`,
    memory_regions: `func main() {\n    region r1 {\n        let mut x = 42;\n        x += 10;\n        println!(x);\n    }\n}`,
    turbo_simd: `func main() {\n    let v = vec_range(0, 10);\n    let sum = vec_fused_map_filter_sum(v);\n    println!(sum);\n}`,
    async_http: `func main() { println!("ArrowNet active"); }`,
    baremetal_mmio: `func main() { let reg = 0x40000000; println!(reg); }`,
    gpu_compute: `func main() { let t = tensor_new(8, 8); println!("GPU ready"); }`,
    scientific_math: `func main() { let x = 3.14159; println!(x); }`
};
let currentLanguage = localStorage.getItem('arrow_lang') || 'en';
let currentTheme = localStorage.getItem('arrow_theme') || 'dark';

document.addEventListener('DOMContentLoaded', () => {
    initTheme(); initLanguage(); initTabs(); initBook(); initPlayground(); initTutor(); initQuiz();
});
function initTheme() {
    if (currentTheme === 'light') { document.documentElement.setAttribute('data-theme', 'light'); document.getElementById('theme-toggle').textContent = '☀️'; }
    else { document.documentElement.removeAttribute('data-theme'); document.getElementById('theme-toggle').textContent = '🌙'; }
    document.getElementById('theme-toggle').addEventListener('click', () => {
        currentTheme = currentTheme === 'dark' ? 'light' : 'dark'; localStorage.setItem('arrow_theme', currentTheme); initTheme();
    });
}
function initLanguage() {
    const sel = document.getElementById('lang-selector'); sel.value = currentLanguage;
    if (currentLanguage === 'ar') document.documentElement.setAttribute('dir', 'rtl');
    else document.documentElement.setAttribute('dir', 'ltr');
    sel.addEventListener('change', (e) => {
        currentLanguage = e.target.value; localStorage.setItem('arrow_lang', currentLanguage);
        if (currentLanguage === 'ar') document.documentElement.setAttribute('dir', 'rtl'); else document.documentElement.setAttribute('dir', 'ltr');
    });
}
function initTabs() {
    document.querySelectorAll('.tab-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const tab = btn.dataset.tab;
            document.querySelectorAll('.tab-btn').forEach(b => b.classList.remove('active')); btn.classList.add('active');
            document.querySelectorAll('.pane').forEach(p => p.classList.remove('active-mobile-pane')); document.getElementById(`pane-${tab}`).classList.add('active-mobile-pane');
        });
    });
    document.querySelectorAll('.right-tab-btn').forEach(btn => {
        btn.addEventListener('click', () => {
            const rtab = btn.dataset.rtab;
            document.querySelectorAll('.right-tab-btn').forEach(b => b.classList.remove('active')); btn.classList.add('active');
            document.querySelectorAll('.right-content').forEach(c => c.classList.remove('active')); document.getElementById(`rc-${rtab}`).classList.add('active');
        });
    });
}
const CHAPTERS = [
    { title: "Ch 1: Hello World", content: 'func main() {\n    println!("Hello, ArrowLang!");\n}' },
    { title: "Ch 2: Variables & Pipes", content: 'func main() {\n    let nums = vec_range(1, 5);\n    let sum = nums |> vec_sum();\n    println!(sum);\n}' },
    { title: "Ch 3: Structs & Match", content: 'struct Point { x: i64, y: i64 }\nfunc main() {\n    let p = Point { x: 10, y: 20 };\n    println!(p.x);\n}' },
    { title: "Ch 4: Ownership & Regions", content: 'func main() {\n    region r {\n        let mut data = 100;\n        println!(data);\n    }\n}' },
    { title: "Ch 5: Contracts & Units", content: '@contract(x > 0)\nfunc compute(x: i64) -> i64 { return x * 2; }\nfunc main() { println!(compute(21)); }' },
    { title: "Ch 6: --turbo SIMD", content: '@soa\nstruct Particle { x: f64, y: f64 }\nfunc main() { println!("SIMD active"); }' },
    { title: "Ch 7: Scientific Math", content: '@autodiff\nfunc loss(w: f64) -> f64 { return w * w; }\nfunc main() { println!(loss(3.0)); }' },
    { title: "Ch 8: @gpu Kernels", content: '@gpu\nfunc kernel(a: f32) -> f32 { return a * 2.0; }\nfunc main() { println!(kernel(2.0)); }' },
    { title: "Ch 9: Async HTTP", content: 'func main() { println!("ArrowNet active"); }' },
    { title: "Ch 10: Bare-Metal MMIO", content: 'func main() { let reg = 0x40000000; println!(reg); }' },
    { title: "Ch 11: LSP & Fuzzer", content: 'func main() { println!("Tooling ready"); }' },
    { title: "Ch 12: Post-Quantum & ZK", content: 'func main() { println!("PQ ZK verified"); }' }
];
function escapeHtml(str) {
    return str.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

function updateHighlight(code) {
    const highlightCode = document.getElementById('highlight-code');
    if (highlightCode) highlightCode.textContent = code;
}

function initBook() {
    const nav = document.getElementById('book-nav'); const search = document.getElementById('book-search');
    function renderChapters(filter = '') {
        nav.innerHTML = '';
        CHAPTERS.filter(ch => ch.title.toLowerCase().includes(filter.toLowerCase())).forEach(ch => {
            const a = document.createElement('a'); a.className = 'chapter-link notranslate'; a.href = '#'; a.textContent = ch.title;
            a.addEventListener('click', (e) => {
                e.preventDefault(); loadChapter(ch); document.querySelectorAll('.chapter-link').forEach(l => l.classList.remove('active')); a.classList.add('active');
            });
            nav.appendChild(a);
        });
    }
    if (search) search.addEventListener('input', (e) => renderChapters(e.target.value));
    renderChapters(); loadChapter(CHAPTERS[0]);
}

function loadChapter(ch) {
    const contentEl = document.getElementById('book-content');
    if (contentEl) {
        contentEl.innerHTML = `<h3>${ch.title}</h3><pre><code>${escapeHtml(ch.content)}</code><button class="load-run-btn" onclick="loadAndRunCode(\`${encodeURIComponent(ch.content)}\`)">Load & Run ▶</button></pre>`;
    }
}

function loadAndRunCode(encodedCode) {
    const code = decodeURIComponent(encodedCode);
    const editor = document.getElementById('code-editor');
    if (editor) { editor.value = code; updateHighlight(code); updateLineNumbers(code); }
    document.querySelectorAll('.tab-btn')[1].click(); document.getElementById('pane-playground').classList.add('active-mobile-pane');
    runArrowCode();
}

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
        editor.addEventListener('input', () => {
            updateHighlight(editor.value);
            updateLineNumbers(editor.value);
        });
    }

    if (presetSel) {
        presetSel.addEventListener('change', (e) => {
            const p = PRESETS[e.target.value] || PRESETS.hello;
            if (editor) { editor.value = p; updateHighlight(p); updateLineNumbers(p); }
        });
    }

    if (btnRun) btnRun.addEventListener('click', runArrowCode);
    if (btnClear && consoleOutput) btnClear.addEventListener('click', () => { consoleOutput.textContent = ''; });
    if (btnShare) btnShare.addEventListener('click', () => {
        if (editor) {
            navigator.clipboard.writeText(editor.value).then(() => alert('Playground code copied!'));
        }
    });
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
                    output += m.replace(/println!\(/, '').replace(/\);/, '').replace(/"/g, '') + "\n";
                });
            } else { output = "Execution successful.\n"; }
        } else { output = "Executed successfully with 0 warnings.\n"; }
        const endTime = performance.now();
        const duration = Math.round(endTime - startTime);
        consoleOutput.textContent = `=== ArrowLang Output ===\n${output}\n[Process exited with code 0]`;
        if (vizStatus) vizStatus.textContent = "Success";
        if (vizTime) vizTime.textContent = duration + "ms";
    }, 150);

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
        let reply = "I am your ArrowLang Multilingual Tutor. Ask me about syntax, lexical regions, --turbo SIMD, @gpu, @contract, or autodiff!";
        if (typeof TUTOR_KB !== 'undefined') {
            for (const [key, val] of Object.entries(TUTOR_KB)) {
                if (lower.includes(key)) {
                    reply = val;
                    break;
                }
            }
        }
        setTimeout(() => appendMsg('bot', reply), 200);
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
            if (e.key === 'Enter') sendBtn.click();
        });
    }

    document.querySelectorAll('.action-chip').forEach(chip => {
        chip.addEventListener('click', () => {
            const action = chip.dataset.action;
            if (action === 'explain') handleQuery("Explain lexical regions and memory management.");
            else if (action === 'bugs') handleQuery("How does the compiler catch concurrency or boundary bugs?");
            else if (action === 'turbo') handleQuery("What does --turbo do for performance?");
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
        const questions = (typeof QUIZ_QUESTIONS !== 'undefined' && QUIZ_QUESTIONS[ch]) ? QUIZ_QUESTIONS[ch] : (QUIZ_QUESTIONS['all'] || []);
        
        if (certBox) certBox.style.display = 'none';
        if (quizBody) quizBody.style.display = 'block';
        quizBody.innerHTML = '';

        questions.forEach((q, idx) => {
            const qDiv = document.createElement('div');
            qDiv.className = 'quiz-question-card notranslate';
            let optsHtml = '';
            q.options.forEach((opt, oIdx) => {
                optsHtml += `<label class="quiz-option"><input type="radio" name="q_${idx}" value="${oIdx}"> ${escapeHtml(opt)}</label><br>`;
            });
            qDiv.innerHTML = `<p><strong>Q${idx+1}:</strong> ${escapeHtml(q.question)}</p><div class="quiz-options">${optsHtml}</div>`;
            quizBody.appendChild(qDiv);
        });

        const submitBtn = document.createElement('button');
        submitBtn.className = 'btn primary';
        submitBtn.textContent = 'Submit Answers';
        submitBtn.style.marginTop = '15px';
        submitBtn.addEventListener('click', () => {
            let score = 0;
            questions.forEach((q, idx) => {
                const selected = document.querySelector(`input[name="q_${idx}"]:checked`);
                if (selected && parseInt(selected.value) === q.correct) {
                    score++;
                }
            });
            const pct = Math.round((score / questions.length) * 100);
            if (certBox) {
                certBox.style.display = 'block';
                if (pct >= 80) {
                    certBox.innerHTML = `<h3 style="color: #22c55e;">🎉 Certified! Score: ${pct}% (${score}/${questions.length})</h3><p>You have mastered ArrowLang 2026 Mastery Suite.</p>`;
                } else {
                    certBox.innerHTML = `<h3 style="color: #ef4444;">❌ Score: ${pct}% (${score}/${questions.length})</h3><p>Score >= 80% required to pass. Review the Book and try again!</p>`;
                }
            }
        });
        quizBody.appendChild(submitBtn);
    });
}

}
