//! JSON-RPC 2.0 stdio Language Server (`arrow lsp`).
//! Supports initialize/shutdown, textDocument/didOpen/didChange (live
//! (line,col) diagnostics), textDocument/completion, hover, definition.

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn send(msg: &str) -> Result<(), Box<dyn std::error::Error>> {
    let mut so = std::io::stdout().lock();
    write!(so, "Content-Length: {}\r\n\r\n{}", msg.len(), msg)?;
    so.flush()?;
    Ok(())
}

fn send_response(id: &str, result_json: &str) -> Result<(), Box<dyn std::error::Error>> {
    send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"id\":{},\"result\":{}}}",
        id, result_json
    ))
}

fn send_notification(method: &str, params_json: &str) -> Result<(), Box<dyn std::error::Error>> {
    send(&format!(
        "{{\"jsonrpc\":\"2.0\",\"method\":\"{}\",\"params\":{}}}",
        method, params_json
    ))
}

fn extract_str_field(obj: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    if let Some(stripped) = rest.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = stripped.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(other) => out.push(other),
                    None => break,
                }
            } else if c == '"' {
                return Some(out);
            } else {
                out.push(c);
            }
        }
    }
    None
}

fn extract_num_field(obj: &str, key: &str) -> Option<i64> {
    let needle = format!("\"{}\"", key);
    let pos = obj.find(&needle)?;
    let rest = &obj[pos + needle.len()..];
    let colon = rest.find(':')?;
    let rest = rest[colon + 1..].trim_start();
    let digits: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digits.parse().ok()
}

fn uri_to_path(uri: &str) -> PathBuf {
    let p = uri.strip_prefix("file:///").unwrap_or(uri);
    PathBuf::from(p.replace('/', "\\"))
}

fn compute_diagnostics(_path: &PathBuf, text: &str) -> String {
    let parsed = crate::parser::parse(text);
    let mut diags: Vec<String> = Vec::new();
    for e in &parsed.errors {
        let (line, col) = e.span.line_col(text);
        diags.push(format!(
 "{{\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":1,\"message\":\"{}\"}}",
 line.saturating_sub(1), col.saturating_sub(1), line.saturating_sub(1), col, json_escape(&e.message)
 ));
    }
    if parsed.errors.is_empty() {
        let ds = crate::checker::check(text, &parsed.program);
        for d in &ds {
            if d.patch.is_none() {
                let (line, col) = d.span.line_col(text);
                diags.push(format!(
 "{{\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}},\"severity\":1,\"message\":\"{}\"}}",
 line.saturating_sub(1), col.saturating_sub(1), line.saturating_sub(1), col, json_escape(&d.message)
 ));
            }
        }
    }
    format!("[{}]", diags.join(","))
}

const KEYWORDS: &[&str] = &[
    "func",
    "let",
    "mut",
    "if",
    "else",
    "while",
    "for",
    "in",
    "return",
    "break",
    "continue",
    "match",
    "struct",
    "enum",
    "impl",
    "pub",
    "region",
    "defer",
    "vec_new",
    "vec_push",
    "vec_sum",
    "vec_len",
    "vec_get",
    "vec_set",
    "vec_free",
    "range_vec",
    "vec_map_mul",
    "vec_filter_gt",
    "vec_fused_map_filter_sum",
    "tensor_new",
    "tensor_dot",
    "tensor_matmul",
    "clock_ns",
    "mmio_read32",
    "mmio_write32",
    "chan_new",
    "chan_send",
    "chan_recv",
    "net_listen",
    "http_read_req",
    "json_get_int",
    "println",
    "println!",
];

pub fn run_stdio() -> Result<(), Box<dyn std::error::Error>> {
    let stdin = std::io::stdin();
    let mut reader = std::io::BufReader::new(stdin.lock());
    let mut docs: HashMap<String, String> = HashMap::new();
    loop {
        let mut content_len: usize = 0;
        loop {
            let mut line = String::new();
            if reader.read_line(&mut line)? == 0 {
                return Ok(());
            }
            let t = line.trim();
            if t.is_empty() {
                break;
            }
            if let Some(v) = t.strip_prefix("Content-Length:") {
                content_len = v.trim().parse().unwrap_or(0);
            }
        }
        if content_len == 0 {
            continue;
        }
        let mut buf = vec![0u8; content_len];
        use std::io::Read;
        reader.read_exact(&mut buf)?;
        let msg = String::from_utf8_lossy(&buf).into_owned();
        let method = extract_str_field(&msg, "method").unwrap_or_default();
        let id_raw = extract_num_field(&msg, "id")
            .map(|n| n.to_string())
            .or_else(|| extract_str_field(&msg, "id").map(|s| format!("\"{}\"", json_escape(&s))))
            .unwrap_or_else(|| "null".into());
        match method.as_str() {
            "initialize" => {
                send_response(
                    &id_raw,
                    "{\"capabilities\":{\"textDocumentSync\":1,\"completionProvider\":{},\"hoverProvider\":true,\"definitionProvider\":true},\"serverInfo\":{\"name\":\"arrow-lsp\",\"version\":\"1.0.0\"}}",
                )?;
            }
            "initialized" => {}
            "shutdown" => {
                send_response(&id_raw, "null")?;
            }
            "exit" => return Ok(()),
            "textDocument/didOpen" | "textDocument/didChange" => {
                if let Some(uri) = extract_str_field(&msg, "uri") {
                    let text = extract_str_field(&msg, "text")
                        .unwrap_or_else(|| docs.get(&uri).cloned().unwrap_or_default());
                    let path = uri_to_path(&uri);
                    let diags = compute_diagnostics(&path, &text);
                    docs.insert(uri.clone(), text);
                    send_notification(
                        "textDocument/publishDiagnostics",
                        &format!(
                            "{{\"uri\":\"{}\",\"diagnostics\":{}}}",
                            json_escape(&uri),
                            diags
                        ),
                    )?;
                }
            }
            "textDocument/didClose" => {
                if let Some(uri) = extract_str_field(&msg, "uri") {
                    docs.remove(&uri);
                    send_notification(
                        "textDocument/publishDiagnostics",
                        &format!("{{\"uri\":\"{}\",\"diagnostics\":[]}}", json_escape(&uri)),
                    )?;
                }
            }
            "textDocument/completion" => {
                let items: Vec<String> = KEYWORDS
                    .iter()
                    .map(|k| format!("{{\"label\":\"{}\",\"kind\":14}}", k))
                    .collect();
                send_response(&id_raw, &format!("[{}]", items.join(",")))?;
            }
            "textDocument/hover" => {
                let line_no = extract_num_field(&msg, "line").unwrap_or(0) as usize;
                let uri = extract_str_field(&msg, "uri").unwrap_or_default();
                let text = docs.get(&uri).cloned().unwrap_or_default();
                let hover_text = text.lines().nth(line_no).unwrap_or("").trim().to_string();
                if hover_text.is_empty() {
                    send_response(&id_raw, "null")?;
                } else {
                    send_response(
                        &id_raw,
                        &format!(
                            "{{\"contents\":{{\"kind\":\"markdown\",\"value\":\"{}\"}}}}",
                            json_escape(&hover_text)
                        ),
                    )?;
                }
            }
            "textDocument/definition" => {
                let uri = extract_str_field(&msg, "uri").unwrap_or_default();
                let text = docs.get(&uri).cloned().unwrap_or_default();
                let word = extract_str_field(&msg, "word").unwrap_or_default();
                let mut found: Option<(usize, usize)> = None;
                if !word.is_empty() {
                    if let Some(pos) = text.find(&word) {
                        let before = &text[..pos];
                        let line = before.matches('\n').count();
                        let col = before
                            .rsplit('\n')
                            .next()
                            .map(|s| s.chars().count())
                            .unwrap_or(0);
                        found = Some((line, col));
                    }
                }
                match found {
                    Some((l, c)) => send_response(
                        &id_raw,
                        &format!(
                            "{{\"uri\":\"{}\",\"range\":{{\"start\":{{\"line\":{},\"character\":{}}},\"end\":{{\"line\":{},\"character\":{}}}}}}}",
                            json_escape(&uri),
                            l,
                            c,
                            l,
                            c + word.len()
                        ),
                    )?,
                    None => send_response(&id_raw, "null")?,
                }
            }
            _ => {
                if id_raw != "null" {
                    send_response(&id_raw, "null")?;
                }
            }
        }
    }
}
