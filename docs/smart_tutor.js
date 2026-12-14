(function () {
  const SYS = "You are an expert ArrowLang programming tutor. ArrowLang is a compiled systems & AI language with zero GC. Syntax: func main() { ... }, let x = 10; (immutable), let mut y = 20; (mutable), pipes: 10 |> double(), regions: region r { ... }, @contract(cond), @gpu, @autodiff, println!(\"Val = {x}\");. Reply naturally in English or Bengali with project-focused explanations and valid ArrowLang code.";

  window.callArrowBYOK = async function(userPrompt) {
    const prov = localStorage.getItem("arrow_byok_provider") || "gemini";
    const key = (localStorage.getItem("arrow_byok_key") || "").trim();
    if (!key) throw new Error("Please paste your API key and click Save Key first.");

    if (prov === "gemini") {
      const endpoint = "https://https://googleapis.com" + encodeURIComponent(key);
      const r = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ contents: [{ parts: [{ text: userPrompt }] }] })
      });
      const d = await r.json();
      if (d.error) throw new Error(d.error.message);
      return d.candidates?.[0]?.content?.parts?.[0]?.text || "";
    } else {
      const endpoint = prov === "groq"
        ? "https://https://groq.com"
        : "https://openrouter.ai/api/v1/chat/completions";
      const model = prov === "groq" ? "llama-3.3-70b-versatile" : "qwen/qwen3-coder:free";
      const r = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json", "Authorization": "Bearer " + key },
        body: JSON.stringify({ model: model, messages: [{ role: "user", content: userPrompt }] })
      });
      const d = await r.json();
      if (d.error) throw new Error(d.error.message);
      return d.choices?.[0]?.message?.content || "";
    }
  };

  window.createByokKeyBar = function(barId, onSavedText) {
    const bar = document.createElement("div");
    bar.id = barId;
    bar.style.cssText = "padding:10px 14px; margin-bottom:10px; border:1px solid var(--border,#30363d); border-radius:8px; background:var(--surface,#161b22); display:flex; flex-wrap:wrap; gap:8px; align-items:center;";
    bar.innerHTML = `
      <select class="byok-prov-sel" style="padding:6px 8px; border-radius:6px; border:1px solid var(--border,#30363d); background:var(--bg,#0d1117); color:var(--text,#f0f6fc); font-size:12px;">
        <option value="gemini">Google Gemini (Free Key)</option>
        <option value="groq">Groq Llama-3.3 (Free Key)</option>
        <option value="openrouter">OpenRouter (Free Key)</option>
      </select>
      <input class="byok-key-inp" type="password" placeholder="Paste Gemini / Groq / OpenRouter API key..." style="flex:1; min-width:180px; padding:6px 10px; border-radius:6px; border:1px solid var(--border,#30363d); background:var(--bg,#0d1117); color:var(--text,#f0f6fc); font-size:12px;" />
      <button class="byok-save-btn btn primary" type="button" style="padding:6px 14px; font-size:12px;">Save Key</button>
    `;
    const sel = bar.querySelector(".byok-prov-sel");
    const inp = bar.querySelector(".byok-key-inp");
    sel.value = localStorage.getItem("arrow_byok_provider") || "gemini";
    inp.value = localStorage.getItem("arrow_byok_key") || "";

    bar.querySelector(".byok-save-btn").onclick = () => {
      localStorage.setItem("arrow_byok_provider", sel.value);
      localStorage.setItem("arrow_byok_key", inp.value.trim());
      document.querySelectorAll(".byok-prov-sel").forEach(s => s.value = sel.value);
      document.querySelectorAll(".byok-key-inp").forEach(i => i.value = inp.value.trim());
      if (onSavedText) onSavedText();
    };
    return bar;
  };

  function mountTutor() {
    const pane = document.getElementById("pane-tutor");
    const box = document.getElementById("tutor-chat");
    if (!pane || !box || document.getElementById("tutor-byok-bar")) return;

    const bar = window.createByokKeyBar("tutor-byok-bar", () => {
      addBot("<strong>API Key saved in your browser!</strong> Ask any question or request custom ArrowLang code below.");
    });
    pane.insertBefore(bar, pane.children[1] || box);
    box.innerHTML = '<div class="chat-message bot"><p><strong>Live BYOK AI Tutor Ready</strong><br>Paste your free <strong>Google Gemini</strong>, <strong>Groq</strong>, or <strong>OpenRouter</strong> API key in the bar above and click <strong>Save Key</strong> to chat with a real AI.</p></div>';
  }

  function addBot(html, code) {
    const box = document.getElementById("tutor-chat");
    const ed = document.querySelector("#code-editor, textarea:not(#pane-tutor textarea)");
    if (!box) return;
    const b = document.createElement("div");
    b.className = "chat-message bot";
    b.innerHTML = `<p>${html}</p>`;
    if (code) {
      const pre = document.createElement("pre");
      pre.className = "notranslate";
      pre.setAttribute("translate", "no");
      pre.textContent = code;
      b.appendChild(pre);
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn primary";
      btn.style.marginTop = "6px";
      btn.textContent = "Load & Run in Playground";
      btn.onclick = () => {
        if (ed) { ed.value = code; ed.dispatchEvent(new Event("input")); }
        const tab = document.querySelector("[data-tab='playground']");
        if (tab) tab.click();
        const run = document.querySelector("#btn-run, #run-btn");
        if (run) run.click();
      };
      b.appendChild(btn);
    }
    box.appendChild(b);
    box.scrollTop = box.scrollHeight;
  }

  async function send(override) {
    const pane = document.getElementById("pane-tutor");
    const box = document.getElementById("tutor-chat");
    const ed = document.querySelector("#code-editor, textarea:not(#pane-tutor textarea)");
    if (!pane || !box) return;
    const inp = pane.querySelector("textarea, input[type='text']:not(.byok-key-inp)");
    if (!inp) return;
    const q = (override !== undefined ? override : inp.value).trim();
    if (!q) return;
    inp.value = "";

    const u = document.createElement("div");
    u.className = "chat-message user";
    u.innerHTML = "<p></p>";
    u.querySelector("p").textContent = q;
    box.appendChild(u);

    const wait = document.createElement("div");
    wait.className = "chat-message bot";
    wait.innerHTML = "<p><em>Thinking...</em></p>";
    box.appendChild(wait);
    box.scrollTop = box.scrollHeight;

    const ctx = ed && ed.value.trim() ? "\n\nEditor code:\n```arrowlang\n" + ed.value + "\n```" : "";
    try {
      const reply = await window.callArrowBYOK(SYS + ctx + "\n\nUser question: " + q);
      wait.remove();
      const cm = reply.match(/```(?:arrowlang|arrow|rust)?\n([\s\(\S\)]*?)```/);
      const code = cm ? cm[1].trim() : null;
      const clean = reply.replace(/```[\s\(\S\)]*?```/g, "")
        .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
        .replace(/`([^`]+)`/g, '<code class="notranslate" translate="no">$1</code>')
        .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
        .replace(/\n/g, "<br>");
      addBot(clean, code);
    } catch (err) {
      wait.remove();
      addBot(`<strong>Notice:</strong> ${err.message}`);
    }
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mountTutor);
  else mountTutor();

  document.addEventListener("click", (e) => {
    const btn = e.target.closest("#pane-tutor button");
    if (!btn || btn.classList.contains("byok-save-btn")) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    send(btn.classList.contains("chip") || btn.dataset.prompt || btn.dataset.q ? (btn.dataset.prompt || btn.dataset.q || btn.textContent) : undefined);
  }, true);

  document.addEventListener("keydown", (e) => {
    if (e.target.closest("#pane-tutor") && !e.target.classList.contains("byok-key-inp") && e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      e.stopImmediatePropagation();
      send();
    }
  }, true);
})();
