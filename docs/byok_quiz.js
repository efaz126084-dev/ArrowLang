(function () {
  function injectByokQuizUI() {
    const pane = document.getElementById("pane-quiz");
    if (!pane || document.getElementById("byok-quiz-bar")) return;

    const bar = document.createElement("div");
    bar.id = "byok-quiz-bar";
    bar.style.cssText = "padding:14px; margin-bottom:16px; border:1px solid var(--border, #30363d); border-radius:8px; background:var(--surface, #161b22); display:flex; flex-wrap:wrap; gap:10px; align-items:center;";
    bar.innerHTML = `
      <strong style="font-size:14px;">AI Quiz Generator (BYOK):</strong>
      <select id="byok-quiz-topic" style="padding:7px 10px; border-radius:6px; border:1px solid var(--border, #30363d); background:var(--bg, #0d1117); color:var(--text, #f0f6fc); font-size:13px;">
        <option value="All ArrowLang Concepts">All 16 Chapters (Mixed)</option>
      </select>
      <button id="btn-gen-byok-quiz" type="button" class="btn primary" style="padding:7px 14px; font-size:13px;">Generate Fresh AI Quiz (5 MCQs)</button>
      <span id="byok-quiz-status" style="font-size:13px; color:var(--muted, #8b949e);">Uses your saved Gemini / Groq / OpenRouter key</span>
    `;

    const sel = bar.querySelector("#byok-quiz-topic");
    (window.BOOK_CHAPTERS || []).forEach(c => {
      const opt = document.createElement("option");
      opt.value = c.title;
      opt.textContent = c.title;
      sel.appendChild(opt);
    });

    const container = pane.querySelector("#quiz-container, .quiz-wrapper") || pane;
    container.insertBefore(bar, container.children[1] || container.firstChild);

    bar.querySelector("#btn-gen-byok-quiz").onclick = async () => {
      const provider = localStorage.getItem("arrow_byok_provider") || "gemini";
      const apiKey = (localStorage.getItem("arrow_byok_key") || "").trim();
      const status = document.getElementById("byok-quiz-status");
      const topic = sel.value;

      if (!apiKey) {
        status.innerHTML = "<strong style='color:#ef4444;'>Please save your API key in the Assistant tab first!</strong>";
        return;
      }

      status.textContent = "Generating 5 fresh questions with AI...";
      const prompt = `Generate exactly 5 multiple-choice questions about ArrowLang topic: "${topic}".
Return ONLY a valid JSON array (no markdown fences) where each item has:
{"q": "question text", "options": ["A", "B", "C", "D"], "answer": 0, "explanation": "clear beginner-friendly explanation"}`;

      try {
        let raw = "";
        if (provider === "gemini") {
          const r = await fetch(`https://googleapis.com{encodeURIComponent(apiKey)}`, {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ contents: [{ parts: [{ text: prompt }] }] })
          });
          const d = await r.json();
          if (d.error) throw new Error(d.error.message);
          raw = d.candidates?.[0]?.content?.parts?.[0]?.text || "[]";
        } else {
          const url = provider === "groq" ? "https://groq.com" : "https://openrouter.ai";
          const model = provider === "groq" ? "openai/gpt-oss-120b" : "qwen/qwen3-coder:free";
          const r = await fetch(url, {
            method: "POST",
            headers: { "Content-Type": "application/json", "Authorization": `Bearer ${apiKey}` },
            body: JSON.stringify({ model, messages: [{ role: "user", content: prompt }] })
          });
          const d = await r.json();
          if (d.error) throw new Error(d.error.message);
          raw = d.choices?.[0]?.message?.content || "[]";
        }

        const jsonMatch = raw.match(/\[[\s\S]*\]/);
        const questions = JSON.parse(jsonMatch ? jsonMatch[0] : raw);
        renderDynamicQuiz(questions, container, bar);
        status.textContent = `Generated ${questions.length} fresh questions on ${topic}!`;
      } catch (err) {
        status.innerHTML = `<strong style='color:#ef4444;'>Error: ${err.message}</strong>`;
      }
    };
  }

  function renderDynamicQuiz(questions, container, bar) {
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
      const feedback = document.createElement("p");
      feedback.style.cssText = "margin-top:10px; font-size:14px; display:none;";

      item.options.forEach((optText, oIdx) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "btn secondary";
        btn.style.cssText = "display:block; width:100%; text-align:left; margin-bottom:6px; padding:8px 12px;";
        btn.textContent = optText;
        btn.onclick = () => {
          const isRight = oIdx === item.answer;
          btn.style.borderColor = isRight ? "#22c55e" : "#ef4444";
          btn.style.background = isRight ? "rgba(34,197,94,0.15)" : "rgba(239,68,68,0.15)";
          feedback.style.display = "block";
          feedback.innerHTML = `<strong>${isRight ? "Correct!" : "Incorrect."}</strong> ${item.explanation}`;
        };
        card.appendChild(btn);
      });
      card.appendChild(feedback);
      host.appendChild(card);
    });
  }

  window.addEventListener("load", injectByokQuizUI);
})();
