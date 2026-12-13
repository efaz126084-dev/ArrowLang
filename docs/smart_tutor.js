(function () {
  function findAssistantEls() {
    const view = document.querySelector("#tab-assistant, #view-assistant, .assistant-pane") || document;
    const input = view.querySelector("#tutor-input, #chat-input, #assistant-input, textarea, input[type='text']");
    const box = view.querySelector("#tutor-messages, #chat-messages, .chat-messages, .messages");
    const ed = document.querySelector("#code-editor, #playground-editor, .code-textarea");
    return { view, input, box, ed };
  }

  function replyFor(q, edCode) {
    const low = q.toLowerCase();
    const isBn = /[\u0980-\u09FF]/.test(q);
    if (low.includes("game") || low.includes("???")) {
      return {
        html: isBn
          ? "<strong>??????! ???? ???? Number Guessing Game ???? ??? ????? ???:</strong><br>?????? ??? ??? <code>my_guess</code> ???? ?????!"
          : "<strong>Here is a playable Number Guessing Game in ArrowLang!</strong><br>Click <strong>Load &amp; Run</strong> and change <code>my_guess</code> to play:",
        code: "func check(guess: i64, secret: i64) -> str {\n    if guess == secret { return \"You Win!\"; }\n    if guess < secret { return \"Too low!\"; }\n    return \"Too high!\";\n}\nfunc main() {\n    let secret = 7;\n    let mut my_guess = 5;\n    println!(\"Guess 1: {}\", check(my_guess, secret));\n    my_guess = 7;\n    println!(\"Guess 2: {}\", check(my_guess, secret));\n}"
      };
    }
    if (low.includes("explain") || low.includes("bug") || low.includes("fix") || low.includes("?????")) {
      const lines = (edCode || "").split("\n").map(l => l.trim()).filter(l => l && !l.startsWith("//"));
      const steps = lines.length ? lines.map((l, i) => `<strong>Line ${i+1}:</strong> <code>${l}</code>`).join("<br>") : "Open the Playground to inspect code.";
      return { html: "<strong>Step-by-step explanation:</strong><br>" + steps, code: edCode };
    }
    if (low.includes("loop") || low.includes("while") || low.includes("???")) {
      return {
        html: "<strong>How Loops Work:</strong><br>A <code>while</code> loop repeats code until its condition becomes false.",
        code: "func main() {\n    let mut i = 1;\n    while i <= 5 {\n        println!(\"Count: {i}\");\n        i = i + 1;\n    }\n}"
      };
    }
    if (low.includes("pipe") || low.includes("|>") || low.includes("????")) {
      return {
        html: "<strong>Pipe Operator (<code>|&gt;</code>):</strong><br>Passes the left value directly into the next function.",
        code: "func double(x: i64) -> i64 { return x * 2; }\nfunc main() {\n    println!(\"Result = {}\", 12 |> double());\n}"
      };
    }
    if (low.includes("region") || low.includes("memory") || low.includes("??????")) {
      return {
        html: "<strong>Lexical Regions:</strong><br>Automatically frees temporary memory at the closing brace <code>}</code>.",
        code: "func main() {\n    region box {\n        let nums = vec_range(1, 5);\n        println!(\"Items: {nums}\");\n    }\n}"
      };
    }
    return {
      html: isBn
        ? "<strong>??????! ??? ????? ArrowLang ???????</strong><br>??????? ????: <em>'Make a game'</em>, <em>'Explain current code'</em>, ?? <em>'How do loops work?'</em>"
        : `<strong>Answer for "${q}":</strong><br>ArrowLang starts at <code>func main()</code> and prints with <code>println!</code>. Try running this example:`,
      code: "func main() {\n    let name = \"ArrowLang\";\n    println!(\"Hello, {name}!\");\n}"
    };
  }

  function sendMessage(overrideText) {
    const { input, box, ed } = findAssistantEls();
    if (!input || !box) return;
    const q = (overrideText !== undefined ? overrideText : input.value).trim();
    if (!q) return;
    input.value = "";

    const u = document.createElement("div");
    u.className = "msg user";
    u.textContent = q;
    box.appendChild(u);

    const res = replyFor(q, ed ? ed.value : "");
    const b = document.createElement("div");
    b.className = "msg bot";
    b.innerHTML = res.html;

    if (res.code) {
      const pre = document.createElement("pre");
      pre.className = "notranslate";
      pre.setAttribute("translate", "no");
      pre.textContent = res.code;
      b.appendChild(pre);

      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn btn-primary btn-sm";
      btn.style.marginTop = "6px";
      btn.textContent = "Load & Run in Playground";
      btn.onclick = () => {
        if (ed) { ed.value = res.code; ed.dispatchEvent(new Event("input")); }
        const tab = document.querySelector("[data-tab='playground'], [data-view='playground']");
        if (tab) tab.click();
        const run = document.querySelector("#btn-run, #run-btn");
        if (run) run.click();
      };
      b.appendChild(btn);
    }
    box.appendChild(b);
    box.scrollTop = box.scrollHeight;
  }

  document.addEventListener("click", (e) => {
    const btn = e.target.closest("button");
    if (!btn) return;
    const inAssistant = btn.closest("#tab-assistant, #view-assistant, .assistant-pane");
    if (!inAssistant) return;

    if (btn.classList.contains("chip") || btn.dataset.prompt || btn.dataset.q) {
      e.preventDefault();
      sendMessage(btn.dataset.prompt || btn.dataset.q || btn.textContent);
    } else if (/send|submit|ask/i.test(btn.textContent) || btn.type === "submit") {
      e.preventDefault();
      sendMessage();
    }
  }, true);

  document.addEventListener("keydown", (e) => {
    const inAssistant = e.target.closest("#tab-assistant, #view-assistant, .assistant-pane");
    if (inAssistant && e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      sendMessage();
    }
  }, true);
})();
