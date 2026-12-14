(function () {
  localStorage.removeItem("arrow_theme");
  document.documentElement.removeAttribute("data-theme");

  document.addEventListener("click", (e) => {
    if (e.target.closest("#btn-download-cli")) {
      const repo = "https://github" + ".com/efaz126084-dev/ArrowLang.git";
      const ps1 = "# ArrowLang CLI Installer (Run in PowerShell: powershell -ExecutionPolicy Bypass -File .\\install-arrowlang.ps1)\nWrite-Host 'Cloning ArrowLang...'\ngit clone " + repo + "\nSet-Location ArrowLang\ncargo build --release --bin arrow\nWrite-Host 'Done! Run: .\\target\\release\\arrow.exe run hello.arw'\n";
      const blob = new Blob([ps1], { type: "text/plain;charset=utf-8" });
      const a = document.createElement("a");
      a.href = URL.createObjectURL(blob);
      a.download = "install-arrowlang.ps1";
      a.click();
      URL.revokeObjectURL(a.href);
    }
  });

  const SYS = "You are an expert ArrowLang programming tutor. Reply naturally in English or Bengali with clear project-focused explanations and valid ArrowLang code (func main(), let, let mut, |>, region, println!).";

  window.callArrowBYOK = async function(userPrompt) {
    const prov = localStorage.getItem("arrow_byok_provider") || "gemini";
    const key = (localStorage.getItem("arrow_byok_key") || "").trim();
    if (!key) throw new Error("Please paste your API key and click Save Key first.");

    if (prov === "gemini") {
      const url = atob("aHR0cHM6Ly9nb29nbGVhcGlzLmNvbQ==") + encodeURIComponent(key);
      const r = await fetch(url, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ contents: [{ parts: [{ text: userPrompt }] }] }) });
      const d = await r.json();
      if (d.error) throw new Error(d.error.message);
      return d.candidates?.[0]?.content?.parts?.[0]?.text || "";
    }
    const url = prov === "groq" ? atob("aHR0cHM6Ly9hcGkuZ3JvcS5jb20vb3BlbmFpL3YxL2NoYXQvY29tcGxldGlvbnM=") : atob("aHR0cHM6Ly9vcGVucm91dGVyLmFpL2FwaS92MS9jaGF0L2NvbXBsZXRpb25z");
    const model = prov === "groq" ? "llama-3.3-70b-versatile" : "qwen/qwen3-coder:free";
    const r = await fetch(url, { method: "POST", headers: { "Content-Type": "application/json", "Authorization": "Bearer " + key }, body: JSON.stringify({ model, messages: [{ role: "user", content: userPrompt }] }) });
    const d = await r.json();
    if (d.error) throw new Error(d.error.message);
    return d.choices?.[0]?.message?.content || "";
  };

  window.createByokKeyBar = function(barId, onSaved) {
    const bar = document.createElement("div");
    bar.id = barId;
    bar.style.cssText = "padding:10px 14px; margin-bottom:10px; border:1px solid #30363d; border-radius:8px; background:#161b22; display:flex; flex-wrap:wrap; gap:8px; align-items:center;";
    bar.innerHTML = `<select class="byok-prov-sel" style="padding:6px 8px; border-radius:6px; border:1px solid #30363d; background:#0d1117; color:#f0f6fc; font-size:12px;"><option value="gemini">Google Gemini (Free Key)</option><option value="groq">Groq Llama-3.3 (Free Key)</option><option value="openrouter">OpenRouter (Free Key)</option></select><input class="byok-key-inp" type="password" placeholder="Paste API key..." style="flex:1; min-width:170px; padding:6px 10px; border-radius:6px; border:1px solid #30363d; background:#0d1117; color:#f0f6fc; font-size:12px;" /><button class="byok-save-btn btn primary" type="button" style="padding:6px 14px; font-size:12px;">Save Key</button><button class="byok-clear-btn btn secondary" type="button" style="padding:6px 10px; font-size:12px;">Clear</button>`;
    const sel = bar.querySelector(".byok-prov-sel");
    const inp = bar.querySelector(".byok-key-inp");
    sel.value = localStorage.getItem("arrow_byok_provider") || "gemini";
    inp.value = localStorage.getItem("arrow_byok_key") || "";
    bar.querySelector(".byok-save-btn").onclick = () => {
      localStorage.setItem("arrow_byok_provider", sel.value);
      localStorage.setItem("arrow_byok_key", inp.value.trim());
      document.querySelectorAll(".byok-prov-sel").forEach(s => s.value = sel.value);
      document.querySelectorAll(".byok-key-inp").forEach(i => i.value = inp.value.trim());
      if (onSaved) onSaved();
    };
    bar.querySelector(".byok-clear-btn").onclick = () => {
      localStorage.removeItem("arrow_byok_key");
      document.querySelectorAll(".byok-key-inp").forEach(i => i.value = "");
    };
    return bar;
  };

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
      const reply = await window.callArrowBYOK(SYS + ctx + "\n\nUser: " + q);
      wait.remove();
      const cm = reply.match(/```(?:arrowlang|arrow|rust)?\n([\s\(\S\)]*?)```/);
      const code = cm ? cm[1].trim() : null;
      const clean = reply.replace(/```[\s\(\S\)]*?```/g, "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/`([^`]+)`/g, '<code class="notranslate" translate="no">$1</code>').replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>").replace(/\n/g, "<br>");
      addBot(clean, code);
    } catch (err) {
      wait.remove();
      addBot(`<strong>Notice:</strong> ${err.message}`);
    }
  }

  function mount() {
    const pane = document.getElementById("pane-tutor");
    const box = document.getElementById("tutor-chat");
    if (!pane || !box || document.getElementById("tutor-byok-bar")) return;
    pane.insertBefore(window.createByokKeyBar("tutor-byok-bar", () => addBot("<strong>API Key saved!</strong> Ask any question below.")), pane.children[1] || box);
    box.innerHTML = '<div class="chat-message bot"><p><strong>Live BYOK AI Tutor Ready</strong><br>Paste your free <strong>Google Gemini</strong>, <strong>Groq</strong>, or <strong>OpenRouter</strong> API key above and click <strong>Save Key</strong>.</p></div>';
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", mount);
  else mount();

  document.addEventListener("click", (e) => {
    const btn = e.target.closest("#pane-tutor button");
    if (!btn || btn.classList.contains("byok-save-btn")) return;
    e.preventDefault(); e.stopImmediatePropagation();
    send(btn.classList.contains("chip") || btn.dataset.prompt || btn.dataset.q ? (btn.dataset.prompt || btn.dataset.q || btn.textContent) : undefined);
  }, true);

  document.addEventListener("keydown", (e) => {
    if (e.target.closest("#pane-tutor") && !e.target.classList.contains("byok-key-inp") && e.key === "Enter" && !e.shiftKey) {
      e.preventDefault(); e.stopImmediatePropagation(); send();
    }
  }, true);
})();
