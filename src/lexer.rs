use crate::ast::Span;

pub const MAX_SOURCE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_TOKEN_COUNT: usize = 200_000;
pub const MAX_NESTING_DEPTH: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Identifier,
    Number,
    String,
    Punctuation,
    Operator,
    Pipe,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

pub fn validate_limits(source: &str, tokens: &[Token]) -> Option<LexError> {
    source_size_error(source).or_else(|| validate_token_limits(tokens, source.len()))
}

pub fn source_size_error(source: &str) -> Option<LexError> {
    (source.len() > MAX_SOURCE_BYTES).then(|| LexError {
        message: format!("source exceeds the {} byte limit", MAX_SOURCE_BYTES),
        span: Span {
            start: 0,
            end: source.len(),
        },
    })
}

fn validate_token_limits(tokens: &[Token], source_len: usize) -> Option<LexError> {
    if tokens.len() > MAX_TOKEN_COUNT {
        return Some(LexError {
            message: format!("source exceeds the {} token limit", MAX_TOKEN_COUNT),
            span: Span {
                start: 0,
                end: source_len,
            },
        });
    }

    let mut depth = 0usize;
    for token in tokens {
        match token.text.as_str() {
            "(" | "[" | "{" | "<" => {
                depth += 1;
                if depth > MAX_NESTING_DEPTH {
                    return Some(LexError {
                        message: format!("nesting exceeds the {} level limit", MAX_NESTING_DEPTH),
                        span: token.span,
                    });
                }
            }
            ")" | "]" | "}" | ">" => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    None
}

/// 1-based (line, column) for a span's start byte offset in `source`.
pub fn line_col(source: &str, span: Span) -> (usize, usize) {
    span.line_col(source)
}

/// `[ArrowLang Error at Line X, Col Y]: <message>` for `span` in `source`.
pub fn format_error(source: &str, span: Span, message: &str) -> String {
    span.format_error(source, message)
}

pub fn lex(source: &str) -> (Vec<Token>, Vec<LexError>) {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut errors = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        // audit: never panic on user input -- `i` is only advanced by
        // whole-char lengths, but guard defensively instead of expect().
        let Some(ch) = source.get(i..).and_then(|s| s.chars().next()) else {
            break;
        };
        if ch.is_whitespace() {
            i += ch.len_utf8();
            continue;
        }

        if bytes[i..].starts_with(b"//") {
            i += 2;
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }

        if bytes[i..].starts_with(b"/*") {
            let start = i;
            i += 2;
            let mut depth = 1usize;
            while i < bytes.len() && depth > 0 {
                if bytes[i..].starts_with(b"/*") {
                    depth += 1;
                    i += 2;
                } else if bytes[i..].starts_with(b"*/") {
                    depth -= 1;
                    i += 2;
                } else if let Some(ch) = source.get(i..).and_then(|s| s.chars().next()) {
                    i += ch.len_utf8();
                } else {
                    break;
                }
            }
            if depth != 0 {
                errors.push(LexError {
                    message: "unterminated block comment".into(),
                    span: Span {
                        start,
                        end: bytes.len(),
                    },
                });
            }
            continue;
        }

        let start = i;
        let kind = if ch == '"' {
            i += 1;
            let mut terminated = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' {
                    i += 1;
                    if i < bytes.len() {
                        if let Some(escaped) = source.get(i..).and_then(|s| s.chars().next()) {
                            i += escaped.len_utf8();
                        } else {
                            break;
                        }
                    }
                } else if bytes[i] == b'"' {
                    i += 1;
                    terminated = true;
                    break;
                } else if let Some(next) = source.get(i..).and_then(|s| s.chars().next()) {
                    i += next.len_utf8();
                } else {
                    break;
                }
            }
            if !terminated {
                errors.push(LexError {
                    message: "unterminated string literal".into(),
                    span: Span {
                        start,
                        end: bytes.len(),
                    },
                });
            }
            TokenKind::String
        } else if ch.is_alphabetic() || ch == '_' {
            i += ch.len_utf8();
            while i < bytes.len() {
                let Some(next) = source.get(i..).and_then(|s| s.chars().next()) else {
                    break;
                };
                if next.is_alphanumeric() || next == '_' {
                    i += next.len_utf8();
                } else {
                    break;
                }
            }
            TokenKind::Identifier
        } else if ch.is_ascii_digit() {
            i += 1;
            while i < bytes.len() {
                // Stop before ".." (range) and before a trailing '.'
                if bytes[i..].starts_with(b"..") {
                    break;
                }
                let Some(next) = source.get(i..).and_then(|s| s.chars().next()) else {
                    break;
                };
                if next == '.' {
                    let after = source[i + 1..].chars().next();
                    if !after.is_some_and(|c| c.is_ascii_digit()) {
                        break;
                    }
                }
                if next.is_ascii_alphanumeric() || next == '_' || next == '.' {
                    i += 1;
                } else {
                    break;
                }
            }
            TokenKind::Number
        } else if let Some(operator) = [
            "->", "::", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=", "*=", "/=", "%=", "=>",
            "..=", "..", "<<", ">>",
        ]
        .iter()
        .find(|operator| source[i..].starts_with(**operator))
        {
            i += operator.len();
            TokenKind::Operator
        } else if "{}()[],:;.#@".contains(ch) {
            i += ch.len_utf8();
            TokenKind::Punctuation
        } else if ch == '|' && source[i..].starts_with("|>") {
            i += 2;
            TokenKind::Pipe
        } else if ch == '?' && source[i..].starts_with("??") {
            i += 2;
            TokenKind::Operator
        } else if "+-*/%=!<>|&^~?".contains(ch) {
            i += ch.len_utf8();
            TokenKind::Operator
        } else {
            i += ch.len_utf8();
            errors.push(LexError {
                message: format!("unexpected character `{ch}`"),
                span: Span { start, end: i },
            });
            continue;
        };

        tokens.push(Token {
            kind,
            text: source[start..i].to_owned(),
            span: Span { start, end: i },
        });
    }

    (tokens, errors)
}
