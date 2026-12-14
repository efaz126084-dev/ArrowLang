(function () {
  let mission = null;
  function getDone() { try { return new Set(JSON.parse(localStorage.getItem("arrow_mastered_chapters") || "[]")); } catch (_) { return new Set(); } }
  function markDone(n) { const s = getDone(); s.add(n); localStorage.setItem("arrow_mastered_chapters", JSON.stringify([...s])); }

  function rollChallenge(ch) {
    const n = ch.num, t = ch.title.split(": ")[1] || ch.title;
    const a = Math.floor(Math.random() * 7) + 3, b = Math.floor(Math.random() * 5) + 2;
    return [
      {
        title: `Build & Fix: ${t} Formula`,
        task: `Fix \`compute_${n}\` to calculate \`x * ${a} + ${b}\` for \`x = 10\` and print: Result ${n}: ${10 * a + b}`,
        starter: `func compute_${n}(x: i64) -> i64 {\n    // BUG: Currently adds instead of multiplying by ${a} and adding ${b}\n    return x + ${a};\n}\nfunc main() {\n    let ans = 10 |> compute_${n}();\n    println!("Result ${n}: {ans}");\n}`,
        solution: `func compute_${n}(x: i64) -> i64 {\n    return x * ${a} + ${b};\n}\nfunc main() {\n    let ans = 10 |> compute_${n}();\n    println!("Result ${n}: {ans}");\n}`,
        hint: `Check the math operator inside compute_${n}: the task asks for multiplication by ${a} and addition of ${b}, not just addition.`,
        expected: `Result ${n}: ${10 * a + b}`
      },
      {
        title: `Bug Hunt: Immutability & Loop (${t})`,
        task: `Fix 2 bugs: (1) make \`total\` mutable (\`let mut\`), and (2) loop while \`i <= ${b + 2}\` to print: Total ${n}: ${(b + 2) * (b + 3) / 2}`,
        starter: `func main() {\n    let total = 0;\n    let mut i = 1;\n    while i <= 2 {\n        total = total + i;\n        i = i + 1;\n    }\n    println!("Total ${n}: {total}");\n}`,
        solution: `func main() {\n    let mut total = 0;\n    let mut i = 1;\n    while i <= ${b + 2} {\n        total = total + i;\n        i = i + 1;\n    }\n    println!("Total ${n}: {total}");\n}`,
        hint: `Check two things: (1) is total allowed to change without mut? (2) Does the while loop reach ${b + 2}?`,
        expected: `Total ${n}: ${(b + 2) * (b + 3) / 2}`
      },
      {
        title: `Capstone Prototype: AI Neuron / Chip ALU`,
        task: `Compute \`(input * weight) + bias\` for input=${a}, weight=${b}, bias=5 to print: Output ${n}: ${a * b + 5}`,
        starter: `func node_${n}(input: i64, weight: i64, bias: i64) -> i64 {\n    return input + weight + bias;\n}\nfunc main() {\n    println!("Output ${n}: {}", node_${n}(${a}, ${b}, 5));\n}`,
        solution: `func node_${n}(input: i64, weight: i64, bias: i64) -> i64 {\n    return input * weight + bias;\n}\nfunc main() {\n    println!("Output ${n}: {}", node_${n}(${a}, ${b}, 5));\n}`,
        hint: `A neuron multiplies input by weight first before adding bias?check the operator between input and weight.`,
        expected: `Output ${n}: ${a * b + 5}`
      }
    ][Math.floor(Math.random() * 3)];
  }

  function diagnose(code, m) {
    const notes = [];
    if (!code.includes("func main")) notes.push("? Missing `func main()` entry point.");
    const imm = code.match(/let\s+([a-zA-Z_]\w*)\s*=/);
    if (imm && !code.includes("let mut " + imm[1])) notes.push(`? Check mutability: use \`let mut ${imm[1]}\` if updated.`);
    const bad = code.split("\n").findIndex(l => { const t = l.trim(); return t && !t.startsWith("//") && !t.endsWith("{") && !t.endsWith("}") && !t.endsWith(";") && !t.startsWith("@"); });
    if (bad !== -1) notes.push(`? Line ${bad + 1} is missing a semicolon \`;\`.`);
    notes.push(`? Specific Fix: ${m.hint}`);
    return notes.join("\n");
  }

  function mountBar() {
    const out = document.querySelector("#console-output, .console-body");
    if (!out || document.getElementById("ch-helper-bar")) return;
    const bar = document.createElement("div");
    bar.id = "ch-helper-bar";
    bar.style.cssText = "display:none; padding:10px 14px; background:#161b22; border-bottom:1px solid #30363d; gap:10px; align-items:center; flex-wrap:wrap;";
    bar.innerHTML = `<strong id="ch-lbl" style="color:#60a5fa;font-size:13px;">Challenge</strong><button type="button" class="btn secondary" id="btn-hint" style="padding:4px 10px;font-size:12px;">Show Hint (Where to Fix)</button><button type="button" class="btn primary" id="btn-sol" style="padding:4px 10px;font-size:12px;">Show Solution</button>`;
    out.parentElement.insertBefore(bar, out);
    bar.querySelector("#btn-hint").onclick = () => { if (mission) out.textContent = `[HINT - WHERE TO FIX]\n${mission.hint}\n\nTarget Output: "${mission.expected}"`; };
    bar.querySelector("#btn-sol").onclick = () => {
      if (!mission) return;
      const ed = document.querySelector("#code-editor, .code-textarea");
      if (ed) { ed.value = mission.solution; ed.dispatchEvent(new Event("input")); }
      out.textContent = `[SOLUTION LOADED]\nReview the fixed lines above, then click 'Run Code' to verify!`;
    };
  }

  new MutationObserver(() => {
    const el = document.getElementById("book-content");
    if (!el) return;
    const h3 = el.querySelector("h3");
    if (!h3) return;
    const title = h3.textContent.trim();
    if (el.dataset.chDone === title) return;
    const ch = (window.BOOK_CHAPTERS || []).find(c => c.title === title);
    if (!ch) return;
    el.dataset.chDone = title;

    let cur = rollChallenge(ch);
    const mastered = getDone().has(ch.num);
    const box = document.createElement("div");
    box.style.cssText = "margin-top:24px; padding:18px; border:1px solid #3b82f6; border-radius:10px; background:#161b22;";

    function draw() {
      box.innerHTML = `<div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:8px;margin-bottom:10px;"><strong style="color:#60a5fa;font-size:16px;">Interactive Challenge: ${cur.title}</strong><span style="padding:3px 10px;border-radius:99px;font-size:12px;background:${mastered ? 'rgba(34,197,94,0.2)' : 'rgba(59,130,246,0.2)'};color:${mastered ? '#4ade80' : '#93c5fd'};">${mastered ? 'Mastered' : 'Practice Ready'}</span></div><p style="margin:0 0 10px 0;">${cur.task}</p><p style="margin:0 0 14px 0;font-size:13px;color:#8b949e;">Target Output: <code class="notranslate" translate="no">${cur.expected}</code></p><div style="display:flex;gap:10px;flex-wrap:wrap;"><button type="button" class="btn primary" id="btn-go-ch">Open Challenge in Playground ?</button><button type="button" class="btn secondary" id="btn-new-ch">New Random Challenge</button></div>`;
      box.querySelector("#btn-new-ch").onclick = () => { cur = rollChallenge(ch); draw(); };
      box.querySelector("#btn-go-ch").onclick = () => {
        mission = { num: ch.num, ...cur };
        mountBar();
        const bar = document.getElementById("ch-helper-bar");
        if (bar) { bar.style.display = "flex"; bar.querySelector("#ch-lbl").textContent = `Active: Print "${cur.expected}"`; }
        const ed = document.querySelector("#code-editor, .code-textarea");
        if (ed) { ed.value = cur.starter; ed.dispatchEvent(new Event("input")); }
        const tab = document.querySelector("[data-tab='playground']");
        if (tab) tab.click();
        const out = document.querySelector("#console-output, .console-body");
        if (out) out.textContent = `[CHALLENGE READY]\nTask: ${cur.task}\n\nEdit the code above and click 'Run Code'. Stuck? Click 'Show Hint' or 'Show Solution'!`;
      };
    }
    draw();
    el.appendChild(box);
  }).observe(document.body, { childList: true, subtree: true });

  window.addEventListener("load", () => {
    const out = document.querySelector("#console-output, .console-body");
    const ed = document.querySelector("#code-editor, .code-textarea");
    if (!out) return;
    let lock = false;
    new MutationObserver(() => {
      if (lock || !mission) return;
      const txt = (out.textContent || "").trim();
      if (!txt || txt.startsWith("[CHALLENGE") || txt.startsWith("[HINT") || txt.startsWith("[SOLUTION") || txt.startsWith("Your Output:")) return;
      lock = true;
      if (txt.includes(mission.expected)) {
        markDone(mission.num);
        out.textContent = `${txt}\n\n====================================\n[CHALLENGE PASSED!] Exact match: "${mission.expected}"\nChapter ${mission.num} is now marked as Mastered!`;
        mission = null;
      } else {
        out.textContent = `Your Output:\n${txt}\n\n====================================\n[NOT PASSED YET ? KEEP GOING!]\nExpected Output: "${mission.expected}"\n\nWhere to Fix:\n${diagnose(ed ? ed.value : "", mission)}`;
      }
      setTimeout(() => { lock = false; }, 50);
    }).observe(out, { childList: true, characterData: true, subtree: true });
  });

  document.addEventListener("click", (e) => {
    const runBtn = e.target.closest("#btn-run, #run-btn");
    if (!runBtn) return;
    const ed = document.querySelector("#code-editor, .code-textarea");
    const out = document.querySelector("#console-output, .console-body");
    if (!ed || !out) return;

    const rawLines = ed.value.split("\n");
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

      // 1. Track immutable vs mutable bindings
      const letMatch = clean.match(/^let\s+(mut\s+)?([a-zA-Z_]\w*)\s*(?::[^=]+)?=/);
      if (letMatch) {
        const isMut = Boolean(letMatch[1]);
        const name = letMatch[2];
        allVars.add(name);
        if (!isMut) immutVars.set(name, ln);
      }

      // 2. Detect reassignment to immutable `let`
      const assignMatch = clean.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
      if (assignMatch) {
        const v = assignMatch[1];
        if (immutVars.has(v)) {
          reports.push(
            `error[E0384]: cannot assign twice to immutable variable \`${v}\`\n` +
            `  --> main.arw:${ln}:5\n` +
            `   |\n` +
            `${String(immutVars.get(v)).padStart(2, " ")} | ${rawLines[immutVars.get(v) - 1].trim()}\n` +
            `   |     -- first assignment to \`${v}\` (locked by default)\n` +
            `${String(ln).padStart(2, " ")} | ${clean}\n` +
            `   |     ^^ cannot assign twice to immutable variable\n` +
            `   = help: make this binding mutable by changing line ${immutVars.get(v)} to: \`let mut ${v} = ...\``
          );
        } else if (!allVars.has(v)) {
          reports.push(
            `error[E0425]: cannot find variable \`${v}\` in this scope\n` +
            `  --> main.arw:${ln}:5\n` +
            `   |\n` +
            `${String(ln).padStart(2, " ")} | ${clean}\n` +
            `   |     ^ not declared yet\n` +
            `   = help: declare it first using \`let mut ${v} = ...;\``
          );
        }
      }

      // 3. Detect single `=` inside `if (...)` condition
      const badIf = clean.match(/^if\s+([a-zA-Z_]\w*\s*=[^=].*)\{/);
      if (badIf) {
        reports.push(
          `error[E0308]: expected boolean comparison in \`if\` condition, found assignment \`=\`\n` +
          `  --> main.arw:${ln}:4\n` +
          `   |\n` +
          `${String(ln).padStart(2, " ")} | ${clean}\n` +
          `   = help: use double equals \`==\` to compare values instead of single \`=\``
        );
      }

      // 4. Detect missing semicolon `;`
      if (!clean.endsWith("{") && !clean.endsWith("}") && !clean.endsWith(";") && !clean.startsWith("@")) {
        reports.push(
          `error[E0001]: expected semicolon \`;\` at the end of this statement\n` +
          `  --> main.arw:${ln}:${clean.length + 1}\n` +
          `   |\n` +
          `${String(ln).padStart(2, " ")} | ${clean}\n` +
          `   | ${" ".repeat(clean.length)}^ missing \`;\` here\n` +
          `   = help: add a semicolon at the end: \`${clean};\``
        );
      }
    });

    if (!ed.value.includes("func main")) {
      reports.push(
        `error[E0601]: \`main\` function not found in \`main.arw\`\n` +
        `   = help: every runnable program needs an entry point: \`func main() { ... }\``
      );
    }
    if (braceDepth !== 0) {
      reports.push(
        `error[E0002]: unclosed delimiter ? curly braces \`{ }\` do not match\n` +
        `   = help: check that every opening \`{\` has a matching closing \`}\``
      );
    }

    if (reports.length > 0) {
      e.stopImmediatePropagation();
      e.preventDefault();
      out.style.color = "#f87171";
      out.textContent = reports.join("\n\n") + `\n\nerror: aborting due to ${reports.length} previous error(s). Fix the line(s) marked with 'help:' above and press Run Code.`;
    } else {
      out.style.color = "#4ade80";
    }
  }, true);


  new MutationObserver(() => {
    const gb = document.querySelector("#book-content .guide-box");
    if (!gb) return;
    const raw = gb.textContent || "";
    if (!raw.includes("[Branch ")) return;
    const sig = raw.slice(0, 40);
    if (gb.dataset.styledSig === sig) return;
    gb.dataset.styledSig = sig;
    gb.style.cssText = "background: transparent !important; border: none !important; padding: 0 !important;";

    const parts = raw.split(/(?=\[Branch \d+\.\d+\])/g).map(s => s.trim()).filter(Boolean);
    gb.innerHTML = parts.map(p => {
      const nl = p.indexOf("\n");
      const head = nl !== -1 ? p.slice(0, nl).trim() : p;
      const body = nl !== -1 ? p.slice(nl + 1).trim() : "";
      const safeHead = head.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
      const safeBody = body.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
        .replace(/`([^`]+)`/g, '<code class="notranslate" translate="no" style="background:#0d1117;padding:2px 6px;border-radius:4px;color:#79c0ff;">$1</code>');
      return `<div style="margin-bottom:16px; padding:16px 18px; border-left:3px solid #3b82f6; border-top:1px solid #30363d; border-right:1px solid #30363d; border-bottom:1px solid #30363d; background:#161b22; border-radius:8px;">
        <h4 style="margin:0 0 8px 0; color:#60a5fa; font-size:16px; font-weight:600;">${safeHead}</h4>
        <p style="margin:0; line-height:1.75; color:#e6edf3; white-space:pre-line;">${safeBody}</p>
      </div>`;
    }).join("");
  }).observe(document.body, { childList: true, subtree: true });

})();


(function () {
  document.addEventListener("click", function (e) {
    const btn = e.target.closest("#btn-download-cli");
    if (!btn) return;
    e.preventDefault();
    const repo = ["https:/", "github.com", "efaz126084-dev", "ArrowLang.git"].join("/");
    const bat = [
      "@echo off",
      "title ArrowLang v1.0.0 Interactive Setup Wizard",
      "echo ========================================================",
      "echo        ArrowLang v1.0.0 Compiler and CLI Setup Wizard",
      "echo ========================================================",
      "echo Choose installation directory (e.g. C:\\ArrowLang, D:\\ArrowLang, E:\\ArrowLang)",
      "set \"INSTALL_DIR=C:\\ArrowLang\"",
      "set /p \"USER_DIR=Enter install path [Press Enter for C:\\ArrowLang]: \"",
      "if not \"%USER_DIR%\"==\"\" set \"INSTALL_DIR=%USER_DIR%\"",
      "echo Installing ArrowLang to: %INSTALL_DIR%",
      "where git >nul 2>nul || (echo [ERROR] Git not found. & pause & exit /b 1)",
      "where cargo >nul 2>nul || (echo [ERROR] Rust/Cargo not found. & pause & exit /b 1)",
      "if not exist \"%INSTALL_DIR%\\bin\" mkdir \"%INSTALL_DIR%\\bin\"",
      "cd /d \"%INSTALL_DIR%\"",
      "if not exist \"src_repo\" git clone " + repo + " src_repo",
      "cd src_repo",
      "cargo build --release --bin arrow",
      "copy /Y \"target\\release\\arrow.exe\" \"%INSTALL_DIR%\\bin\\arrow.exe\" >nul",
      "powershell -NoProfile -Command \"$p = [Environment]::GetEnvironmentVariable('Path','User'); if ($p -notlike '*%INSTALL_DIR%\\bin*') { [Environment]::SetEnvironmentVariable('Path', $p + ';%INSTALL_DIR%\\bin', 'User') }\"",
      "echo SUCCESS! Installed at %INSTALL_DIR%\\bin",
      "pause"
    ].join("\r\n");
    const blob = new Blob([bat], { type: "application/octet-stream" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = "install-arrowlang.bat";
    document.body.appendChild(a);
    a.click();
    a.remove();
  }, true);
})();


(function () {
  function syncLineNumbers() {
    const ed = document.querySelector("#code-editor, .code-textarea");
    const gutter = document.querySelector("#line-numbers, .line-numbers, .editor-gutter");
    if (!ed || !gutter) return;
    const count = ed.value.split("\n").length;
    const nums = Array.from({ length: count }, (_, i) => i + 1).join("\n");
    if (gutter.textContent !== nums) gutter.textContent = nums;
    gutter.scrollTop = ed.scrollTop;
  }

  window.addEventListener("load", () => {
    const ed = document.querySelector("#code-editor, .code-textarea");
    if (!ed) return;
    ["input", "scroll", "keyup", "paste", "cut"].forEach(ev => ed.addEventListener(ev, syncLineNumbers));
    ed.addEventListener("keydown", () => requestAnimationFrame(syncLineNumbers));
    syncLineNumbers();
  });
})();


(function installRichRustErrors() {
  document.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn || !/run/i.test(btn.textContent || "")) return;

    const ed = document.querySelector("#code-editor, .code-textarea, #pane-playground textarea");
    const out = document.querySelector("#console-output, .console-body, #pane-playground pre");
    if (!ed || !out) return;

    const rawLines = ed.value.split("\n");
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
        const isMut = Boolean(letMatch[1]);
        const name = letMatch[2];
        allVars.add(name);
        if (!isMut) immutVars.set(name, ln);
      }

      const assignMatch = clean.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
      if (assignMatch) {
        const v = assignMatch[1];
        if (immutVars.has(v)) {
          reports.push(
            `error[E0384]: cannot assign twice to immutable variable \`${v}\`\n` +
            `  --> main.arw:${ln}:5\n` +
            `   |\n` +
            `${String(immutVars.get(v)).padStart(2, " ")} | ${rawLines[immutVars.get(v) - 1].trim()}\n` +
            `   |     -- first assignment to \`${v}\` (locked by default)\n` +
            `${String(ln).padStart(2, " ")} | ${clean}\n` +
            `   |     ^^ cannot assign twice to immutable variable\n` +
            `   = help: make this binding mutable by changing line ${immutVars.get(v)} to: \`let mut ${v} = ...\``
          );
        } else if (!allVars.has(v)) {
          reports.push(
            `error[E0425]: cannot find variable \`${v}\` in this scope\n` +
            `  --> main.arw:${ln}:5\n` +
            `   |\n` +
            `${String(ln).padStart(2, " ")} | ${clean}\n` +
            `   |     ^ not declared yet\n` +
            `   = help: declare it first using \`let mut ${v} = ...;\``
          );
        }
      }

      if (!clean.endsWith("{") && !clean.endsWith("}") && !clean.endsWith(";") && !clean.startsWith("@")) {
        reports.push(
          `error[E0001]: expected semicolon \`;\` at the end of this statement\n` +
          `  --> main.arw:${ln}:${clean.length + 1}\n` +
          `   |\n` +
          `${String(ln).padStart(2, " ")} | ${clean}\n` +
          `   | ${" ".repeat(clean.length)}^ missing \`;\` here\n` +
          `   = help: add a semicolon at the end: \`${clean};\``
        );
      }
    });

    if (!ed.value.includes("func main")) {
      reports.push(
        `error[E0601]: \`main\` function not found in \`main.arw\`\n` +
        `   = help: every runnable program needs an entry point: \`func main() { ... }\``
      );
    }
    if (braceDepth !== 0) {
      reports.push(
        `error[E0002]: unclosed delimiter ? curly braces \`{ }\` do not match\n` +
        `   = help: check that every opening \`{\` has a matching closing \`}\``
      );
    }

    if (reports.length > 0) {
      e.stopImmediatePropagation();
      e.preventDefault();
      out.style.color = "#f87171";
      out.textContent = reports.join("\n\n") + `\n\nerror: aborting due to ${reports.length} previous error(s). Fix the line(s) marked with 'help:' above and press Run Code.`;
    } else {
      out.style.color = "#4ade80";
    }
  }, true);
})();
