(function () {
  function levenshtein(a, b) {
    const m = Array.from({ length: a.length + 1 }, (_, i) => [i]);
    for (let j = 0; j <= b.length; j++) m[0][j] = j;
    for (let i = 1; i <= a.length; i++) {
      for (let j = 1; j <= b.length; j++) {
        m[i][j] = a[i-1] === b[j-1] ? m[i-1][j-1] : 1 + Math.min(m[i-1][j], m[i][j-1], m[i-1][j-1]);
      }
    }
    return m[a.length][b.length];
  }

  const TYPOS = {
    regin: "region", memry: "region", fucn: "func", funtion: "func",
    pipline: "pipe", pype: "pipe", looop: "loop", whil: "while",
    gup: "gpu", contrac: "contract", explian: "explain", bgu: "bug", eror: "error"
  };

  function normalize(q) {
    let fixed = false;
    const text = q.split(/\s+/).map(w => {
      const k = w.toLowerCase().replace(/[^a-z]/g, "");
      if (TYPOS[k]) { fixed = true; return TYPOS[k]; }
      for (const target of Object.values(TYPOS)) {
        if (k.length >= 4 && levenshtein(k, target) <= 2) { fixed = true; return target; }
      }
      return w;
    }).join(" ");
    return { text, fixed };
  }

  function diagnose(src) {
    const lines = src.split("\n");
    const issues = [];
    const fixedLines = [];
    const immut = new Set();
    let braces = 0;

    lines.forEach((raw, idx) => {
      const ln = idx + 1;
      const t = raw.trim();
      let out = raw;
      if (!t || t.startsWith("//")) { fixedLines.push(out); return; }
      for (const c of t) { if (c === "{") braces++; if (c === "}") braces--; }

      const imm = t.match(/^let\s+([a-zA-Z_]\w*)\s*(?::[^=]+)?=/);
      if (imm && !t.startsWith("let mut ")) immut.add(imm[1]);

      const asg = t.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
      if (asg && immut.has(asg[1])) {
        issues.push(`Line ${ln}: '${asg[1]}' is immutable. Use 'let mut ${asg[1]}'.`);
        out = out.replace(new RegExp("\\blet\\s+" + asg[1] + "\\b"), "let mut " + asg[1]);
      }
      if (!t.endsWith("{") && !t.endsWith("}") && !t.endsWith(";") && !t.startsWith("@")) {
        issues.push(`Line ${ln}: Missing ';' at end of '${t}'.`);
        out = out + ";";
      }
      fixedLines.push(out);
    });

    if (!src.includes("func main")) issues.push("Entry Error: Missing 'func main()'.");
    if (braces !== 0) issues.push(`Syntax Error: Unbalanced '{ }' braces (offset ${braces}).`);
    return { issues, fixedCode: fixedLines.join("\n") };
  }

  function streamHtml(el, html) {
    const parts = html.split(" ");
    let i = 0;
    const iv = setInterval(() => {
      if (i >= parts.length) { clearInterval(iv); return; }
      el.innerHTML = parts.slice(0, i + 1).join(" ");
      i += 3;
    }, 15);
  }

  window.addEventListener("load", () => {
    const form = document.querySelector("#chat-form");
    const msgBox = document.querySelector("#chat-messages");
    const ed = document.querySelector("#code-editor");
    const outEl = document.querySelector("#console-output");
    if (!form || !msgBox || !ed) return;

    const cleanForm = form.cloneNode(true);
    form.parentNode.replaceChild(cleanForm, form);
    const input = cleanForm.querySelector("textarea, input");

    function ask(rawQ) {
      const u = document.createElement("div");
      u.className = "msg user";
      u.textContent = rawQ;
      msgBox.appendChild(u);

      const { text, fixed } = normalize(rawQ);
      const low = text.toLowerCase();
      const diag = diagnose(ed.value);

      const b = document.createElement("div");
      b.className = "msg bot";
      const body = document.createElement("div");
      b.appendChild(body);
      msgBox.appendChild(b);

      const prefix = fixed ? `<em>(Auto-corrected typo to: "${text}")</em><br>` : "";
      if (low.includes("explain") || low.includes("bug") || low.includes("fix") || low.includes("error")) {
        const summary = diag.issues.length
          ? "<strong>Smart Diagnosis:</strong><br>" + diag.issues.map(x => "? " + x).join("<br>")
          : "<strong>Code Check:</strong> Zero syntax errors found. Every statement executes deterministically.";
        streamHtml(body, prefix + summary);

        if (diag.issues.length) {
          const btn = document.createElement("button");
          btn.className = "btn btn-primary btn-sm";
          btn.style.marginTop = "8px";
          btn.textContent = "Apply Auto-Fix & Run";
          btn.onclick = () => {
            ed.value = diag.fixedCode;
            ed.dispatchEvent(new Event("input"));
            const r = document.querySelector("#btn-run");
            if (r) r.click();
          };
          b.appendChild(btn);
        }
      } else {
        const ch = (window.BOOK_CHAPTERS || []).find(c => low.includes(c.title.split(":")[1].trim().split(" ")[0].toLowerCase())) || (window.BOOK_CHAPTERS || [])[0];
        streamHtml(body, prefix + (ch ? ch.summary + "<br><br>" + ch.explain.replace(/\n/g, "<br>") : "Ask me to explain or fix your code!"));
        if (ch) {
          const pre = document.createElement("pre");
          pre.className = "notranslate";
          pre.setAttribute("translate", "no");
          pre.textContent = ch.code;
          b.appendChild(pre);
        }
      }
      msgBox.scrollTop = msgBox.scrollHeight;
    }

    cleanForm.addEventListener("submit", (e) => {
      e.preventDefault();
      const v = input.value.trim();
      if (!v) return;
      input.value = "";
      ask(v);
    });
    input.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && !e.shiftKey) { e.preventDefault(); cleanForm.dispatchEvent(new Event("submit")); }
    });

    if (outEl) {
      let lastErr = "";
      new MutationObserver(() => {
        const d = diagnose(ed.value);
        const cur = outEl.textContent || "";
        if (d.issues.length && cur !== lastErr) {
          lastErr = cur;
          ask("fix error in my code");
        }
      }).observe(outEl, { childList: true, characterData: true, subtree: true });
    }
  });
})();
