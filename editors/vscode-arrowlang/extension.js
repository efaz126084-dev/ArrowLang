const vscode = require('vscode');
const cp = require('child_process');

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
        region: "**Lexical Memory Region**: O(1) bump-pointer arena reclaimed deterministically at block exit with zero GC pauses.",
        func: "**Function Declaration**: Compiled natively by the unified Arrow Engine (Cranelift + 64-Trit SWAR SIMD).",
        swar_dot: "**64-Trit SWAR Dot Product**: Computes 64 balanced ternary weights in 3 CPU cycles using hardware POPCNT.",
        tmac_lut4: "**T-MAC 81-Entry LUT GEMM**: Multiplier-free 1.58-bit ternary neural inference kernel."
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
