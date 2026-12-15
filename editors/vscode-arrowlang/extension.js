const vscode = require('vscode');

function findSymbolRange(doc, word) {
  const lines = doc.getText().split(/\r?\n/);
  const rx = new RegExp(`\\b(?:func|let\\s+mut|let|region|struct|enum)\\s+(${word})\\b`);
  for (let i = 0; i < lines.length; i++) {
    const m = lines[i].match(rx);
    if (m) {
      const col = lines[i].indexOf(word, m.index);
      return new vscode.Range(i, col, i, col + word.length);
    }
  }
  return null;
}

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

  // Quick Fix (Lightbulb ?? / Ctrl+.)
  context.subscriptions.push(vscode.languages.registerCodeActionsProvider('arrowlang', {
    provideCodeActions(doc, range, ctx) {
      const actions = [];
      for (const diag of ctx.diagnostics) {
        if (diag.code === 'add_semi') {
          const fix = new vscode.CodeAction("Add missing semicolon ';'", vscode.CodeActionKind.QuickFix);
          fix.edit = new vscode.WorkspaceEdit();
          fix.edit.insert(doc.uri, doc.lineAt(diag.range.start.line).range.end, ';');
          fix.diagnostics = [diag];
          fix.isPreferred = true;
          actions.push(fix);
        } else if (typeof diag.code === 'string' && diag.code.startsWith('make_mut:')) {
          const [, declLineStr, varName] = diag.code.split(':');
          const declLine = parseInt(declLineStr, 10);
          const fix = new vscode.CodeAction(`Change 'let ${varName}' to 'let mut ${varName}'`, vscode.CodeActionKind.QuickFix);
          fix.edit = new vscode.WorkspaceEdit();
          const targetText = doc.lineAt(declLine).text;
          fix.edit.replace(doc.uri, doc.lineAt(declLine).range, targetText.replace(new RegExp(`\\blet\\s+${varName}\\b`), `let mut ${varName}`));
          fix.diagnostics = [diag];
          fix.isPreferred = true;
          actions.push(fix);
        }
      }
      return actions;
    }
  }));

  // Go-to-Definition (F12 / Ctrl+Click)
  context.subscriptions.push(vscode.languages.registerDefinitionProvider('arrowlang', {
    provideDefinition(doc, pos) {
      const range = doc.getWordRangeAtPosition(pos);
      if (!range) return null;
      const word = doc.getText(range);
      const defRange = findSymbolRange(doc, word);
      return defRange ? new vscode.Location(doc.uri, defRange) : null;
    }
  }));

  // Smart Symbol Rename (F2)
  context.subscriptions.push(vscode.languages.registerRenameProvider('arrowlang', {
    provideRenameEdits(doc, pos, newName) {
      const range = doc.getWordRangeAtPosition(pos);
      if (!range) return null;
      const oldName = doc.getText(range);
      const edit = new vscode.WorkspaceEdit();
      const lines = doc.getText().split(/\r?\n/);
      const rx = new RegExp(`\\b${oldName}\\b`, 'g');
      for (let i = 0; i < lines.length; i++) {
        let m;
        while ((m = rx.exec(lines[i])) !== null) {
          edit.replace(doc.uri, new vscode.Range(i, m.index, i, m.index + oldName.length), newName);
        }
      }
      return edit;
    }
  }));

  // Hover Documentation
  context.subscriptions.push(vscode.languages.registerHoverProvider('arrowlang', {
    provideHover(doc, pos) {
      const word = doc.getText(doc.getWordRangeAtPosition(pos));
      const docs = {
        func: "**func name(args) -> ReturnType**\n\nDefines a statically typed ArrowLang function compiled natively by the unified Arrow Engine.",
        region: "**region arena_name { ... }**\n\nLexical Memory Region: O(1) bump-pointer arena reclaimed deterministically at block exit with zero GC pauses.",
        let: "**let name = value;**\n\nDeclares an immutable variable. Use `let mut` to allow updates.",
        mut: "**mut**\n\nMarks a variable binding as mutable.",
        while: "**while condition { ... }**\n\nRepeats the loop body while the condition is `true`.",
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
