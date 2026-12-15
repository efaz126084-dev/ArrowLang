const vscode = require('vscode');

function activate(context) {
  const diagCol = vscode.languages.createDiagnosticCollection('arrowlang');
  context.subscriptions.push(diagCol);

  function validateDoc(doc) {
    if (doc.languageId !== 'arrowlang') return;
    const diags = [];
    const lines = doc.getText().split(/\r?\n/);
    const immutVars = new Map();

    lines.forEach((line, idx) => {
      const clean = line.replace(/\/\/.*$/, '').trim();
      if (!clean) return;

      const letMatch = clean.match(/^let\s+(mut\s+)?([a-zA-Z_]\w*)/);
      if (letMatch && !letMatch[1]) immutVars.set(letMatch[2], idx);

      const assignMatch = clean.match(/^([a-zA-Z_]\w*)\s*=[^=]/);
      if (assignMatch && immutVars.has(assignMatch[1])) {
        const v = assignMatch[1];
        const declLine = immutVars.get(v);
        const range = new vscode.Range(idx, 0, idx, line.length);
        const d = new vscode.Diagnostic(range, `Cannot assign twice to immutable variable '${v}' (help: make line ${declLine + 1} 'let mut ${v}')`, vscode.DiagnosticSeverity.Error);
        d.code = `make_mut:${declLine}:${v}`;
        diags.push(d);
      }

      if (!clean.endsWith('{') && !clean.endsWith('}') && !clean.endsWith(';') && !clean.startsWith('@')) {
        const range = new vscode.Range(idx, 0, idx, line.length);
        const d = new vscode.Diagnostic(range, "Expected ';' at end of statement (help: add semicolon ';')", vscode.DiagnosticSeverity.Error);
        d.code = 'add_semi';
        diags.push(d);
      }
    });
    diagCol.set(doc.uri, diags);
  }

  context.subscriptions.push(vscode.workspace.onDidChangeTextDocument(e => validateDoc(e.document)));
  context.subscriptions.push(vscode.workspace.onDidOpenTextDocument(validateDoc));
  vscode.workspace.textDocuments.forEach(validateDoc);

  // Quick Fix (Lightbulb ?? / Ctrl+.) Action Provider
  context.subscriptions.push(vscode.languages.registerCodeActionsProvider('arrowlang', {
    provideCodeActions(doc, range, ctx) {
      const actions = [];
      for (const diag of ctx.diagnostics) {
        if (diag.code === 'add_semi') {
          const fix = new vscode.CodeAction("Add missing semicolon ';'", vscode.CodeActionKind.QuickFix);
          fix.edit = new vscode.WorkspaceEdit();
          const line = doc.lineAt(diag.range.start.line);
          fix.edit.insert(doc.uri, line.range.end, ';');
          fix.diagnostics = [diag];
          fix.isPreferred = true;
          actions.push(fix);
        } else if (typeof diag.code === 'string' && diag.code.startsWith('make_mut:')) {
          const [, declLineStr, varName] = diag.code.split(':');
          const declLine = parseInt(declLineStr, 10);
          const fix = new vscode.CodeAction(`Change 'let ${varName}' to 'let mut ${varName}'`, vscode.CodeActionKind.QuickFix);
          fix.edit = new vscode.WorkspaceEdit();
          const targetText = doc.lineAt(declLine).text;
          const newText = targetText.replace(new RegExp(`\\blet\\s+${varName}\\b`), `let mut ${varName}`);
          fix.edit.replace(doc.uri, doc.lineAt(declLine).range, newText);
          fix.diagnostics = [diag];
          fix.isPreferred = true;
          actions.push(fix);
        }
      }
      return actions;
    }
  }));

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
