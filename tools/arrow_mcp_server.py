#!/usr/bin/env python3
"""Zero-dependency JSON-RPC 2.0 Model Context Protocol (MCP) Server for ArrowLang."""
import json, os, shutil, subprocess, sys, tempfile

ARROW_BIN = shutil.which("arrow") or os.path.join(os.path.dirname(__file__), "..", "target", "release", "arrow.exe")

def run_arrow_tool(subcmd: str, code: str) -> str:
    if not os.path.exists(ARROW_BIN):
        return f"Compiler binary not found at {ARROW_BIN}. Download v1.0.0 release or build with cargo build --release."
    with tempfile.NamedTemporaryFile("w", suffix=".arw", delete=False, encoding="utf-8") as f:
        f.write(code)
        tmp_path = f.name
    try:
        res = subprocess.run([ARROW_BIN, subcmd, tmp_path], capture_output=True, text=True, timeout=15)
        out = (res.stdout + "\n" + res.stderr).strip()
        return f"exit_code={res.returncode}\n{out}"
    finally:
        if os.path.exists(tmp_path):
            os.remove(tmp_path)

TOOLS = [
    {"name": "arrow_check", "description": "Type-check and verify ArrowLang purity/determinism.", "inputSchema": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}},
    {"name": "arrow_prove", "description": "Run formal mathematical theorem prover on ArrowLang code.", "inputSchema": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}},
    {"name": "arrow_run", "description": "Compile and execute ArrowLang code natively.", "inputSchema": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}},
    {"name": "arrow_emit_verilog", "description": "Synthesize @pure @determinism ArrowLang function to Verilog RTL.", "inputSchema": {"type": "object", "properties": {"code": {"type": "string"}}, "required": ["code"]}}
]

def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        req = json.loads(line)
        rid = req.get("id")
        method = req.get("method")
        if method == "initialize":
            resp = {"jsonrpc": "2.0", "id": rid, "result": {"protocolVersion": "2024-11-05", "capabilities": {"tools": {}}, "serverInfo": {"name": "arrowlang-mcp", "version": "1.0.0"}}}
        elif method == "tools/list":
            resp = {"jsonrpc": "2.0", "id": rid, "result": {"tools": TOOLS}}
        elif method == "tools/call":
            params = req.get("params", {})
            name = params.get("name", "")
            code = params.get("arguments", {}).get("code", "")
            cmd_map = {"arrow_check": "check", "arrow_prove": "prove", "arrow_run": "run", "arrow_emit_verilog": "emit-verilog"}
            text = run_arrow_tool(cmd_map.get(name, "check"), code)
            resp = {"jsonrpc": "2.0", "id": rid, "result": {"content": [{"type": "text", "text": text}]}}
        else:
            if rid is None:
                continue
            resp = {"jsonrpc": "2.0", "id": rid, "result": {}}
        sys.stdout.write(json.dumps(resp) + "\n")
        sys.stdout.flush()

if __name__ == "__main__":
    main()
