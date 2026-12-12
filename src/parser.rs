use crate::{
    ast::{
        Attribute, Function, FunctionKind, Parameter, Program, Span, SpecialItem, SpecialItemKind,
        TypeDecl, TypeKind,
    },
    lexer::{Token, lex},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

#[derive(Clone, Debug, Default)]
pub struct ParseOutput {
    pub program: Program,
    pub errors: Vec<ParseError>,
}

pub fn parse(source: &str) -> ParseOutput {
    if let Some(error) = crate::lexer::source_size_error(source) {
        return ParseOutput {
            program: Program::default(),
            errors: vec![ParseError {
                message: error.message,
                span: error.span,
            }],
        };
    }
    let (tokens, lex_errors) = lex(source);
    let mut output = ParseOutput {
        program: Program::default(),
        errors: lex_errors
            .into_iter()
            .map(|error| ParseError {
                message: error.message,
                span: error.span,
            })
            .collect(),
    };
    if let Some(error) = crate::lexer::validate_limits(source, &tokens) {
        output.errors.push(ParseError {
            message: error.message,
            span: error.span,
        });
        return output;
    }
    let mut cursor = 0;
    let mut has_seen_item = false;

    // Validation must never panic on empty/hostile input: tokens may be
    // empty entirely, and every indexed access below is bounds-checked.
    while cursor < tokens.len() {
        let mut item_start = cursor;
        let mut attribute_span_start = None;
        let mut reported_attribute_error = false;
        let mut item_attributes = Vec::new();
        loop {
            if tokens.get(cursor).map(|token| token.text.as_str()) == Some("@") {
                let attribute_start = cursor;
                attribute_span_start.get_or_insert(tokens[cursor].span.start);
                cursor += 1;
                let Some(name_token) = tokens
                    .get(cursor)
                    .filter(|token| token.kind == crate::lexer::TokenKind::Identifier)
                else {
                    output.errors.push(ParseError {
                        message: "expected an attribute name after `@`".into(),
                        span: tokens[attribute_start].span,
                    });
                    cursor = synchronize(&tokens, cursor);
                    break;
                };
                let name = name_token.text.clone();
                let name_end = name_token.span.end;
                cursor += 1;
                let mut arguments = None;
                let mut attribute_end = name_end;
                if tokens.get(cursor).map(|token| token.text.as_str()) == Some("(") {
                    let Some((close, next_cursor)) = matching_delimiter(&tokens, cursor, "(", ")")
                    else {
                        output.errors.push(ParseError {
                            message: "unterminated attribute arguments".into(),
                            span: Span {
                                start: tokens[attribute_start].span.start,
                                end: source.len(),
                            },
                        });
                        cursor = synchronize(&tokens, cursor + 1);
                        break;
                    };
                    arguments = Some(if close == cursor + 1 {
                        String::new()
                    } else {
                        source[tokens[cursor + 1].span.start..tokens[close - 1].span.end]
                            .trim()
                            .to_owned()
                    });
                    attribute_end = tokens[close].span.end;
                    cursor = next_cursor;
                }
                item_attributes.push(Attribute {
                    name,
                    arguments,
                    span: Span {
                        start: tokens[attribute_start].span.start,
                        end: attribute_end,
                    },
                });
                continue;
            }
            let attribute_open = if tokens.get(cursor).map(|token| token.text.as_str()) == Some("#")
                && tokens.get(cursor + 1).map(|token| token.text.as_str()) == Some("[")
            {
                Some(cursor + 1)
            } else if tokens.get(cursor).map(|token| token.text.as_str()) == Some("#")
                && tokens.get(cursor + 1).map(|token| token.text.as_str()) == Some("!")
                && tokens.get(cursor + 2).map(|token| token.text.as_str()) == Some("[")
            {
                Some(cursor + 2)
            } else {
                None
            };
            let Some(attribute_open) = attribute_open else {
                break;
            };
            let is_inner_attribute = attribute_open == cursor + 2;
            attribute_span_start.get_or_insert(tokens[cursor].span.start);
            let Some((_, next_cursor)) = matching_delimiter(&tokens, attribute_open, "[", "]")
            else {
                output.errors.push(ParseError {
                    message: "unterminated item attribute".into(),
                    span: tokens[cursor].span,
                });
                cursor = synchronize(&tokens, attribute_open + 1);
                continue;
            };
            if is_inner_attribute && has_seen_item {
                output.errors.push(ParseError {
                    message: "inner attributes must appear before all items".into(),
                    span: Span {
                        start: tokens[cursor].span.start,
                        end: tokens[next_cursor - 1].span.end,
                    },
                });
                reported_attribute_error = true;
            }
            cursor = next_cursor;
            if is_inner_attribute {
                item_start = cursor;
            }
        }
        if cursor >= tokens.len() {
            if let Some(start) = attribute_span_start.filter(|_| !reported_attribute_error) {
                output.errors.push(ParseError {
                    message: "attribute is not attached to an item".into(),
                    span: Span {
                        start,
                        end: source.len(),
                    },
                });
            }
            break;
        }
        // `impl TypeName { func method(...) {...} ... }` -- collected
        // verbatim; each inner `func` is re-registered by lower.rs as a
        // mangled method `TypeName__method` (see `parse_impl_block`).
        if tokens[cursor].text == "impl" {
            let impl_kw = tokens[cursor].span;
            cursor += 1;
            let Some(type_tok) = tokens
                .get(cursor)
                .filter(|t| t.kind == crate::lexer::TokenKind::Identifier)
            else {
                output.errors.push(ParseError {
                    message: "expected a type name after `impl`".into(),
                    span: tokens.get(cursor).map_or(impl_kw, |t| t.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let type_name = type_tok.text.clone();
            cursor += 1;
            if tokens.get(cursor).map(|t| t.text.as_str()) == Some("<") {
                if let Some((_, nc)) = matching_angle(&tokens, cursor) {
                    cursor = nc;
                } else {
                    cursor = synchronize(&tokens, cursor);
                    continue;
                }
            }
            if tokens.get(cursor).map(|t| t.text.as_str()) != Some("{") {
                output.errors.push(ParseError {
                    message: "expected `{` after impl type name".into(),
                    span: tokens.get(cursor).map_or(impl_kw, |t| t.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            }
            let Some((body_close, block_end)) = matching_delimiter(&tokens, cursor, "{", "}")
            else {
                output.errors.push(ParseError {
                    message: "unterminated impl block".into(),
                    span: impl_kw,
                });
                cursor = synchronize(&tokens, cursor + 1);
                continue;
            };
            let inner_src =
                source[tokens[cursor].span.end..tokens[body_close].span.start].to_owned();
            for m in parse_impl_block(&type_name, &inner_src) {
                output.program.functions.push(m);
            }
            has_seen_item = true;
            cursor = block_end;
            continue;
        }
        // `use ...;` imports pass through verbatim (e.g. `use std::collections::HashMap;`).
        // Consume up to and including the terminating `;` (or EOF, which is an error).
        if tokens[cursor].text == "use" {
            let use_span = tokens[cursor].span;
            cursor += 1;
            let mut terminated = false;
            while cursor < tokens.len() {
                let t = tokens[cursor].text.clone();
                cursor += 1;
                if t == ";" {
                    terminated = true;
                    break;
                }
                if matches!(
                    t.as_str(),
                    "func"
                        | "system"
                        | "mob"
                        | "chunk"
                        | "sim"
                        | "kernel"
                        | "step"
                        | "struct"
                        | "enum"
                ) {
                    output.errors.push(ParseError {
                        message: "expected `;` after use declaration".into(),
                        span: use_span,
                    });
                    cursor -= 1;
                    break;
                }
            }
            if !terminated && cursor >= tokens.len() {
                output.errors.push(ParseError {
                    message: "expected `;` after use declaration".into(),
                    span: use_span,
                });
            }
            has_seen_item = true;
            continue;
        }
        let visibility = if tokens[cursor].text == "pub" {
            let visibility_start = tokens[cursor].span.start;
            cursor += 1;
            if tokens.get(cursor).map(|token| token.text.as_str()) == Some("(") {
                let Some((_, next_cursor)) = matching_delimiter(&tokens, cursor, "(", ")") else {
                    output.errors.push(ParseError {
                        message: "unterminated visibility qualifier".into(),
                        span: tokens[cursor].span,
                    });
                    cursor = synchronize(&tokens, cursor + 1);
                    continue;
                };
                let visibility_end = tokens[next_cursor - 1].span.end;
                cursor = next_cursor;
                Some(source[visibility_start..visibility_end].to_owned())
            } else {
                Some("pub".to_owned())
            }
        } else {
            None
        };
        let public = visibility.is_some();
        let type_kind = match tokens.get(cursor).map(|token| token.text.as_str()) {
            Some("struct") => Some(TypeKind::Struct),
            Some("enum") => Some(TypeKind::Enum),
            _ => None,
        };
        if let Some(type_kind) = type_kind {
            let declaration_start = cursor;
            cursor += 1;
            let Some(name_token) = tokens
                .get(cursor)
                .filter(|token| token.kind == crate::lexer::TokenKind::Identifier)
            else {
                output.errors.push(ParseError {
                    message: "expected a type name after declaration keyword".into(),
                    span: tokens
                        .get(cursor)
                        .map_or(tokens[declaration_start].span, |token| token.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let name = name_token.text.clone();
            cursor += 1;
            if tokens.get(cursor).map(|token| token.text.as_str()) == Some("<") {
                let Some((_, next_cursor)) = matching_angle(&tokens, cursor) else {
                    output.errors.push(ParseError {
                        message: "unterminated type parameter list".into(),
                        span: tokens[cursor].span,
                    });
                    cursor = synchronize(&tokens, cursor + 1);
                    continue;
                };
                cursor = next_cursor;
            }

            let mut body_open_idx: Option<usize> = None;
            let mut body_close_idx: Option<usize> = None;
            let mut item_end = None;
            while cursor < tokens.len() {
                match tokens[cursor].text.as_str() {
                    "func" | "system" | "mob" | "chunk" | "sim" | "kernel" | "step" | "struct"
                    | "enum" => break,
                    "{" => {
                        body_open_idx = Some(cursor);
                        if let Some((close, next_cursor)) =
                            matching_delimiter(&tokens, cursor, "{", "}")
                        {
                            body_close_idx = Some(close);
                            item_end = Some(next_cursor);
                        }
                        break;
                    }
                    "(" if type_kind == TypeKind::Struct => {
                        if let Some((_, next_cursor)) =
                            matching_delimiter(&tokens, cursor, "(", ")")
                        {
                            item_end = find_top_level_semicolon(&tokens, next_cursor)
                                .map(|semicolon| semicolon + 1);
                            cursor = next_cursor;
                        }
                        break;
                    }
                    ";" => {
                        if type_kind == TypeKind::Struct {
                            item_end = Some(cursor + 1);
                        }
                        break;
                    }
                    _ => cursor += 1,
                }
            }
            let Some(next_cursor) = item_end else {
                output.errors.push(ParseError {
                    message: match type_kind {
                        TypeKind::Struct => "expected a struct body or `;`",
                        TypeKind::Enum => "expected an enum body",
                    }
                    .into(),
                    span: tokens[declaration_start].span,
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            // capture the braced body and parse variants/fields from
            // it. Tuple-struct `Name(T);` and unit `struct Name;` keep an
            // empty body (fields stay empty; legacy paths tolerate them).
            let (body_text, variants, fields) = match (body_open_idx, body_close_idx) {
                (Some(open), Some(close)) => {
                    let bt = source[tokens[open].span.end..tokens[close].span.start].to_owned();
                    let (vs, fs) = parse_type_body(&tokens[open + 1..close], type_kind);
                    (bt, vs, fs)
                }
                _ => (String::new(), Vec::new(), Vec::new()),
            };
            output.program.types.push(TypeDecl {
                kind: type_kind,
                name,
                visibility,
                attributes: item_attributes,
                body: body_text,
                variants,
                fields,
                span: Span {
                    start: tokens[item_start].span.start,
                    end: tokens[next_cursor - 1].span.end,
                },
            });
            has_seen_item = true;
            cursor = next_cursor;
            continue;
        }
        // hw_reg NAME at 0xADDR: TYPE — truncated decl must error, not panic/silently succeed.
        if tokens.get(cursor).map(|t| t.text.as_str()) == Some("hw_reg") {
            let kw = tokens[cursor].span;
            cursor += 1;
            let Some(name_tok) = tokens
                .get(cursor)
                .filter(|t| t.kind == crate::lexer::TokenKind::Identifier)
            else {
                output.errors.push(ParseError {
                    message: "expected a register name after `hw_reg`".into(),
                    span: tokens.get(cursor).map_or(kw, |t| t.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let name = name_tok.text.clone();
            cursor += 1;
            if tokens.get(cursor).map(|t| t.text.as_str()) == Some("at") {
                cursor += 1;
            }
            let Some(addr_tok) = tokens.get(cursor) else {
                output.errors.push(ParseError {
                    message: "expected a register address after `at`".into(),
                    span: kw,
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let address = addr_tok.text.clone();
            cursor += 1;
            if tokens.get(cursor).map(|t| t.text.as_str()) == Some(":") {
                cursor += 1;
            }
            let ty = tokens
                .get(cursor)
                .map(|t| t.text.clone())
                .unwrap_or_else(|| "u32".into());
            cursor += 1;
            output.program.hw_regs.push(crate::ast::HwReg {
                name,
                address,
                ty,
                public,
                attributes: item_attributes,
                span: kw,
            });
            has_seen_item = true;
            continue;
        }
        // tensor NAME[dims]: elem — truncated decl must error, not panic.
        if tokens.get(cursor).map(|t| t.text.as_str()) == Some("tensor") {
            let kw = tokens[cursor].span;
            cursor += 1;
            let Some(name_tok) = tokens
                .get(cursor)
                .filter(|t| t.kind == crate::lexer::TokenKind::Identifier)
            else {
                output.errors.push(ParseError {
                    message: "expected a tensor name after `tensor`".into(),
                    span: tokens.get(cursor).map_or(kw, |t| t.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let name = name_tok.text.clone();
            cursor += 1;
            let mut dims = Vec::new();
            if tokens.get(cursor).map(|t| t.text.as_str()) == Some("[") {
                cursor += 1;
                let mut closed = false;
                while cursor < tokens.len() {
                    if tokens[cursor].text == "]" {
                        closed = true;
                        break;
                    }
                    if let Ok(n) = tokens[cursor].text.parse::<usize>() {
                        dims.push(n);
                    }
                    cursor += 1;
                }
                if !closed {
                    output.errors.push(ParseError {
                        message: "unterminated tensor dimensions".into(),
                        span: kw,
                    });
                    cursor = synchronize(&tokens, cursor);
                    continue;
                }
                cursor += 1; // ]
            }
            if tokens.get(cursor).map(|t| t.text.as_str()) == Some(":") {
                cursor += 1;
            }
            let elem = tokens
                .get(cursor)
                .map(|t| t.text.clone())
                .unwrap_or_else(|| "f32".into());
            cursor += 1;
            output.program.tensors.push(crate::ast::TensorDecl {
                name,
                dims,
                elem,
                public,
                attributes: item_attributes,
                span: kw,
            });
            has_seen_item = true;
            continue;
        }
        let special_kind = match tokens.get(cursor).map(|token| token.text.as_str()) {
            Some("mob") => Some(SpecialItemKind::Mob),
            Some("chunk") => Some(SpecialItemKind::Chunk),
            Some("sim") => Some(SpecialItemKind::Sim),
            _ => None,
        };
        if let Some(special_kind) = special_kind {
            let keyword_span = tokens[cursor].span;
            cursor += 1;
            let Some(name_token) = tokens
                .get(cursor)
                .filter(|token| token.kind == crate::lexer::TokenKind::Identifier)
            else {
                output.errors.push(ParseError {
                    message: "expected a name after the declaration keyword".into(),
                    span: tokens.get(cursor).map_or(keyword_span, |token| token.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            };
            let name = name_token.text.clone();
            cursor += 1;
            if tokens.get(cursor).map(|token| token.text.as_str()) != Some("{") {
                output.errors.push(ParseError {
                    message: "expected `{` after the declaration name".into(),
                    span: tokens
                        .get(cursor)
                        .map_or(name_token.span, |token| token.span),
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            }
            let body_open = cursor;
            let Some((body_close, next_cursor)) = matching_delimiter(&tokens, body_open, "{", "}")
            else {
                output.errors.push(ParseError {
                    message: "unterminated declaration body".into(),
                    span: Span {
                        start: tokens[body_open].span.start,
                        end: source.len(),
                    },
                });
                cursor = synchronize(&tokens, body_open + 1);
                continue;
            };
            let body_span = Span {
                start: tokens[body_open].span.end,
                end: tokens[body_close].span.start,
            };
            output.program.special_items.push(SpecialItem {
                kind: special_kind,
                public,
                name,
                keyword_span,
                body: source[body_span.start..body_span.end].to_owned(),
                body_span,
                attributes: item_attributes,
                span: Span {
                    start: tokens[item_start].span.start,
                    end: tokens[body_close].span.end,
                },
            });
            has_seen_item = true;
            cursor = next_cursor;
            continue;
        }
        let kind = match tokens.get(cursor).map(|token| token.text.as_str()) {
            Some("func") => FunctionKind::Function,
            Some("system") => FunctionKind::System,
            Some("kernel") => FunctionKind::Kernel,
            Some("step") => FunctionKind::System,
            _ => {
                let end = tokens.get(cursor).map_or(source.len(), |t| t.span.end);
                output.errors.push(ParseError {
                    message: "expected a type, `func`, or `system` declaration".into(),
                    span: Span {
                        start: tokens[item_start].span.start,
                        end,
                    },
                });
                cursor = synchronize(&tokens, cursor);
                continue;
            }
        };
        cursor += 1;

        let Some(name_token) = tokens
            .get(cursor)
            .filter(|token| token.kind == crate::lexer::TokenKind::Identifier)
        else {
            output.errors.push(ParseError {
                message: "expected a function name".into(),
                span: tokens
                    .get(cursor)
                    .map_or(Span::default(), |token| token.span),
            });
            cursor = synchronize(&tokens, cursor);
            continue;
        };
        let name = name_token.text.clone();
        let name_span = name_token.span;
        cursor += 1;

        let generic_params = if tokens.get(cursor).map(|token| token.text.as_str()) == Some("<") {
            let Some((generic_close, next_cursor)) = matching_angle(&tokens, cursor) else {
                output.errors.push(ParseError {
                    message: "unterminated generic parameter list".into(),
                    span: Span {
                        start: tokens[cursor].span.start,
                        end: source.len(),
                    },
                });
                cursor = synchronize(&tokens, cursor + 1);
                continue;
            };
            let generics =
                source[tokens[cursor].span.start..tokens[generic_close].span.end].to_owned();
            cursor = next_cursor;
            Some(generics)
        } else {
            None
        };

        if tokens.get(cursor).map(|token| token.text.as_str()) != Some("(") {
            output.errors.push(ParseError {
                message: "expected `(` after the function name".into(),
                span: tokens.get(cursor).map_or(name_span, |token| token.span),
            });
            cursor = synchronize(&tokens, cursor);
            continue;
        }
        let Some((params_close, next_cursor)) = matching_delimiter(&tokens, cursor, "(", ")")
        else {
            output.errors.push(ParseError {
                message: "unterminated function parameter list".into(),
                span: Span {
                    start: tokens[cursor].span.start,
                    end: source.len(),
                },
            });
            cursor = synchronize(&tokens, cursor + 1);
            continue;
        };
        let parameters = split_parameters(source, &tokens[cursor + 1..params_close]);
        cursor = next_cursor;

        let return_start = cursor;
        while cursor < tokens.len() && tokens[cursor].text != "{" {
            cursor += 1;
        }
        if cursor == tokens.len() {
            output.errors.push(ParseError {
                message: "expected a function body".into(),
                span: Span {
                    start: tokens[return_start.saturating_sub(1)].span.end,
                    end: source.len(),
                },
            });
            break;
        }
        let return_type = if cursor > return_start {
            let first = &tokens[return_start];
            if first.text != "->" {
                output.errors.push(ParseError {
                    message: "expected `->` before the return type".into(),
                    span: first.span,
                });
                None
            } else if cursor == return_start + 1 {
                output.errors.push(ParseError {
                    message: "expected a return type after `->`".into(),
                    span: first.span,
                });
                None
            } else {
                Some(
                    source[tokens[return_start + 1].span.start..tokens[cursor - 1].span.end]
                        .trim()
                        .to_owned(),
                )
            }
        } else {
            None
        };

        let body_open = cursor;
        let Some((body_close, next_cursor)) = matching_delimiter(&tokens, body_open, "{", "}")
        else {
            output.errors.push(ParseError {
                message: "unterminated function body".into(),
                span: Span {
                    start: tokens[body_open].span.start,
                    end: source.len(),
                },
            });
            cursor = synchronize(&tokens, body_open + 1);
            continue;
        };
        let body_span = Span {
            start: tokens[body_open].span.start,
            end: tokens[body_close].span.end,
        };
        output.program.functions.push(Function {
            kind,
            public,
            name,
            name_span,
            generic_params,
            parameters,
            return_type,
            body: source[body_span.start..body_span.end].to_owned(),
            body_span,
            attributes: item_attributes,
            span: Span {
                start: tokens[item_start].span.start,
                end: tokens[body_close].span.end,
            },
        });
        has_seen_item = true;
        cursor = next_cursor;
    }

    output
}

/// parse the inside of a `struct { ... }` / `enum { ... }` body.
/// Enum variants: `Name`, `Name(T)` (payload types, `name: Type` and
/// `Type = default` spellings tolerated), or `Name { a: T }` (field types in
/// order). Struct fields: `name: T` separated by `,`/`;`.
fn parse_type_body(
    toks: &[Token],
    kind: TypeKind,
) -> (Vec<crate::ast::EnumVariant>, Vec<crate::ast::StructField>) {
    let mut variants = Vec::new();
    let mut fields = Vec::new();
    let mut i = 0usize;
    while i < toks.len() {
        if matches!(toks[i].text.as_str(), "," | ";" | "pub") {
            i += 1;
            continue;
        }
        if toks[i].kind != crate::lexer::TokenKind::Identifier {
            i += 1;
            continue;
        }
        let name = toks[i].text.clone();
        let span = toks[i].span;
        i += 1;
        match kind {
            TypeKind::Enum => {
                let mut payload_tys: Vec<String> = Vec::new();
                if toks.get(i).map(|t| t.text.as_str()) == Some("(") {
                    if let Some((close, _)) = matching_delimiter(toks, i, "(", ")") {
                        let inner = &toks[i + 1..close];
                        let mut group: Vec<&Token> = Vec::new();
                        let flush = |group: &[&Token], out: &mut Vec<String>| {
                            if group.is_empty() {
                                return;
                            }
                            let start = if group.len() >= 2 && group[1].text == ":" {
                                2
                            } else {
                                0
                            };
                            let mut end = group.len();
                            for (k, t) in group.iter().enumerate() {
                                if t.text == "=" {
                                    end = k;
                                    break;
                                }
                            }
                            if start < end {
                                out.push(
                                    group[start..end]
                                        .iter()
                                        .map(|t| t.text.clone())
                                        .collect::<Vec<_>>()
                                        .join(" "),
                                );
                            }
                        };
                        for t in inner {
                            if t.text == "," {
                                flush(&group, &mut payload_tys);
                                group.clear();
                            } else {
                                group.push(t);
                            }
                        }
                        flush(&group, &mut payload_tys);
                        i = close + 1;
                    }
                } else if toks.get(i).map(|t| t.text.as_str()) == Some("{") {
                    if let Some((close, _)) = matching_delimiter(toks, i, "{", "}") {
                        let (_, inner_fields) =
                            parse_type_body(&toks[i + 1..close], TypeKind::Struct);
                        payload_tys = inner_fields.into_iter().map(|f| f.ty).collect();
                        i = close + 1;
                    }
                }
                if toks.get(i).map(|t| t.text.as_str()) == Some("=") {
                    i += 2; // explicit discriminant: `Name = 3`
                }
                if matches!(toks.get(i).map(|t| t.text.as_str()), Some(",") | Some(";")) {
                    i += 1;
                }
                variants.push(crate::ast::EnumVariant {
                    name,
                    payload_tys,
                    span,
                });
            }
            TypeKind::Struct => {
                if toks.get(i).map(|t| t.text.as_str()) == Some(":") {
                    i += 1;
                    let mut ty_toks: Vec<String> = Vec::new();
                    let mut depths = [0usize; 3];
                    while i < toks.len() {
                        match toks[i].text.as_str() {
                            "(" => depths[0] += 1,
                            ")" => depths[0] = depths[0].saturating_sub(1),
                            "[" => depths[1] += 1,
                            "]" => depths[1] = depths[1].saturating_sub(1),
                            "{" => depths[2] += 1,
                            "}" => depths[2] = depths[2].saturating_sub(1),
                            "," | ";" if depths.iter().all(|d| *d == 0) => break,
                            _ => {}
                        }
                        ty_toks.push(toks[i].text.clone());
                        i += 1;
                    }
                    if matches!(toks.get(i).map(|t| t.text.as_str()), Some(",") | Some(";")) {
                        i += 1;
                    }
                    fields.push(crate::ast::StructField {
                        name,
                        ty: ty_toks.join(" "),
                        span,
                    });
                } else {
                    while i < toks.len() && !matches!(toks[i].text.as_str(), "," | ";") {
                        i += 1;
                    }
                    if i < toks.len() {
                        i += 1;
                    }
                }
            }
        }
    }
    (variants, fields)
}

/// parse the inside of an `impl Type { ... }` block by lexing the
/// inner source and scanning for `func name(params) -> T { body }` items.
/// Methods are re-registered under the mangled name `Type__name` with a
/// synthesized leading `self: Type` parameter (unless the method already
/// declares a `self` parameter, in which case it is kept as-is).
fn parse_impl_block(type_name: &str, inner_src: &str) -> Vec<Function> {
    let (toks, _) = lex(inner_src);
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < toks.len() {
        if toks[i].text != "func"
            && toks[i].text != "system"
            && toks[i].text != "kernel"
            && toks[i].text != "pub"
        {
            i += 1;
            continue;
        }
        if toks[i].text == "pub" {
            i += 1;
            if toks.get(i).map(|t| t.text.as_str()) != Some("func") {
                continue;
            }
        }
        // toks[i] == func/system/kernel
        let kind = match toks[i].text.as_str() {
            "system" | "step" => FunctionKind::System,
            "kernel" => FunctionKind::Kernel,
            _ => FunctionKind::Function,
        };
        i += 1;
        let Some(name_tok) = toks
            .get(i)
            .filter(|t| t.kind == crate::lexer::TokenKind::Identifier)
        else {
            continue;
        };
        let meth_name = name_tok.text.clone();
        let name_span = name_tok.span;
        i += 1;
        // Generics `<T>` : carried through verbatim.
        let mut generic_params: Option<String> = None;
        if toks.get(i).map(|t| t.text.as_str()) == Some("<") {
            if let Some((gclose, nc)) = matching_angle(&toks, i) {
                generic_params =
                    Some(inner_src[toks[i].span.start..toks[gclose].span.end].to_owned());
                i = nc;
            }
        }
        if toks.get(i).map(|t| t.text.as_str()) != Some("(") {
            continue;
        }
        let Some((pclose, nc)) = matching_delimiter(&toks, i, "(", ")") else {
            break;
        };
        let params_slice = if pclose == i + 1 {
            Vec::new()
        } else {
            split_parameters(inner_src, &toks[i + 1..pclose])
        };
        i = nc;
        // Return type up to `{`.
        let ret_start = i;
        while i < toks.len() && toks[i].text != "{" {
            i += 1;
        }
        if i >= toks.len() {
            break;
        }
        let return_type = if i > ret_start && toks[ret_start].text == "->" && i > ret_start + 1 {
            Some(
                inner_src[toks[ret_start + 1].span.start..toks[i - 1].span.end]
                    .trim()
                    .to_owned(),
            )
        } else {
            None
        };
        let Some((bclose, bnc)) = matching_delimiter(&toks, i, "{", "}") else {
            break;
        };
        let body_span = Span {
            start: toks[i].span.start,
            end: toks[bclose].span.end,
        };
        let body = inner_src
            [body_span.start.min(inner_src.len())..body_span.end.min(inner_src.len())]
            .to_owned();
        i = bnc;
        // Synthesize `self: Type` as the first parameter when absent.
        let mut parameters = params_slice;
        let has_self = parameters.iter().any(|p| {
            let t = p.text.trim();
            t == "self"
                || t.starts_with("self:")
                || t.starts_with("self :")
                || t.starts_with("mut self")
        });
        if !has_self {
            parameters.insert(
                0,
                Parameter {
                    text: format!("self: {type_name}"),
                    span: name_span,
                },
            );
        } else {
            // Normalize bare `self` / `self: Type` spellings to `self: Type`.
            for p in parameters.iter_mut() {
                let t = p.text.trim().to_string();
                if t == "self" || t.starts_with("self:") || t.starts_with("self :") {
                    p.text = format!("self: {type_name}");
                }
            }
        }
        let mangled = format!("{type_name}__{meth_name}");
        out.push(Function {
            kind,
            public: true,
            name: mangled,
            name_span,
            generic_params,
            parameters,
            return_type,
            body,
            body_span,
            attributes: Vec::new(),
            span: name_span,
        });
    }
    out
}

fn matching_angle(tokens: &[Token], open: usize) -> Option<(usize, usize)> {
    if tokens.get(open).map(|token| token.text.as_str()) != Some("<") {
        return None;
    }
    let mut angle_depth = 0usize;
    let mut delimiters = [0usize; 3];
    for (index, token) in tokens.iter().enumerate().skip(open) {
        match token.text.as_str() {
            "(" => delimiters[0] += 1,
            ")" => delimiters[0] = delimiters[0].saturating_sub(1),
            "[" => delimiters[1] += 1,
            "]" => delimiters[1] = delimiters[1].saturating_sub(1),
            "{" => delimiters[2] += 1,
            "}" => delimiters[2] = delimiters[2].saturating_sub(1),
            "<" if delimiters.iter().all(|depth| *depth == 0) => angle_depth += 1,
            ">" if delimiters.iter().all(|depth| *depth == 0) => {
                angle_depth = angle_depth.checked_sub(1)?;
                if angle_depth == 0 {
                    return Some((index, index + 1));
                }
            }
            _ => {}
        }
    }
    None
}

fn matching_delimiter(
    tokens: &[Token],
    open: usize,
    left: &str,
    right: &str,
) -> Option<(usize, usize)> {
    let mut depth = 0usize;
    for (index, token) in tokens.iter().enumerate().skip(open) {
        if token.text == left {
            depth += 1;
        } else if token.text == right {
            depth -= 1;
            if depth == 0 {
                return Some((index, index + 1));
            }
        }
    }
    None
}

fn find_top_level_semicolon(tokens: &[Token], start: usize) -> Option<usize> {
    let mut depths = [0usize; 4];
    for (index, token) in tokens.iter().enumerate().skip(start) {
        if depths.iter().all(|depth| *depth == 0) {
            if token.text == ";" {
                return Some(index);
            }
            if matches!(
                token.text.as_str(),
                "func" | "system" | "mob" | "chunk" | "sim" | "kernel" | "step" | "struct" | "enum"
            ) {
                return None;
            }
        }
        match token.text.as_str() {
            "(" => depths[0] += 1,
            ")" => depths[0] = depths[0].saturating_sub(1),
            "[" => depths[1] += 1,
            "]" => depths[1] = depths[1].saturating_sub(1),
            "{" => depths[2] += 1,
            "}" => depths[2] = depths[2].saturating_sub(1),
            "<" => depths[3] += 1,
            ">" => depths[3] = depths[3].saturating_sub(1),
            _ => {}
        }
    }
    None
}

fn split_parameters(source: &str, tokens: &[Token]) -> Vec<Parameter> {
    let mut parameters = Vec::new();
    let mut start = 0;
    let mut depths = [0isize; 4];
    for index in 0..=tokens.len() {
        let at_end = index == tokens.len();
        if !at_end {
            match tokens[index].text.as_str() {
                "(" => depths[0] += 1,
                ")" => depths[0] -= 1,
                "[" => depths[1] += 1,
                "]" => depths[1] -= 1,
                "{" => depths[2] += 1,
                "}" => depths[2] -= 1,
                "<" => depths[3] += 1,
                ">" => depths[3] -= 1,
                _ => {}
            }
        }
        if at_end || (tokens[index].text == "," && depths.iter().all(|depth| *depth == 0)) {
            if start < index {
                let span = Span {
                    start: tokens[start].span.start,
                    end: tokens[index - 1].span.end,
                };
                parameters.push(Parameter {
                    text: source[span.start..span.end].trim().to_owned(),
                    span,
                });
            }
            start = index + 1;
        }
    }
    parameters
}

fn synchronize(tokens: &[Token], mut cursor: usize) -> usize {
    while cursor < tokens.len() {
        if matches!(
            tokens[cursor].text.as_str(),
            "func"
                | "system"
                | "mob"
                | "chunk"
                | "sim"
                | "kernel"
                | "step"
                | "hw_reg"
                | "tensor"
                | "field"
                | "struct"
                | "enum"
        ) {
            return cursor;
        }
        cursor += 1;
    }
    cursor
}
