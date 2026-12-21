use std::{
    fs,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub fn run_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)?;
    println!("Lightning playground server running at http://{addr}");
    println!("Serving static files from 'docs/' and handling /api/run");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                std::thread::spawn(move || {
                    if let Err(e) = handle_client(&mut stream) {
                        eprintln!("playground error: {e}");
                    }
                });
            }
            Err(e) => {
                eprintln!("connection error: {e}");
            }
        }
    }
    Ok(())
}

fn handle_client(stream: &mut TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let mut buffer = [0u8; 8192];
    let n = stream.read(&mut buffer)?;
    if n == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buffer[..n]);
    let mut lines = request.lines();
    let request_line = match lines.next() {
        Some(l) => l,
        None => return Ok(()),
    };
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        return Ok(());
    }
    let method = parts[0];
    let uri = parts[1];

    if method == "OPTIONS" && (uri == "/api/run" || uri.starts_with("/api/run?")) {
        let response = "HTTP/1.1 204 No Content\r\n\
            Access-Control-Allow-Origin: *\r\n\
            Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
            Access-Control-Allow-Headers: Content-Type\r\n\
            Access-Control-Allow-Private-Network: true\r\n\
            \r\n";
        stream.write_all(response.as_bytes())?;
        stream.flush()?;
        return Ok(());
    }

    if method == "POST" && (uri == "/api/run" || uri.starts_with("/api/run?")) {
        let body = extract_body(&request);
        let code = parse_json_code(&body).unwrap_or(body);
        let result = execute_arrow_code(&code);
        let json_bytes = format!(
            "{{\"success\":{}, \"stdout\":{}, \"stderr\":{}, \"exit_code\":{}, \"execution_time_ms\":{}}}",
            result.success,
            json_escape(&result.stdout),
            json_escape(&result.stderr),
            result.exit_code,
            result.execution_time_ms
        );
        let response = format!(
            "HTTP/1.1 200 OK\r\n\
            Content-Type: application/json; charset=utf-8\r\n\
            Access-Control-Allow-Origin: *\r\n\
            Access-Control-Allow-Private-Network: true\r\n\
            Content-Length: {}\r\n\
            \r\n\
            {}",
            json_bytes.len(),
            json_bytes
        );
        stream.write_all(response.as_bytes())?;
        stream.flush()?;
        return Ok(());
    }

    let mut path_str = uri.split('?').next().unwrap_or("/");
    if path_str == "/" {
        path_str = "/index.html";
    }
    let docs_dir = Path::new("docs");
    let clean_path = path_str.trim_start_matches('/');
    let target_path = docs_dir.join(clean_path);

    let canonical_docs = match docs_dir.canonicalize() {
        Ok(p) => p,
        Err(_) => PathBuf::from("docs"),
    };
    let canonical_target = match target_path.canonicalize() {
        Ok(p) => p,
        Err(_) => {
            return serve_404(stream);
        }
    };

    if !canonical_target.starts_with(&canonical_docs) {
        return serve_404(stream);
    }

    if canonical_target.is_file() {
        let mime = get_mime_type(&canonical_target);
        let content = fs::read(&canonical_target)?;
        let response = format!(
            "HTTP/1.1 200 OK\r\n\
            Content-Type: {mime}\r\n\
            Access-Control-Allow-Origin: *\r\n\
            Content-Length: {}\r\n\
            \r\n",
            content.len()
        );
        stream.write_all(response.as_bytes())?;
        stream.write_all(&content)?;
        stream.flush()?;
    } else {
        let index_path = canonical_docs.join("index.html");
        if index_path.is_file() {
            let content = fs::read(&index_path)?;
            let response = format!(
                "HTTP/1.1 200 OK\r\n\
                Content-Type: text/html; charset=utf-8\r\n\
                Access-Control-Allow-Origin: *\r\n\
                Content-Length: {}\r\n\
                \r\n",
                content.len()
            );
            stream.write_all(response.as_bytes())?;
            stream.write_all(&content)?;
            stream.flush()?;
        } else {
            serve_404(stream)?;
        }
    }

    Ok(())
}

fn serve_404(stream: &mut TcpStream) -> Result<(), Box<dyn std::error::Error>> {
    let body = "404 Not Found";
    let response = format!(
        "HTTP/1.1 404 Not Found\r\n\
        Content-Type: text/plain; charset=utf-8\r\n\
        Access-Control-Allow-Origin: *\r\n\
        Content-Length: {}\r\n\
        \r\n\
        {body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}
fn get_mime_type(path: &Path) -> &'static str {
    match path.extension().and_then(|s| s.to_str()) {
        Some("html") | Some("htm") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn extract_body(request: &str) -> String {
    if let Some(idx) = request.find("\r\n\r\n") {
        request[idx + 4..].to_string()
    } else if let Some(idx) = request.find("\n\n") {
        request[idx + 2..].to_string()
    } else {
        String::new()
    }
}

fn parse_json_code(body: &str) -> Option<String> {
    let trimmed = body.trim();
    if trimmed.starts_with('{') {
        if let Some(pos) = trimmed.find("\"code\"") {
            let rest = &trimmed[pos + 6..];
            if let Some(colon) = rest.find(':') {
                let val_str = rest[colon + 1..].trim();
                if val_str.starts_with('"') {
                    let mut chars = val_str[1..].chars();
                    let mut s = String::new();
                    let mut escaped = false;
                    while let Some(c) = chars.next() {
                        if escaped {
                            match c {
                                'n' => s.push('\n'),
                                't' => s.push('\t'),
                                'r' => s.push('\r'),
                                '"' => s.push('"'),
                                '\\' => s.push('\\'),
                                _ => {
                                    s.push('\\');
                                    s.push(c);
                                }
                            }
                            escaped = false;
                        } else if c == '\\' {
                            escaped = true;
                        } else if c == '"' {
                            break;
                        } else {
                            s.push(c);
                        }
                    }
                    return Some(s);
                }
            }
        }
    }
    None
}
struct RunResult {
    success: bool,
    stdout: String,
    stderr: String,
    exit_code: i32,
    execution_time_ms: u128,
}

fn execute_arrow_code(code: &str) -> RunResult {
    let start = Instant::now();
    let temp_dir = std::env::temp_dir();
    let file_id = format!("arrow_run_{}", uuid_simple());
    let arw_path = temp_dir.join(format!("{file_id}.lt"));

    if let Err(e) = fs::write(&arw_path, code) {
        return RunResult {
            success: false,
            stdout: String::new(),
            stderr: "Execution timed out or failed".to_string(),
            exit_code: 1,
            execution_time_ms: start.elapsed().as_millis(),
        };
    }

    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("lightning"));
    let child_res = Command::new(&exe)
        .arg("run")
        .arg(&arw_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();

    let mut child = match child_res {
        Ok(c) => c,
        Err(e) => {
            let _ = fs::remove_file(&arw_path);
            return RunResult {
                success: false,
                stdout: String::new(),
                stderr: format!("Failed to spawn arrow compiler: {e}"),
                exit_code: 1,
                execution_time_ms: start.elapsed().as_millis(),
            };
        }
    };

    let timeout = Duration::from_secs(5);
    let start_wait = Instant::now();
    let mut status;

    loop {
        match child.try_wait() {
            Ok(Some(s)) => {
                status = Some(s);
                break;
            }
            Ok(None) => {
                if start_wait.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = fs::remove_file(&arw_path);
                    return RunResult {
                        success: false,
                        stdout: String::new(),
                        stderr: "Execution timed out (exceeded 5 seconds limit)".to_string(),
                        exit_code: -99,
                        execution_time_ms: start.elapsed().as_millis(),
                    };
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                let _ = fs::remove_file(&arw_path);
                return RunResult {
                    success: false,
                    stdout: String::new(),
                    stderr: format!("Process error: {e}"),
                    exit_code: 1,
                    execution_time_ms: start.elapsed().as_millis(),
                };
            }
        }
    }

    let mut stdout_buf = String::new();
    let mut stderr_buf = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut stdout_buf);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut stderr_buf);
    }

    let Some(s) = status else { return RunResult {
            success: false,
            stdout: String::new(),
            stderr: "Execution timed out or failed".to_string(),
            exit_code: 1,
            execution_time_ms: start.elapsed().as_millis(),
        }; };
    let success = s.success();
    let exit_code = s.code().unwrap_or(if success { 0 } else { 1 });

    let _ = fs::remove_file(&arw_path);
    let _ = fs::remove_file(temp_dir.join(format!("{file_id}.exe")));
    let _ = fs::remove_file(temp_dir.join(format!("{file_id}.c")));
    let _ = fs::remove_file(temp_dir.join(format!("{file_id}_shim.c")));

    RunResult {
        success,
        stdout: stdout_buf,
        stderr: stderr_buf,
        exit_code,
        execution_time_ms: start.elapsed().as_millis(),
    }
}

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    format!("{:x}", nanos)
}

fn json_escape(s: &str) -> String {
    let mut escaped = String::new();
    escaped.push('"');
    for c in s.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}


