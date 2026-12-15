const vscode = require('vscode');

function activate(context) {
  const diagCol = vscode.languages.createDiagnosticCollection('arrowlang');
  context.subscriptions.push(diagCol);

  function validateDoc(doc) {
    if (doc.languageId !== 'arrowlang') return;
    const diags = [];
    const lines = doc.getText().split(/\r?\n/);
    lines.forEach((line, idx) => {
      const clean = line.replace(/\/\/.*$/, '').trim();
      if (!clean) return;
      if (!clean.endsWith('{') && !clean.endsWith('}') && !clean.endsWith(';') && !clean.startsWith('@')) {
        const range = new vscode.Range(idx, 0, idx, line.length);
        diags.push(new vscode.Diagnostic(range, "Expected ';' at end of statement (Arrow Engine)", vscode.DiagnosticSeverity.Error));
      }
    });
    diagCol.set(doc.uri, diags);
  }

  context.subscriptions.push(vscode.workspace.onDidChangeTextDocument(e => validateDoc(e.document)));
  context.subscriptions.push(vscode.workspace.onDidOpenTextDocument(validateDoc));
  vscode.workspace.textDocuments.forEach(validateDoc);

  context.subscriptions.push(vscode.languages.registerHoverProvider('arrowlang', {
    provideHover(doc, pos) {
      const word = doc.getText(doc.getWordRangeAtPosition(pos));
      const docs = {
        func: "**func name(args) -> ReturnType**\n\nDefines a statically typed ArrowLang function compiled natively by the unified Arrow Engine.",
        region: "**region arena_name { ... }**\n\nLexical Memory Region: O(1) bump-pointer arena reclaimed deterministically at block exit with zero GC pauses.",
        let: "**let name = value;**\n\nDeclares an immutable variable (locked by default for memory safety). Use `let mut` to allow updates.",
        mut: "**mut**\n\nMarks a variable binding as mutable so its value can be updated inside loops or blocks.",
        while: "**while condition { ... }**\n\nRepeats the loop body while the condition evaluates to `true`.",
        if: "**if condition { ... } else { ... }**\n\nConditional branch evaluated natively with zero overhead.",
        swar_dot: "**swar_dot(a, b) -> i32**\n\n64-Trit SWAR Dot Product: Computes 64 balanced ternary weights in 3 CPU cycles using hardware POPCNT.",
        tmac_lut4: "**tmac_lut4**\n\nT-MAC 81-Entry LUT GEMM: Multiplier-free 1.58-bit ternary neural inference kernel."
      };
      if (docs[word]) return new vscode.Hover(new vscode.MarkdownString(docs[word]));
    }
  }));

  context.subscriptions.push(vscode.languages.registerCompletionItemProvider('arrowlang', {
    provideCompletionItems() {
      return ['func', 'let', 'mut', 'region', 'if', 'else', 'while', 'return', 'println!', 'swar_dot', 'tmac_lut4', 'vec_fused_map_filter_sum']
        .map(k => new vscode.CompletionItem(k, vscode.CompletionItemKind.Keyword));
    }
  }));
}
function deactivate() {}
module.exports = { activate, deactivate };
