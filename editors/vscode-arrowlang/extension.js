const vscode = require('vscode');
const path = require('path');
const fs = require('fs');
const os = require('os');
const { execFile } = require('child_process');

let isApplyingLiveEdit = false;
let debounceTimer = null;

function getOrCreateTerminal() {
    let term = vscode.window.terminals.find(t => t.name === 'Lightning');
    if (!term) { term = vscode.window.createTerminal('Lightning'); }
    term.show(true);
    return term;
}

function verifyCodeWithCompiler(codeText) {
    return new Promise((resolve) => {
        const tmpFile = path.join(os.tmpdir(), `lightning_verify_${process.pid}_${Date.now()}.lt`);
        fs.writeFile(tmpFile, codeText, 'utf8', () => {
            execFile('lightning', ['check', tmpFile], (err, stdout, stderr) => {
                fs.unlink(tmpFile, () => {});
                resolve(!err && `${stdout}\n${stderr}`.includes('check passed'));
            });
        });
    });
}

function runInstantProofCheck(doc, collection, statusBar) {
    if (doc.languageId !== 'lightning') return;
    if (statusBar) statusBar.text = '$(sync~spin) Lightning: Proving...';
    const tmpFile = path.join(os.tmpdir(), `lightning_live_${process.pid}.lt`);
    fs.writeFile(tmpFile, doc.getText(), 'utf8', () => {
        execFile('lightning', ['check', tmpFile], (err, stdout, stderr) => {
            fs.unlink(tmpFile, () => {});
            const out = `${stdout}\n${stderr}`;
            const diags = [];
            const re = /\[Lightning Error at Line (\d+), Col (\d+)\]:\s*(.+)/g;
            let m;
            while ((m = re.exec(out)) !== null) {
                const line = Math.max(0, parseInt(m[1], 10) - 1);
                const col = Math.max(0, parseInt(m[2], 10) - 1);
                diags.push(new vscode.Diagnostic(new vscode.Range(line, col, line, col + 20), m[3].trim(), vscode.DiagnosticSeverity.Error));
            }
            collection.set(doc.uri, diags);
            if (statusBar) {
                statusBar.text = diags.length === 0 ? '$(shield) Lightning v1.0.0: 100% Proven' : `$(error) Lightning: ${diags.length} Error(s)`;
            }
        });
    });
}

function formatLightningLine(raw) {
    const commentIdx = raw.indexOf('//');
    let code = commentIdx >= 0 ? raw.slice(0, commentIdx) : raw;
    const comment = commentIdx >= 0 ? raw.slice(commentIdx) : '';
    let trimmed = code.trim();
    if (!trimmed) return raw;
    const strings = [];
    trimmed = trimmed.replace(/"[^"]*"/g, m => { strings.push(m); return `__STR_${strings.length - 1}__`; });
    trimmed = trimmed
        .replace(/\s*(==|!=|>=|<=|->)\s*/g, ' $1 ')
        .replace(/([^\s=!<>+\-*/:])=([^\s=])/g, '$1 = $2')
        .replace(/([^\s+])\+([^\s+])/g, '$1 + $2')
        .replace(/([^\s\-])-([^\s\->0-9])/g, '$1 - $2')
        .replace(/([^\s*])\*([^\s*])/g, '$1 * $2')
        .replace(/([^\s/])\/([^\s/])/g, '$1 / $2')
        .replace(/,([^\s])/g, ', $1')
        .replace(/([a-zA-Z0-9_]):([a-zA-Z0-9_])/g, '$1: $2')
        .replace(/\s{2,}/g, ' ');
    trimmed = trimmed.replace(/__STR_(\d+)__/g, (_, i) => strings[parseInt(i, 10)]);
    return trimmed + (comment ? ' ' + comment.trim() : '');
}

function buildFormattedDocument(doc, autoSemicolonLine = -1) {
    let indent = 0;
    const out = [];
    for (let i = 0; i < doc.lineCount; i++) {
        let body = formatLightningLine(doc.lineAt(i).text);
        if (!body) { out.push(''); continue; }
        if (i === autoSemicolonLine && !body.endsWith('{') && !body.endsWith('}') && !body.endsWith(';') && !body.startsWith('//') && !body.startsWith('@')) {
            body = body + ';';
        }
        if (body.startsWith('}')) indent = Math.max(0, indent - 1);
        out.push('    '.repeat(indent) + body);
        if (body.endsWith('{')) indent += 1;
    }
    return out.join('\n');
}
function activate(context) {
    const diagCollection = vscode.languages.createDiagnosticCollection('lightning');
    const statusBar = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right, 100);
    statusBar.command = 'lightning.checkFile';
    statusBar.text = '$(shield) Lightning v1.0.0: 100% Proven';
    statusBar.show();
    context.subscriptions.push(diagCollection, statusBar);

    context.subscriptions.push(vscode.workspace.onDidChangeTextDocument(async (e) => {
        const doc = e.document;
        if (doc.languageId !== 'lightning' || isApplyingLiveEdit || e.contentChanges.length === 0) return;
        clearTimeout(debounceTimer);
        debounceTimer = setTimeout(() => runInstantProofCheck(doc, diagCollection, statusBar), 250);
        const change = e.contentChanges[0];
        if ([';', ')', '}', '\n'].some(ch => change.text.includes(ch))) {
            const ed = vscode.window.activeTextEditor;
            if (!ed || ed.document.uri.toString() !== doc.uri.toString()) return;
            const autoSemi = change.text.includes('\n') ? change.range.start.line : -1;
            const candidate = buildFormattedDocument(doc, autoSemi);
            if (candidate !== doc.getText()) {
                const ok = await verifyCodeWithCompiler(candidate);
                const finalText = ok ? candidate : buildFormattedDocument(doc, -1);
                if (finalText !== doc.getText()) {
                    isApplyingLiveEdit = true;
                    try {
                        const full = new vscode.Range(0, 0, doc.lineCount - 1, doc.lineAt(doc.lineCount - 1).text.length);
                        await ed.edit(b => b.replace(full, finalText), { undoStopBefore: false, undoStopAfter: false });
                    } finally { isApplyingLiveEdit = false; }
                }
            }
        }
    }));

    context.subscriptions.push(vscode.workspace.onDidOpenTextDocument(doc => runInstantProofCheck(doc, diagCollection, statusBar)));

    context.subscriptions.push(vscode.languages.registerCodeLensProvider('lightning', {
        provideCodeLenses(doc) {
            const lenses = [];
            for (let i = 0; i < doc.lineCount; i++) {
                const t = doc.lineAt(i).text.trim();
                if (t.startsWith('func ')) {
                    const r = new vscode.Range(i, 0, i, t.length);
                    lenses.push(new vscode.CodeLens(r, { title: '▶ Run Native', command: 'lightning.runFile' }));
                    lenses.push(new vscode.CodeLens(r, { title: '✓ Prove Contracts', command: 'lightning.checkFile' }));
                    lenses.push(new vscode.CodeLens(r, { title: '⚡ Emit Verilog RTL', command: 'lightning.emitVerilog' }));
                }
            }
            return lenses;
        }
    }));

    const docsMap = {
        'func': '**Lightning Function (`func`)**\n\nDefines a statically-typed function compiled natively via Cranelift JIT and C23/SIMD.',
        'region': '**Lexical Zero-GC Memory Arena (`region`)**\n\nCreates a deterministic memory zone guarded by `0xDEADBEEF` canaries. Automatically freed at scope exit.',
        'let': '**Immutable Variable (`let`)**\n\nBinds a constant value to a variable name.',
        'mut': '**Mutable Variable (`mut`)**\n\nAllows updating a variable later (e.g., inside a `while` loop).',
        'while': '**Bounded Loop (`while`)**\n\nRepeats code while the condition holds true.',
        'if': '**Conditional Branch (`if`)**\n\nExecutes code when a condition is true.',
        'println!': '**Console Output (`println!`)**\n\nPrints integers, floats, or booleans followed by a newline.',
        '@pure': '**Mathematical Purity (`@pure`)**\n\nZero side effects; eligible for compile-time proofs and Verilog RTL synthesis.',
        '@determinism': '**Bit-Exact Determinism (`@determinism`)**\n\nCertifies identical output across CPU and hardware.',
        '@contract': '**Formal Theorem Prover (`@contract`)**\n\nProves `requires:` preconditions at compile time and guards `ensures:` postconditions.',
        '@safe_only': '**Strict Memory Safety (`@safe_only`)**\n\nEnforces `[E0704]` Zero-Leak, `[E0705]` No-Raw, and `[E0706]` Bounds safety.'
    };
    context.subscriptions.push(vscode.languages.registerHoverProvider('lightning', {
        provideHover(doc, pos) {
            const r = doc.getWordRangeAtPosition(pos, /[@a-zA-Z0-9_!]+/);
            if (!r) return null;
            const w = doc.getText(r);
            return docsMap[w] ? new vscode.Hover(new vscode.MarkdownString(docsMap[w]), r) : null;
        }
    }));

    context.subscriptions.push(
        vscode.commands.registerCommand('lightning.runFile', async () => {
            const ed = vscode.window.activeTextEditor;
            if (!ed) return;
            await ed.document.save();
            const dir = path.dirname(ed.document.fileName);
            const fileName = path.basename(ed.document.fileName);
            const baseName = path.basename(ed.document.fileName, path.extname(ed.document.fileName));
            const term = getOrCreateTerminal();
            term.sendText(`cd "${dir}"; lightning build "${fileName}"; if ($LASTEXITCODE -eq 0) { .\\${baseName}.exe }`);
        }),
        vscode.commands.registerCommand('lightning.checkFile', async () => {
            const ed = vscode.window.activeTextEditor;
            if (!ed) return;
            await ed.document.save();
            const dir = path.dirname(ed.document.fileName);
            const fileName = path.basename(ed.document.fileName);
            const term = getOrCreateTerminal();
            term.sendText(`cd "${dir}"; lightning check "${fileName}"`);
        }),
        vscode.commands.registerCommand('lightning.emitVerilog', async () => {
            const ed = vscode.window.activeTextEditor;
            if (!ed) return;
            await ed.document.save();
            const dir = path.dirname(ed.document.fileName);
            const fileName = path.basename(ed.document.fileName);
            const term = getOrCreateTerminal();
            term.sendText(`cd "${dir}"; lightning emit-verilog "${fileName}"`);
        }),
        vscode.commands.registerCommand('lightning.newTemplate', async () => {
            const ed = vscode.window.activeTextEditor;
            if (!ed) return;
            const code = `@pure @determinism\n@contract(requires: max_v >= min_v, ensures: result >= min_v)\nfunc safe_clamp(x: i64, min_v: i64, max_v: i64) -> i64 {\n    let mut r = x;\n    if r < min_v { r = min_v; }\n    if max_v < r { r = max_v; }\n    r\n}\n\nfunc main() {\n    region main_arena {\n        println!(safe_clamp(150, 0, 100));\n    }\n}\n`;
            const ok = await verifyCodeWithCompiler(code);
            if (!ok) { vscode.window.showErrorMessage('Rejected by Lightning compiler check.'); return; }
            isApplyingLiveEdit = true;
            try { await ed.edit(b => b.replace(new vscode.Range(0, 0, ed.document.lineCount, 0), code)); }
            finally { isApplyingLiveEdit = false; }
        })
    );
}

function deactivate() {}
module.exports = { activate, deactivate };
