(function () {
  function mountQuiz() {
    const pane = document.getElementById("pane-quiz");
    if (!pane || document.getElementById("byok-quiz-bar")) return;

    const container = pane.querySelector("#quiz-container, .quiz-wrapper") || pane;
    if (window.createByokKeyBar) {
      const keyBar = window.createByokKeyBar("quiz-byok-bar", () => {
        const st = document.getElementById("byok-quiz-status");
        if (st) st.textContent = "API key saved! Click 'Generate Fresh AI Quiz' below.";
      });
      container.insertBefore(keyBar, container.children[1] || container.firstChild);
    }

    const bar = document.createElement("div");
    bar.id = "byok-quiz-bar";
    bar.style.cssText = "padding:14px; margin-bottom:16px; border:1px solid var(--border,#30363d); border-radius:8px; background:var(--surface,#161b22); display:flex; flex-wrap:wrap; gap:10px; align-items:center;";
    bar.innerHTML = `
      <strong style="font-size:14px;">AI Quiz Generator (BYOK):</strong>
      <select id="byok-quiz-topic" style="padding:7px 10px; border-radius:6px; border:1px solid var(--border,#30363d); background:var(--bg,#0d1117); color:var(--text,#f0f6fc); font-size:13px;">
        <option value="All ArrowLang Concepts">All 16 Chapters (Mixed)</option>
      </select>
      <button id="btn-gen-byok-quiz" type="button" class="btn primary" style="padding:7px 14px; font-size:13px;">Generate Fresh AI Quiz (5 MCQs)</button>
      <span id="byok-quiz-status" style="font-size:13px; color:var(--muted,#8b949e);">Enter your API key above to generate dynamic AI questions</span>
    `;

    const sel = bar.querySelector("#byok-quiz-topic");
    (window.BOOK_CHAPTERS || []).forEach(c => {
      const opt = document.createElement("option");
      opt.value = c.title;
      opt.textContent = c.title;
      sel.appendChild(opt);
    });

    const keyBarEl = document.getElementById("quiz-byok-bar");
    if (keyBarEl) keyBarEl.insertAdjacentElement("afterend", bar);
    else container.insertBefore(bar, container.firstChild);

    bar.querySelector("#btn-gen-byok-quiz").onclick = async () => {
      const status = document.getElementById("byok-quiz-status");
      const topic = sel.value;
      status.textContent = "Generating 5 fresh questions with AI...";

      const prompt = `Generate exactly 5 multiple-choice questions about ArrowLang topic: "${topic}". Return ONLY a valid JSON array (no markdown) where each object has: {"q": "question", "options": ["A", "B", "C", "D"], "answer": 0, "explanation": "clear explanation"}`;
      try {
        const raw = await window.callArrowBYOK(prompt);
        const m = raw.match(/\[[\s\S]*\]/);
        const questions = JSON.parse(m ? m[0] : raw);
        let host = document.getElementById("byok-quiz-host");
        if (!host) {
          host = document.createElement("div");
          host.id = "byok-quiz-host";
          bar.insertAdjacentElement("afterend", host);
        }
        host.innerHTML = "";
        questions.forEach((item, idx) => {
          const card = document.createElement("div");
          card.className = "quiz-card";
          card.style.cssText = "padding:16px; margin-bottom:14px; border:1px solid var(--border); border-radius:8px;";
          card.innerHTML = `<h4 style="margin-bottom:10px;">Q${idx + 1}. ${item.q}</h4>`;
          const fb = document.createElement("p");
          fb.style.cssText = "margin-top:10px; font-size:14px; display:none;";
          item.options.forEach((optText, oIdx) => {
            const b = document.createElement("button");
            b.type = "button";
            b.className = "btn secondary";
            b.style.cssText = "display:block; width:100%; text-align:left; margin-bottom:6px; padding:8px 12px;";
            b.textContent = optText;
            b.onclick = () => {
              const ok = oIdx === item.answer;
              b.style.borderColor = ok ? "#22c55e" : "#ef4444";
              b.style.background = ok ? "rgba(34,197,94,0.15)" : "rgba(239,68,68,0.15)";
              fb.style.display = "block";
              fb.innerHTML = `<strong>${ok ? "Correct!" : "Incorrect."}</strong> ${item.explanation}`;
            };
            card.appendChild(b);
          });
          card.appendChild(fb);
          host.appendChild(card);
        });
        status.textContent = `Generated ${questions.length} fresh questions on ${topic}!`;
      } catch (err) {
        status.innerHTML = `<strong style="color:#ef4444;">${err.message}</strong>`;
      }
    };
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mountQuiz);
  else mountQuiz();
})();
