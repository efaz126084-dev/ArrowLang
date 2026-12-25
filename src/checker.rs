use std::collections::{BTreeSet, HashMap, HashSet};

use crate::{
    ast::{Program, Span},
    lexer::{TokenKind, lex},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodePatch {
    pub span: Span,
    pub replacement: String,
    pub explanation: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
    pub patch: Option<CodePatch>,
}

pub fn check(source: &str, program: &Program) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    check_integer_widths(source, &mut diagnostics);
    for declaration in &program.types {
        check_attributes(
            &declaration.attributes,
            Some(declaration.kind),
            false,
            &mut diagnostics,
        );
    }
    for item in &program.special_items {
        check_attributes(&item.attributes, None, false, &mut diagnostics);
    }
    for tensor in &program.tensors {
        check_attributes(&tensor.attributes, None, false, &mut diagnostics);
    }
    for register in &program.hw_regs {
        check_attributes(&register.attributes, None, false, &mut diagnostics);
    }
    check_enums_match(program, &mut diagnostics);
    check_pure_functions(program, &mut diagnostics);
    check_arrowguard(source, program, &mut diagnostics);
    // formal lexical region lifetime + interval range analysis.
    check_regions_intervals(program, &mut diagnostics);
    check_static_contracts(program, &mut diagnostics);
    check_strict_memory_safety(program, &mut diagnostics);
    let mut names: HashMap<&str, Span> = HashMap::new();
    for function in &program.functions {
        check_attributes(&function.attributes, None, true, &mut diagnostics);
        check_hardware_calls(function, &mut diagnostics);
        if let Some(previous) = names.get(function.name.as_str()) {
            diagnostics.push(Diagnostic {
                message: format!(
                    "duplicate function `{}` (first declared at byte {})",
                    function.name, previous.start
                ),
                span: function.name_span,
                patch: None,
            });
        } else {
            names.insert(function.name.as_str(), function.name_span);
        }

        let (tokens, _) = lex(&function.body);
        let mut declarations = HashMap::new();
        let mut initialized_at = HashSet::new();
        let mut assigned = BTreeSet::new();
        for (index, token) in tokens.iter().enumerate() {
            if token.text == "let" {
                let mut name_index = index + 1;
                let already_mutable =
                    tokens.get(name_index).map(|token| token.text.as_str()) == Some("mut");
                if already_mutable {
                    name_index += 1;
                }
                if let Some(name) = tokens
                    .get(name_index)
                    .filter(|token| token.kind == TokenKind::Identifier)
                {
                    if !already_mutable {
                        declarations.insert(name.text.clone(), token.span);
                    }
                    initialized_at.insert(name_index);
                }
            }
            if token.kind == TokenKind::Identifier
                && !initialized_at.contains(&index)
                && tokens.get(index + 1).is_some_and(|next| {
                    matches!(next.text.as_str(), "=" | "+=" | "-=" | "*=" | "/=" | "%=")
                })
            {
                assigned.insert(token.text.clone());
            }
        }
        for name in assigned {
            if let Some(span) = declarations.get(&name) {
                let absolute = Span {
                    start: function.body_span.start + span.start,
                    end: function.body_span.start + span.end,
                };
                diagnostics.push(Diagnostic {
                    message: format!(
                        "`{name}` is assigned after declaration; Arrow will infer mutability"
                    ),
                    span: absolute,
                    patch: Some(CodePatch {
                        span: absolute,
                        replacement: "let mut".into(),
                        explanation: format!("mark `{name}` mutable for Rust code generation"),
                    }),
                });
            }
        }

        diagnostics.extend(
            crate::ownership::check(function)
                .into_iter()
                .map(|error| Diagnostic {
                    message: error.message,
                    span: error.span,
                    patch: error.patch.map(|patch| CodePatch {
                        span: patch.span,
                        replacement: patch.replacement,
                        explanation: patch.explanation,
                    }),
                }),
        );
    }
    diagnostics
}
fn check_regions_intervals(program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    for function in &program.functions {
        let (tokens, _) = lex(&function.body);
        let span_of = |tok: &crate::lexer::Token| Span {
            start: function.body_span.start + tok.span.start,
            end: function.body_span.start + tok.span.end,
        };
        let mut bound: HashMap<String, usize> = HashMap::new();
        let mut i = 0usize;
        while i < tokens.len() {
            if tokens[i].text == "region" {
                let mut j = i + 1;
                while j < tokens.len() && tokens[j].text != "{" {
                    j += 1;
                }
                if j < tokens.len() {
                    if let Some((close, _)) = matching_delimiter(&tokens, j, "{", "}") {
                        let mut k = j + 1;
                        while k < close {
                            if tokens[k].text == "let" {
                                let mut m = k + 1;
                                if tokens.get(m).map(|x| x.text.as_str()) == Some("mut") {
                                    m += 1;
                                }
                                if let Some(nm) = tokens
                                    .get(m)
                                    .filter(|x| x.kind == TokenKind::Identifier)
                                    .cloned()
                                {
                                    let mut q = m + 1;
                                    while q < close
                                        && tokens[q].text != "="
                                        && tokens[q].text != ";"
                                    {
                                        q += 1;
                                    }
                                    let mut is_alloc = false;
                                    if q < close && tokens[q].text == "=" {
                                        let mut r = q + 1;
                                        while r < close && tokens[r].text != ";" {
                                            if matches!(
                                                tokens[r].text.as_str(),
                                                "vec_new" | "range_vec" | "tensor_new"
                                            ) {
                                                is_alloc = true;
                                            }
                                            r += 1;
                                        }
                                    }
                                    if is_alloc {
                                        bound.insert(nm.text.clone(), close);
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
            i += 1;
        }
        for (idx, tok) in tokens.iter().enumerate() {
            let Some(&close) = bound.get(&tok.text) else {
                continue;
            };
            let prev = if idx > 0 {
                tokens[idx - 1].text.as_str()
            } else {
                ""
            };
            if idx > close && prev == "return" {
                diagnostics.push(Diagnostic {
                    message: format!(
                        "region lifetime: handle `{}` escapes its owning region via `return`",
                        tok.text
                    ),
                    span: span_of(tok),
                    patch: None,
                });
            }
        }
        check_intervals(function, &tokens, &span_of, diagnostics);
    }
}

/// exhaustive-`match` check. Every `match` over an enum value must cover
/// every declared variant of that enum, or end in a `_` wildcard arm. A
/// non-exhaustive match is a hard diagnostic (patch: `None`, so `check`/`run`
/// fail) positioned at the `match` keyword.
fn check_intervals(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    span_of: &dyn Fn(&crate::lexer::Token) -> Span,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let _ = function;
    let mut intervals: HashMap<String, (i64, i64)> = HashMap::new();
    let mut arr_len: HashMap<String, i64> = HashMap::new();
    let mut j = 0usize;
    while j < tokens.len() {
        if tokens[j].text == "let" {
            let mut m = j + 1;
            if tokens.get(m).map(|x| x.text.as_str()) == Some("mut") {
                m += 1;
            }
            if let Some(nm) = tokens
                .get(m)
                .filter(|x| x.kind == TokenKind::Identifier)
                .cloned()
            {
                let mut q = m + 1;
                while q < tokens.len() && tokens[q].text != "=" && tokens[q].text != ";" {
                    q += 1;
                }
                if q < tokens.len() && tokens[q].text == "=" {
                    if tokens.get(q + 1).map(|x| x.text.as_str()) == Some("[") {
                        if let Some((close, _)) = matching_delimiter(tokens, q + 1, "[", "]") {
                            arr_len.insert(
                                nm.text.clone(),
                                count_arguments(&tokens[q + 2..close]) as i64,
                            );
                        }
                    } else if let Some(v) =
                        tokens.get(q + 1).filter(|x| x.kind == TokenKind::Number)
                    {
                        if let Ok(n) = v.text.replace('_', "").parse::<i64>() {
                            intervals.insert(nm.text.clone(), (n, n));
                        }
                    }
                }
            }
        }
        if tokens[j].text == "for" {
            let var = tokens
                .get(j + 1)
                .filter(|x| x.kind == TokenKind::Identifier)
                .map(|x| x.text.clone());
            let mut k = j + 1;
            while k < tokens.len() && tokens[k].text != "{" && k < j + 14 {
                k += 1;
            }
            if let Some(v) = var {
                let end = k.min(tokens.len().saturating_sub(1));
                let nums: Vec<i64> = tokens[j..=end]
                    .iter()
                    .filter(|x| x.kind == TokenKind::Number)
                    .filter_map(|x| x.text.replace('_', "").parse::<i64>().ok())
                    .collect();
                if nums.len() >= 2 {
                    intervals.insert(v, (nums[0], nums[1] - 1));
                }
            }
        }
        j += 1;
    }
    let mut k = 0usize;
    while k < tokens.len() {
        if tokens[k].text == "[" && k >= 1 && tokens[k - 1].kind == TokenKind::Identifier {
            let arr_name = tokens[k - 1].text.clone();
            if let Some(&len) = arr_len.get(&arr_name) {
                if let Some(idx_tok) = tokens.get(k + 1).cloned() {
                    if idx_tok.kind == TokenKind::Number {
                        if let Ok(v) = idx_tok.text.replace('_', "").parse::<i64>() {
                            if v < 0 || v >= len {
                                diagnostics.push(Diagnostic { message: format!("interval analysis: index {} provably out of bounds for `{}` (len {})", v, arr_name, len), span: span_of(&idx_tok), patch: None });
                            }
                        }
                    } else if idx_tok.kind == TokenKind::Identifier {
                        if let Some(&(lo, hi)) = intervals.get(&idx_tok.text) {
                            if lo < 0 || hi >= len {
                                diagnostics.push(Diagnostic { message: format!("interval analysis: index `{}` interval [{}, {}] may exceed bounds of `{}` (len {})", idx_tok.text, lo, hi, arr_name, len), span: span_of(&idx_tok), patch: None });
                            }
                        }
                    }
                }
            }
        }
        k += 1;
    }
}
fn check_enums_match(program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    let enums: HashMap<&str, Vec<&str>> = program
        .types
        .iter()
        .filter(|t| t.kind == crate::ast::TypeKind::Enum)
        .map(|t| {
            (
                t.name.as_str(),
                t.variants.iter().map(|v| v.name.as_str()).collect(),
            )
        })
        .collect();
    if enums.is_empty() {
        return;
    }
    // Variant-name -> enum-name (for pattern lookup).
    let mut variant_owner: HashMap<&str, &str> = HashMap::new();
    for (ename, vs) in &enums {
        for v in vs {
            variant_owner.entry(v).or_insert(ename);
        }
    }
    for function in &program.functions {
        let (tokens, _) = lex(&function.body);
        let mut i = 0usize;
        while i < tokens.len() {
            if tokens[i].text != "match" {
                i += 1;
                continue;
            }
            let match_span = Span {
                start: function.body_span.start + tokens[i].span.start,
                end: function.body_span.start + tokens[i].span.end,
            };
            // Scrutinee: `match <expr> {` -- the enum is inferred from the
            // first pattern arm's variant (or a `Enum::Variant` qualifier).
            let mut j = i + 1;
            let mut depth = 0isize;
            while j < tokens.len() {
                match tokens[j].text.as_str() {
                    "(" | "[" => depth += 1,
                    ")" | "]" => depth -= 1,
                    "{" if depth == 0 => break,
                    _ => {}
                }
                j += 1;
            }
            if j >= tokens.len() {
                break;
            }
            let Some((close, _)) = matching_delimiter(&tokens, j, "{", "}") else {
                break;
            };
            // Collect arm patterns: identifiers/qualified variants at the
            // start of each arm (right after `{` or after a `}` that closed
            // an arm block), plus a `_` wildcard marker.
            let mut covered: HashSet<String> = HashSet::new();
            let mut has_wildcard = false;
            let mut enum_name: Option<String> = None;
            let mut at_arm_start = true;
            let mut after_fat_arrow = false;
            let mut inner_depth = 0usize;
            let mut paren_depth = 0usize;
            let body = &tokens[j + 1..close];
            let mut bi = 0usize;
            while bi < body.len() {
                let t = &body[bi];
                if inner_depth > 0 {
                    match t.text.as_str() {
                        "{" => inner_depth += 1,
                        "}" => {
                            inner_depth -= 1;
                            if inner_depth == 0 {
                                // The `}` that closed an arm block: the next
                                // pattern starts a new arm.
                                at_arm_start = true;
                                after_fat_arrow = false;
                            }
                        }
                        _ => {}
                    }
                    bi += 1;
                    continue;
                }
                match t.text.as_str() {
                    "{" => {
                        inner_depth = 1;
                        after_fat_arrow = false;
                        bi += 1;
                        continue;
                    }
                    "}" => {
                        at_arm_start = true;
                        bi += 1;
                        continue;
                    }
                    "=>" => {
                        at_arm_start = false;
                        after_fat_arrow = true;
                        bi += 1;
                        continue;
                    }
                    "(" | "[" => paren_depth += 1,
                    ")" | "]" => paren_depth = paren_depth.saturating_sub(1),
                    "," if paren_depth == 0 && after_fat_arrow => {
                        at_arm_start = true;
                        after_fat_arrow = false;
                        bi += 1;
                        continue;
                    }
                    _ => {}
                }
                if at_arm_start && t.kind == TokenKind::Identifier {
                    // Qualified pattern `Enum::Variant`?
                    let qualified = body.get(bi + 1).map(|x| x.text.as_str()) == Some("::")
                        && body.get(bi + 2).map(|x| &x.kind) == Some(&TokenKind::Identifier);
                    let pat_name: &str = if qualified {
                        body[bi + 2].text.as_str()
                    } else {
                        t.text.as_str()
                    };
                    if pat_name == "_" {
                        has_wildcard = true;
                    } else {
                        covered.insert(pat_name.to_string());
                        if enum_name.is_none() {
                            if let Some(owner) = variant_owner.get(pat_name) {
                                enum_name = Some((*owner).to_string());
                            }
                        }
                    }
                    at_arm_start = false;
                    bi += if qualified { 3 } else { 1 };
                    continue;
                }
                bi += 1;
            }
            if let Some(ename) = &enum_name {
                if let Some(all) = enums.get(ename.as_str()) {
                    if !has_wildcard {
                        let missing: Vec<&str> = all
                            .iter()
                            .filter(|v| !covered.contains(**v))
                            .copied()
                            .collect();
                        if !missing.is_empty() {
                            diagnostics.push(Diagnostic {
 message: format!(
 "non-exhaustive match on `{ename}`: missing variant(s) {} (add arms or a `_` wildcard)",
 missing.join(", ")
 ),
 span: match_span,
 patch: None,
 });
                        }
                    }
                }
            }
            i = close + 1;
        }
    }
}

/// `@pure` effect check. A `@pure` function's body must be free of
/// observable effects: no `println!`, no calls to non-`@pure` functions
/// (pure builtin helpers exempted), no mutating collection builtins, and no
/// assignments to variables declared outside the function (params/locals
/// are fine). Violations are hard diagnostics at the offending token.
fn check_pure_functions(program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    let pure_names: HashSet<&str> = program
        .functions
        .iter()
        .filter(|f| f.attributes.iter().any(|a| a.name == "pure"))
        .map(|f| f.name.as_str())
        .collect();
    if pure_names.is_empty() {
        return;
    }
    // Builtins with no observable effect are allowed inside @pure bodies.
    const PURE_BUILTINS: &[&str] = &[
        "str_len",
        "str_eq",
        "str_at",
        "str_to_int",
        "str_from_int",
        "str_concat",
        "vec_len",
        "vec_get",
        "vec_sum",
        "vec_reduce_max",
    ];
    // Mutating / impure builtins are never allowed.
    const IMPURE_BUILTINS: &[&str] = &[
        "println",
        "println!",
        "vec_push",
        "vec_set",
        "vec_free",
        "vec_map_mul",
        "vec_filter_gt",
        "range_vec",
        "vec_with_capacity",
        "vec_range",
        "str_print_id",
        "str_print_with_num",
    ];
    for function in &program.functions {
        if !function.attributes.iter().any(|a| a.name == "pure") {
            continue;
        }
        let (tokens, _) = lex(&function.body);
        // Local names: params + let-bound names in this body.
        let mut locals: HashSet<String> = HashSet::new();
        for p in &function.parameters {
            let head = p
                .text
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("mut ")
                .trim();
            if !head.is_empty() {
                locals.insert(head.to_string());
            }
        }
        for (i, t) in tokens.iter().enumerate() {
            if t.text == "let" {
                let mut j = i + 1;
                if tokens.get(j).map(|x| x.text.as_str()) == Some("mut") {
                    j += 1;
                }
                if let Some(n) = tokens.get(j).filter(|x| x.kind == TokenKind::Identifier) {
                    locals.insert(n.text.clone());
                }
            }
        }
        let span_of = |tok: &crate::lexer::Token| Span {
            start: function.body_span.start + tok.span.start,
            end: function.body_span.start + tok.span.end,
        };
        for (i, t) in tokens.iter().enumerate() {
            // println! is an effect.
            if t.text == "println!" || t.text == "println" {
                diagnostics.push(Diagnostic {
 message: format!("`@{}` effect check: `@pure` function `{}` must not perform I/O (`println!`)", "pure", function.name),
 span: span_of(t),
 patch: None,
 });
                continue;
            }
            if t.kind != TokenKind::Identifier {
                continue;
            }
            let next = tokens.get(i + 1).map(|x| x.text.as_str()).unwrap_or("");
            let is_call = next == "(";
            if is_call {
                if IMPURE_BUILTINS.contains(&t.text.as_str()) {
                    diagnostics.push(Diagnostic {
                        message: format!(
                            "`@pure` function `{}` must not call impure builtin `{}`",
                            function.name, t.text
                        ),
                        span: span_of(t),
                        patch: None,
                    });
                } else if !pure_names.contains(t.text.as_str())
                    && !PURE_BUILTINS.contains(&t.text.as_str())
                    && !matches!(t.text.as_str(), "if" | "while" | "for" | "match")
                {
                    // Unknown/self calls: recursion to a pure function is
                    // fine (`pure_names` contains self); calls to plain
                    // functions are effects by default.
                    diagnostics.push(Diagnostic {
                        message: format!(
                            "`@pure` function `{}` must not call non-pure function `{}`",
                            function.name, t.text
                        ),
                        span: span_of(t),
                        patch: None,
                    });
                }
                continue;
            }
            // Assignment to a non-local is an effect (globals/hardware).
            if matches!(next, "=" | "+=" | "-=" | "*=" | "/=" | "%=") && !locals.contains(&t.text) {
                diagnostics.push(Diagnostic {
                    message: format!(
                        "`@pure` function `{}` must not assign to non-local `{}`",
                        function.name, t.text
                    ),
                    span: span_of(t),
                    patch: None,
                });
            }
        }
    }
}

fn check_integer_widths(source: &str, diagnostics: &mut Vec<Diagnostic>) {
    let (tokens, _) = lex(source);
    for (index, token) in tokens.iter().enumerate() {
        if token.kind != TokenKind::Identifier {
            continue;
        }
        let Some((&prefix, digits)) = token.text.as_bytes().split_first() else {
            continue;
        };
        if !matches!(prefix, b'i' | b'u')
            || digits.is_empty()
            || !digits.iter().all(u8::is_ascii_digit)
        {
            continue;
        }
        let type_position = index
            .checked_sub(1)
            .and_then(|previous| tokens.get(previous))
            .is_some_and(|previous| {
                matches!(previous.text.as_str(), ":" | "<" | "[" | "as" | "->" | ",")
            });
        if !type_position {
            continue;
        }
        let width = std::str::from_utf8(digits)
            .ok()
            .and_then(|digits| digits.parse::<u16>().ok());
        if !matches!(width, Some(1..=64)) {
            diagnostics.push(Diagnostic {
                message: format!(
                    "integer type `{}` must have a width from 1 through 64",
                    token.text
                ),
                span: token.span,
                patch: None,
            });
        }
    }
}

fn check_attributes(
    attributes: &[crate::ast::Attribute],
    type_kind: Option<crate::ast::TypeKind>,
    is_function: bool,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut has_packed = false;
    let mut has_align = false;
    for attribute in attributes {
        let valid = match attribute.name.as_str() {
            "packed" => {
                has_packed = true;
                !is_function
                    && type_kind == Some(crate::ast::TypeKind::Struct)
                    && attribute.arguments.is_none()
            }
            "align" => {
                has_align = true;
                let align = attribute
                    .arguments
                    .as_deref()
                    .and_then(|value| value.trim().parse::<u32>().ok());
                !is_function
                    && type_kind == Some(crate::ast::TypeKind::Struct)
                    && align.is_some_and(|value| value.is_power_of_two() && value <= 4096)
            }
            "inline" => {
                is_function
                    && matches!(
                        attribute.arguments.as_deref().map(str::trim),
                        None | Some("always" | "never")
                    )
            }
            // @pure marks a function effect-free (checked separately).
            // @autodiff requests a generated gradient twin.
            // @fuse/@soa/@interrupt/@watchdog/@supervisor/@cImport/
            // @mpu_region/@dma_buffer/@test/@replayable lower natively.
            "pure" | "autodiff" | "fuse" | "soa" | "replayable" | "test" => {
                is_function && attribute.arguments.is_none()
            }
            // @gpu dispatches the function's parallel loops onto the
            // probed GPU/SIMD dispatcher (see emit_gpu.rs / emit-gpu).
            "gpu" => is_function && attribute.arguments.is_none(),
            "watchdog" | "interrupt" | "supervisor" | "mpu_region" | "dma_buffer" => {
                is_function
                    && attribute
                        .arguments
                        .as_deref()
                        .is_some_and(|a| !a.trim().is_empty())
            }
            "cImport" => {
                is_function
                    && attribute
                        .arguments
                        .as_deref()
                        .is_some_and(|a| a.contains("\".h\"") || a.contains(".h"))
            }
            // ArrowGuard annotations (validated in depth by
            // `check_arrowguard`; here we only gate placement/arity).
            "auto_tune" | "determinism" | "synthesize" => {
                is_function && attribute.arguments.is_none()
            }
            "thermal_budget" => {
                is_function
                    && attribute.arguments.as_deref().is_some_and(|a| {
                        let a = a.trim();
                        !a.is_empty() && a.contains("max_mj")
                    })
            }
            "budget" => {
                is_function
                    && attribute.arguments.as_deref().is_some_and(|a| {
                        let a = a.trim();
                        a.contains("max_bytes") || a.contains("max_ops")
                    })
            }
            "safe_only" => is_function,
            "contract" => {
                is_function
                    && attribute
                        .arguments
                        .as_deref()
                        .is_some_and(|a| a.contains("requires:") || a.contains("ensures:"))
            }
            "self_heal" => {
                is_function
                    && attribute.arguments.as_deref().is_some_and(|a| {
                        a.contains("retries")
                            && a.split('=')
                                .nth(1)
                                .map(|v| {
                                    v.trim()
                                        .trim_end_matches(|c: char| !c.is_ascii_digit())
                                        .parse::<i64>()
                                        .unwrap_or(-1)
                                })
                                .unwrap_or(-1)
                                >= 0
                    })
            }
            "units" => {
                // @units(m|s|kg|...) annotates a variable/parameter
                // declaration: `let d = x @units(m);` or a typed function
                // parameter suffix handled in check_arrowguard. As an item
                // attribute it is only valid on functions (single-unit
                // functions) ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÂ¢Ã¢â€šÂ¬Ã‚Â per-variable forms are statement-level.
                is_function
                    && attribute.arguments.as_deref().is_some_and(|a| {
                        let u = a.trim();
                        !u.is_empty() && u.chars().all(|c| c.is_ascii_alphabetic())
                    })
            }
            "tainted" => {
                // Statement-level `@tainted` on a `let` is checked in
                // check_arrowguard; as an item attribute it marks a whole
                // function tainted-source.
                is_function && attribute.arguments.is_none()
            }
            "noinline" | "cold" => is_function && attribute.arguments.is_none(),
            "pin_core" => {
                is_function
                    && attribute
                        .arguments
                        .as_deref()
                        .and_then(|value| value.trim().parse::<u32>().ok())
                        .is_some()
            }
            _ => false,
        };
        if !valid {
            diagnostics.push(Diagnostic {
                message: if attribute.name == "align" {
                    "`@align` requires a power-of-two alignment from 1 through 4096".into()
                } else {
                    format!(
                        "unsupported or invalid `@{}` attribute for this declaration",
                        attribute.name
                    )
                },
                span: attribute.span,
                patch: None,
            });
        }
    }
    if has_packed && has_align {
        if let Some(attribute) = attributes
            .iter()
            .find(|attribute| attribute.name == "align")
        {
            diagnostics.push(Diagnostic {
                message: "`@packed` and `@align` cannot be combined".into(),
                span: attribute.span,
                patch: None,
            });
        }
    }
}

fn check_hardware_calls(function: &crate::ast::Function, diagnostics: &mut Vec<Diagnostic>) {
    let (tokens, _) = lex(&function.body);
    for (index, token) in tokens.iter().enumerate() {
        if token.text != "@" {
            continue;
        }
        let Some(name) = tokens.get(index + 1) else {
            continue;
        };
        if !matches!(
            name.text.as_str(),
            // statement-level annotations are not hardware intrinsics:
            // `@pure { ... }` blocks and `@units(u)`/`@tainted` declaration
            // suffixes are validated by check_arrowguard instead.
            "stream_store"
                | "prefetch_l1"
                | "prefetch_l2"
                | "likely"
                | "unlikely"
                | "pure"
                | "units"
                | "tainted"
        ) {
            diagnostics.push(Diagnostic {
                message: format!("unknown `@{}` intrinsic", name.text),
                span: Span {
                    start: function.body_span.start + token.span.start,
                    end: function.body_span.start + name.span.end,
                },
                patch: None,
            });
            continue;
        }
        // statement annotations are validated by check_arrowguard, not
        // as call-form intrinsics.
        if matches!(name.text.as_str(), "pure" | "units" | "tainted") {
            continue;
        }
        let argument_open = index + 2;
        let is_call = tokens.get(argument_open).map(|token| token.text.as_str()) == Some("(");
        let expected_args = if name.text == "stream_store" { 2 } else { 1 };
        let valid = if !is_call {
            false
        } else if let Some((close, _)) = matching_delimiter(&tokens, argument_open, "(", ")") {
            count_arguments(&tokens[argument_open + 1..close]) == expected_args
        } else {
            false
        };
        if !valid {
            diagnostics.push(Diagnostic {
                message: format!("invalid `@{}` intrinsic arguments", name.text),
                span: Span {
                    start: function.body_span.start + token.span.start,
                    end: function.body_span.start + name.span.end,
                },
                patch: None,
            });
        }
    }
}

fn count_arguments(tokens: &[crate::lexer::Token]) -> usize {
    if tokens.is_empty() {
        return 0;
    }
    let mut count = 1;
    let mut depths = [0usize; 3];
    for token in tokens {
        match token.text.as_str() {
            "(" => depths[0] += 1,
            ")" => depths[0] = depths[0].saturating_sub(1),
            "[" => depths[1] += 1,
            "]" => depths[1] = depths[1].saturating_sub(1),
            "{" => depths[2] += 1,
            "}" => depths[2] = depths[2].saturating_sub(1),
            "," if depths.iter().all(|depth| *depth == 0) => count += 1,
            _ => {}
        }
    }
    count
}

fn matching_delimiter(
    tokens: &[crate::lexer::Token],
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

// 3ArrowGuard 12X -----------------------------------------------------

/// Parse `key = value` integer pairs out of an attribute argument string.
fn ag_attr_ints(args: &str) -> HashMap<String, i64> {
    let mut out = HashMap::new();
    for part in args.split(',') {
        let part = part.trim();
        if let Some(eq) = part.find('=') {
            let k = part[..eq].trim().to_string();
            let vraw = part[eq + 1..].trim();
            let digits: String = vraw
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '-')
                .collect();
            if let Ok(v) = digits.parse::<i64>() {
                out.insert(k, v);
            }
        } else if let Ok(v) = part.parse::<i64>() {
            out.insert(String::new(), v);
        }
    }
    out
}

/// Static cost estimate for one function body: (est_ops, est_bytes).
/// est_ops: token count weighted by literal loop trip counts (nested
/// loops multiply, capped). est_bytes: 8 * literal size of
/// vec/range/tensor allocations with literal sizes.
fn ag_estimate(tokens: &[crate::lexer::Token]) -> (i64, i64) {
    fn loop_bound(tokens: &[crate::lexer::Token], for_idx: usize) -> i64 {
        let mut nums: Vec<i64> = Vec::new();
        let mut j = for_idx + 1;
        let mut seen_range = false;
        while j < tokens.len() && j < for_idx + 12 {
            let t = &tokens[j];
            if t.text == ".." || t.text == "..=" {
                seen_range = true;
            } else if seen_range && t.text == "{" {
                break;
            } else if t.kind == TokenKind::Number {
                if let Ok(n) = t.text.replace('_', "").parse::<i64>() {
                    nums.push(n);
                }
            }
            j += 1;
        }
        if nums.len() >= 2 {
            (nums[1] - nums[0]).max(0)
        } else {
            10
        }
    }
    let mut mult: i64 = 1;
    for i in 0..tokens.len() {
        if tokens[i].text == "for" {
            mult = mult
                .saturating_mul(loop_bound(tokens, i).max(1))
                .min(1_000_000_000);
        } else if tokens[i].text == "while" {
            mult = mult.saturating_mul(10).min(1_000_000_000);
        }
    }
    let ops = (tokens.len() as i64).saturating_mul(mult);
    let mut bytes: i64 = 0;
    for i in 0..tokens.len() {
        if matches!(tokens[i].text.as_str(), "range_vec" | "tensor_new")
            && tokens.get(i + 1).map(|t| t.text.as_str()) == Some("(")
        {
            if let Some(arg) = tokens.get(i + 2) {
                if let Ok(n) = arg.text.replace('_', "").parse::<i64>() {
                    bytes = bytes.saturating_add(n.saturating_mul(8));
                }
            }
        }
    }
    (ops, bytes)
}

/// ArrowGuard: compile-time verifiers for the 12 annotations:
/// @units dimensional checks, @tainted/sanitize flow, @budget/@thermal
/// estimators, @determinism, and @pure statement blocks.
fn check_arrowguard(_source: &str, program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    const NONDET: &[&str] = &["clock_ns", "bench_30m", "window_3d"];
    for function in &program.functions {
        let (tokens, _) = lex(&function.body);
        let span_of = |tok: &crate::lexer::Token| Span {
            start: function.body_span.start + tok.span.start,
            end: function.body_span.start + tok.span.end,
        };
        let has_attr = |n: &str| function.attributes.iter().any(|a| a.name == n);
        let attr_args = |n: &str| -> String {
            function
                .attributes
                .iter()
                .find(|a| a.name == n)
                .and_then(|a| a.arguments.clone())
                .unwrap_or_default()
        };
        let attr_span = |n: &str| -> Span {
            function
                .attributes
                .iter()
                .find(|a| a.name == n)
                .map(|a| a.span)
                .unwrap_or(function.name_span)
        };
        ag_budget(function, &tokens, diagnostics, &attr_args, &attr_span);
        if has_attr("determinism") {
            ag_determinism(function, &tokens, diagnostics, &span_of, NONDET);
        }
        ag_units(function, &tokens, diagnostics, &span_of);
        ag_taint(function, &tokens, diagnostics, &span_of);
        ag_pure_blocks(function, &tokens, diagnostics, &span_of);
    }
}

fn ag_budget(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    diagnostics: &mut Vec<Diagnostic>,
    attr_args: &dyn Fn(&str) -> String,
    attr_span: &dyn Fn(&str) -> Span,
) {
    let want_budget = function.attributes.iter().any(|a| a.name == "budget");
    let want_thermal = function
        .attributes
        .iter()
        .any(|a| a.name == "thermal_budget");
    if !want_budget && !want_thermal {
        return;
    }
    let (est_ops, est_bytes) = ag_estimate(tokens);
    if want_budget {
        let kv = ag_attr_ints(&attr_args("budget"));
        let aspan = attr_span("budget");
        if let Some(&mx) = kv.get("max_ops") {
            if est_ops > mx {
                diagnostics.push(Diagnostic {
                    message: format!(
                        "@budget: function `{}` estimated {} ops exceeds max_ops {}",
                        function.name, est_ops, mx
                    ),
                    span: aspan,
                    patch: None,
                });
            }
        }
        if let Some(&mb) = kv.get("max_bytes") {
            if est_bytes > mb {
                diagnostics.push(Diagnostic {
                    message: format!(
                        "@budget: function `{}` estimated {} alloc bytes exceeds max_bytes {}",
                        function.name, est_bytes, mb
                    ),
                    span: aspan,
                    patch: None,
                });
            }
        }
    }
    if want_thermal {
        let kv = ag_attr_ints(&attr_args("thermal_budget"));
        let simd_ops = tokens
            .iter()
            .filter(|t| {
                matches!(
                    t.text.as_str(),
                    "tensor_matmul"
                        | "vec_map_mul"
                        | "vec_sum"
                        | "fma"
                        | "splat_f32x4"
                        | "splat_f32x8"
                )
            })
            .count() as i64;
        let est_mj = est_ops.saturating_add(simd_ops);
        if let Some(&mx) = kv.get("max_mj") {
            if est_mj > mx {
                diagnostics.push(Diagnostic {
 message: format!("@thermal_budget: function `{}` estimated {} mJ exceeds max_mj {} (thermal overrun)", function.name, est_mj, mx),
 span: attr_span("thermal_budget"), patch: None,
 });
            }
        }
    }
}

fn ag_determinism(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    diagnostics: &mut Vec<Diagnostic>,
    span_of: &dyn Fn(&crate::lexer::Token) -> Span,
    nondet: &[&str],
) {
    let mut locals: HashSet<String> = HashSet::new();
    for p in &function.parameters {
        let head = p
            .text
            .split(':')
            .next()
            .unwrap_or("")
            .trim()
            .trim_start_matches("mut ")
            .trim();
        if !head.is_empty() {
            locals.insert(head.to_string());
        }
    }
    for (i, t) in tokens.iter().enumerate() {
        if t.text == "let" {
            let mut j = i + 1;
            if tokens.get(j).map(|x| x.text.as_str()) == Some("mut") {
                j += 1;
            }
            if let Some(n) = tokens.get(j).filter(|x| x.kind == TokenKind::Identifier) {
                locals.insert(n.text.clone());
            }
        }
    }
    for (i, t) in tokens.iter().enumerate() {
        if t.kind != TokenKind::Identifier {
            continue;
        }
        let next = tokens.get(i + 1).map(|x| x.text.as_str()).unwrap_or("");
        if next == "(" && nondet.contains(&t.text.as_str()) {
            diagnostics.push(Diagnostic {
                message: format!(
                    "@determinism: function `{}` calls non-deterministic builtin `{}`",
                    function.name, t.text
                ),
                span: span_of(t),
                patch: None,
            });
        } else if matches!(next, "=" | "+=" | "-=" | "*=" | "/=" | "%=")
            && !locals.contains(&t.text)
        {
            diagnostics.push(Diagnostic {
                message: format!(
                    "@determinism: function `{}` assigns non-local `{}` (shared-state mutation)",
                    function.name, t.text
                ),
                span: span_of(t),
                patch: None,
            });
        }
    }
}
/// `@units(u)`: dimensional tracking. Units attach via parameter
/// suffixes (`d: i64 @units(m)`) and let suffixes (`let t: i64 @units(s)`
/// or trailing `... @units(s);`). `+`/`-` between differing units is a
/// hard diagnostic; `*`/`/` dimensionality is out of scope (documented).
fn ag_units(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    diagnostics: &mut Vec<Diagnostic>,
    span_of: &dyn Fn(&crate::lexer::Token) -> Span,
) {
    let mut units: HashMap<String, String> = HashMap::new();
    for p in &function.parameters {
        let text = p.text.trim();
        if let Some((nm, ty)) = text.split_once(':') {
            let name = nm.trim().trim_start_matches("mut ").trim().to_string();
            let ty = ty.trim();
            if let Some(at) = ty.find("@units") {
                let rest = &ty[at..];
                if let Some(o) = rest.find('(') {
                    if let Some(c) = rest[o..].find(')') {
                        units.insert(name, rest[o + 1..o + c].trim().to_string());
                    }
                }
            }
        }
    }
    if let Some(attr) = function.attributes.iter().find(|a| a.name == "units") {
        if let Some(u) = attr.arguments.as_deref().map(|s| s.trim().to_string()) {
            if let Some(first) = function.parameters.first() {
                let name = first
                    .text
                    .split(':')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .trim_start_matches("mut ")
                    .trim()
                    .to_string();
                if !name.is_empty() && !units.contains_key(&name) {
                    units.insert(name, u);
                }
            }
        }
    }
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i].text == "let" {
            let mut j = i + 1;
            if tokens.get(j).map(|x| x.text.as_str()) == Some("mut") {
                j += 1;
            }
            if let Some(nm) = tokens
                .get(j)
                .filter(|x| x.kind == TokenKind::Identifier)
                .cloned()
            {
                let mut k = j;
                while k < tokens.len() && tokens[k].text != ";" {
                    if tokens[k].text == "@"
                        && tokens.get(k + 1).map(|x| x.text.as_str()) == Some("units")
                        && tokens.get(k + 2).map(|x| x.text.as_str()) == Some("(")
                    {
                        if let Some(u) = tokens.get(k + 3) {
                            units.insert(nm.text.clone(), u.text.clone());
                        }
                        break;
                    }
                    k += 1;
                }
            }
        }
        i += 1;
    }
    if units.is_empty() {
        return;
    }
    for i in 1..tokens.len() {
        if tokens[i].text == "+" || tokens[i].text == "-" {
            if i + 1 >= tokens.len() {
                continue;
            }
            let l = &tokens[i - 1];
            let r = &tokens[i + 1];
            if l.kind == TokenKind::Identifier && r.kind == TokenKind::Identifier {
                if let (Some(a), Some(b)) = (units.get(&l.text), units.get(&r.text)) {
                    if a != b {
                        diagnostics.push(Diagnostic {
 message: format!("@units: cannot {} `{}` ({}) and `{}` ({}) ÃƒÂ¢Ã¢â€šÂ¬Ã¢â‚¬Â mismatched dimensions", if tokens[i].text == "+" { "add" } else { "subtract" }, l.text, a, r.text, b),
 span: span_of(&tokens[i]), patch: None,
 });
                    }
                }
            }
        }
    }
}

/// `@tainted`/`sanitize(x)`: taint sources are `@tainted`-annotated
/// declarations; taint propagates through copies/assignments except when
/// wrapped in `sanitize(...)`. Passing a tainted value to the `save_score`
/// sink without `sanitize()` is a hard diagnostic.
fn ag_taint(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    diagnostics: &mut Vec<Diagnostic>,
    span_of: &dyn Fn(&crate::lexer::Token) -> Span,
) {
    let mut tainted: HashSet<String> = HashSet::new();
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i].text == "let" {
            let mut j = i + 1;
            if tokens.get(j).map(|x| x.text.as_str()) == Some("mut") {
                j += 1;
            }
            if let Some(nm) = tokens
                .get(j)
                .filter(|x| x.kind == TokenKind::Identifier)
                .cloned()
            {
                let mut k = j + 1;
                let mut depth = 0i32;
                let mut is_taint = false;
                while k < tokens.len() {
                    match tokens[k].text.as_str() {
                        "(" | "[" | "{" => depth += 1,
                        ")" | "]" => depth -= 1,
                        ";" if depth == 0 => break,
                        _ => {}
                    }
                    if tokens[k].text == "@"
                        && tokens.get(k + 1).map(|x| x.text.as_str()) == Some("tainted")
                    {
                        is_taint = true;
                    }
                    if tokens[k].kind == TokenKind::Identifier && tainted.contains(&tokens[k].text)
                    {
                        let prev = if k >= 1 {
                            tokens[k - 1].text.clone()
                        } else {
                            String::new()
                        };
                        if prev != "sanitize" {
                            is_taint = true;
                        }
                    }
                    k += 1;
                }
                if is_taint {
                    tainted.insert(nm.text.clone());
                }
            }
        }
        i += 1;
    }
    for i in 0..tokens.len() {
        if tokens[i].kind == TokenKind::Identifier
            && tokens.get(i + 1).map(|x| x.text.as_str()) == Some("=")
        {
            let mut k = i + 2;
            let mut depth = 0i32;
            while k < tokens.len() {
                match tokens[k].text.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" => depth -= 1,
                    ";" if depth == 0 => break,
                    _ => {}
                }
                if tokens[k].text == "@"
                    && tokens.get(k + 1).map(|x| x.text.as_str()) == Some("tainted")
                {
                    tainted.insert(tokens[i].text.clone());
                    break;
                }
                k += 1;
            }
        }
    }
    if tainted.is_empty() {
        return;
    }
    let _ = function;
    for i in 0..tokens.len() {
        if tokens[i].text == "save_score" && tokens.get(i + 1).map(|x| x.text.as_str()) == Some("(")
        {
            let j = i + 2;
            let wrapped = tokens.get(j).map(|x| x.text.as_str()) == Some("sanitize");
            if !wrapped {
                if let Some(arg) = tokens.get(j).filter(|x| x.kind == TokenKind::Identifier) {
                    if tainted.contains(&arg.text) {
                        diagnostics.push(Diagnostic {
 message: format!("@tainted: tainted value `{}` passed to save_score sink without sanitize()", arg.text),
 span: span_of(&tokens[i]),
 patch: None,
 });
                    }
                }
            }
        }
    }
}

/// `@pure { ... }` statement blocks: same effect rules as @pure
/// functions applied to the block body (I/O and impure builtins rejected;
/// multi-statement blocks and loops allowed).
fn ag_pure_blocks(
    function: &crate::ast::Function,
    tokens: &[crate::lexer::Token],
    diagnostics: &mut Vec<Diagnostic>,
    span_of: &dyn Fn(&crate::lexer::Token) -> Span,
) {
    let mut i = 0usize;
    while i < tokens.len() {
        if tokens[i].text == "@"
            && tokens.get(i + 1).map(|x| x.text.as_str()) == Some("pure")
            && tokens.get(i + 2).map(|x| x.text.as_str()) == Some("{")
        {
            if let Some((close, _)) = matching_delimiter(tokens, i + 2, "{", "}") {
                let block = &tokens[i + 3..close];
                for (j, t) in block.iter().enumerate() {
                    if t.text == "println!" || t.text == "println" {
                        diagnostics.push(Diagnostic {
                            message: format!(
                                "@pure block in `{}` must not perform I/O (`println!`)",
                                function.name
                            ),
                            span: span_of(t),
                            patch: None,
                        });
                    }
                    if t.kind == TokenKind::Identifier
                        && block.get(j + 1).map(|x| x.text.as_str()) == Some("(")
                        && matches!(
                            t.text.as_str(),
                            "save_score"
                                | "vec_push"
                                | "vec_set"
                                | "vec_free"
                                | "window_3d"
                                | "bench_30m"
                                | "load_score"
                        )
                    {
                        diagnostics.push(Diagnostic {
                            message: format!(
                                "@pure block in `{}` must not call impure builtin `{}`",
                                function.name, t.text
                            ),
                            span: span_of(t),
                            patch: None,
                        });
                    }
                }
                i = close + 1;
                continue;
            }
        }
        i += 1;
    }
}

// 3Step 3: sound compile-time bounds elimination ---------------------------

/// A record that an index access `array[index]` inside a `for` loop is
/// provably within bounds for the whole loop body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvenAccess {
    pub span: Span,
    pub array: String,
    pub length: usize,
}

/// Conservative range-proof pass.
///
/// An `array[i]` access inside `for i in 0..N { ... }` (where `N` is a literal
/// and `i` is never reassigned inside the body) is marked `ProvenInBounds` only
/// when `array` has a known fixed-size type `[T; N]`. Every other index access
/// (dynamic, mutated loop variable, runtime-sized collection) stays safe and is
/// compiled to ordinary checked indexing.
pub fn prove_for_loop_indexes(program: &Program) -> Vec<ProvenAccess> {
    let mut proven = Vec::new();
    for function in &program.functions {
        let (tokens, _) = lex(&function.body);
        let arrays = fixed_arrays(&tokens);
        let loops = for_loops(&tokens);
        for loop_spec in loops.iter() {
            let (loop_var, _, _body_start, _body_end) = loop_spec;
            let body = &tokens[loop_spec.2..loop_spec.3];
            if reassigns(body, loop_var) {
                continue;
            }
            for (index, token) in body.iter().enumerate() {
                if token.kind != crate::lexer::TokenKind::Identifier {
                    continue;
                }
                let maybe_next = body.get(index + 1);
                if maybe_next.map(|t| t.text.as_str()) != Some("[") {
                    continue;
                }
                let maybe_idx = body.get(index + 2);
                if maybe_idx.map(|t| &t.text) != Some(loop_var) {
                    continue;
                }
                let maybe_close = body.get(index + 3);
                if maybe_close.map(|t| t.text.as_str()) != Some("]") {
                    continue;
                }
                let length_opt = arrays
                    .iter()
                    .find(|(name, _)| name == token.text.as_str())
                    .map(|(_, length)| *length)
                    .filter(|length| loop_spec.1 <= *length);
                if let Some(length) = length_opt {
                    let absolute = Span {
                        start: function.body_span.start + body[index].span.start,
                        end: function.body_span.start + body[index + 3].span.end,
                    };
                    proven.push(ProvenAccess {
                        span: absolute,
                        array: token.text.clone(),
                        length,
                    });
                }
            }
        }
    }
    proven
}

/// Arrays declared as `[T; N]` with literal `N` in a function body.
fn fixed_arrays(tokens: &[crate::lexer::Token]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.text != "let" {
            continue;
        }
        let mut c = index + 1;
        while c < tokens.len() && tokens[c].text == "mut" {
            c += 1;
        }
        let Some(name) = tokens
            .get(c)
            .filter(|t| t.kind == crate::lexer::TokenKind::Identifier)
        else {
            continue;
        };
        let name = name.text.clone();
        // Type may be on next tokens: name : [ T ; N ] (lexer emits ".." never for arrays)
        // Find ':' then '[', parse N between ';' and ']'.
        let colon = tokens
            .iter()
            .enumerate()
            .skip(c + 1)
            .find(|(_, t)| t.text == ":")
            .map(|(i, _)| i);
        let Some(colon) = colon else {
            continue;
        };
        let open = tokens
            .iter()
            .enumerate()
            .skip(colon + 1)
            .find(|(_, t)| t.text == "[")
            .map(|(i, _)| i);
        let Some(open) = open else {
            continue;
        };
        let Some((close, _)) = matching_delimiter(tokens, open, "[", "]") else {
            continue;
        };
        let semi = tokens[open..close]
            .iter()
            .position(|t| t.text == ";")
            .map(|p| open + p);
        let Some(semi) = semi else {
            continue;
        };
        if let Ok(n) = tokens[semi + 1].text.parse::<usize>() {
            out.push((name, n));
        }
    }
    out
}

/// `for` loops of the shape `for VAR in 0..N { ... }` with literal bound.
/// Returns `(var, bound, body_start, body_end)` token indices.
fn for_loops(tokens: &[crate::lexer::Token]) -> Vec<(String, usize, usize, usize)> {
    let mut out = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.text != "for" {
            continue;
        }
        let var_token = tokens.get(index + 1);
        let in_token = tokens.get(index + 2);
        let zero_token = tokens.get(index + 3);
        let range_op = tokens.get(index + 4);
        let bound_token = tokens.get(index + 5);
        let brace = tokens.get(index + 6);
        if !(var_token.map(|t| t.kind == crate::lexer::TokenKind::Identifier) == Some(true)
            && in_token.map(|t| t.text.as_str()) == Some("in")
            && zero_token.map(|t| t.text.as_str()) == Some("0")
            && range_op.map(|t| t.text.as_str()) == Some("..")
            && bound_token.map(|t| t.text.parse::<usize>().is_ok()) == Some(true)
            && brace.map(|t| t.text.as_str()) == Some("{"))
        {
            continue;
        }
        let Some(bound) = bound_token.and_then(|t| t.text.parse::<usize>().ok()) else {
            continue;
        };
        let body_open = index + 6;
        let Some((body_close, _)) = matching_delimiter(tokens, body_open, "{", "}") else {
            continue;
        };
        let Some(var_token) = var_token else {
            continue;
        };
        out.push((var_token.text.clone(), bound, body_open + 1, body_close));
    }
    out
}

/// True when `VAR` is reassigned anywhere in `tokens`.
fn reassigns(body: &[crate::lexer::Token], var: &str) -> bool {
    body.windows(2).any(|w| {
        w[0].text == var && matches!(w[1].text.as_str(), "=" | "+=" | "-=" | "*=" | "/=" | "%=")
    })
}


#[allow(dead_code)]
pub fn verify_ai_safety_budget() -> bool {
    let bus = crate::neural_opt::read_global_ai_policy();
    // Guarantees arena allocation never exceeds 4 MB safety ceiling and unroll stays bounded <= 8
    bus.arena_kb <= 4096 && bus.unroll_factor <= 8
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub struct SystemSafetyAudit {
    pub arena_within_4mb: bool,
    pub unroll_within_8x: bool,
    pub stack_depth_bounded: bool,
    pub all_checks_passed: bool,
}

#[allow(dead_code)]
pub fn audit_full_system_safety(estimated_call_depth: usize) -> SystemSafetyAudit {
    let bus = crate::neural_opt::read_global_ai_policy();
    let arena_ok = bus.arena_kb <= 4096;
    let unroll_ok = bus.unroll_factor <= 8;
    let stack_ok = estimated_call_depth <= 1024;
    SystemSafetyAudit {
        arena_within_4mb: arena_ok,
        unroll_within_8x: unroll_ok,
        stack_depth_bounded: stack_ok,
        all_checks_passed: arena_ok && unroll_ok && stack_ok,
    }
}


fn check_static_contracts(program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    use crate::lexer::TokenKind;
    let mut contracts: HashMap<String, (Vec<String>, Vec<String>)> = HashMap::new();
    for func in &program.functions {
        let mut reqs = Vec::new();
        for attr in &func.attributes {
            if attr.name == "contract" {
                if let Some(args) = &attr.arguments {
                    for part in args.split(',') {
                        if let Some(rest) = part.trim().strip_prefix("requires:") {
                            reqs.push(rest.trim().to_string());
                        }
                    }
                }
            }
        }
        if !reqs.is_empty() {
            let params = func.parameters.iter().map(|p| p.text.split(':').next().unwrap_or("").trim().to_string()).collect();
            contracts.insert(func.name.clone(), (params, reqs));
        }
    }
    for func in &program.functions {
        let caller = &func.name;
        let (tokens, _) = lex(&func.body);
        let mut i = 0;
        while i < tokens.len() {
            if i + 1 < tokens.len() && (tokens[i].text == "/" || tokens[i].text == "%") && tokens[i + 1].text == "0" {
                diagnostics.push(Diagnostic {
                    message: format!("math proof error [E0801] in `{caller}`: division by zero"),
                    span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[i + 1].span.end },
                    patch: None,
                });
            }
            if i + 2 < tokens.len() && tokens[i].kind == TokenKind::Identifier && tokens[i + 1].text == "(" {
                let callee = &tokens[i].text;
                if let Some((close, _)) = matching_delimiter(&tokens, i + 1, "(", ")") {
                    let args = split_call_args(&tokens[i + 2..close]);
                    if callee == "tensor_new" {
                        if let Some(Some(dim)) = args.first() {
                            if *dim <= 0 {
                                diagnostics.push(Diagnostic {
                                    message: format!("tensor proof error [E0803] in `{caller}`: size `{dim}` must be >= 1"),
                                    span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[close].span.end },
                                    patch: None,
                                });
                            }
                        }
                    }
                    if callee == "math_integrate_simpson" && args.len() == 3 {
                        if let Some(steps) = args[2] {
                            if steps < 2 || steps % 2 != 0 {
                                diagnostics.push(Diagnostic {
                                    message: format!("calculus proof error [E0804] in `{caller}`: Simpson steps `{steps}` must be even and >= 2"),
                                    span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[close].span.end },
                                    patch: None,
                                });
                            }
                        }
                    }
                    if callee == "math_monte_carlo_pi" {
                        if let Some(Some(n)) = args.first() {
                            if *n <= 0 {
                                diagnostics.push(Diagnostic {
                                    message: format!("probability proof error [E0805] in `{caller}`: samples `{n}` must be >= 1"),
                                    span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[close].span.end },
                                    patch: None,
                                });
                            }
                        }
                    }
                    if let Some((params, reqs)) = contracts.get(callee) {
                        if args.len() == params.len() {
                            let mut env = HashMap::new();
                            for (p, v) in params.iter().zip(args.iter()) {
                                if let Some(val) = v { env.insert(p.as_str(), *val); }
                            }
                            for req in reqs {
                                if let Some((false, det)) = eval_contract_rel_dyn(req, &env) {
                                    diagnostics.push(Diagnostic {
                                        message: format!("contract violation in `{callee}`: `{req}` evaluated to `{det}` (false)\n        = help: fix arguments in `{caller}` calling `{callee}()`"),
                                        span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[close].span.end },
                                        patch: None,
                                    });
                                }
                            }
                        }
                    }
                }
            }
            i += 1;
        }
    }
}
fn split_call_args(slice: &[crate::lexer::Token]) -> Vec<Option<i64>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut depth = 0usize;
    let empty = HashMap::new();
    for tok in slice {
        match tok.text.as_str() {
            "(" | "[" | "{" => { depth += 1; cur.push(tok); }
            ")" | "]" | "}" => { depth = depth.saturating_sub(1); cur.push(tok); }
            "," if depth == 0 => {
                let s: String = cur.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" ");
                out.push(eval_arith_atom(&s, &empty));
                cur.clear();
            }
            _ => cur.push(tok),
        }
    }
    if !cur.is_empty() {
        let s: String = cur.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" ");
        out.push(eval_arith_atom(&s, &empty));
    }
    out
}

fn eval_contract_rel_dyn(expr: &str, env: &HashMap<&str, i64>) -> Option<(bool, String)> {
    for clause in expr.split("&&").map(|s| s.trim()) {
        for op in [">=", "<=", "==", "!=", ">", "<"] {
            if let Some(pos) = clause.find(op) {
                let lhs = eval_arith_atom(clause[..pos].trim(), env)?;
                let rhs = eval_arith_atom(clause[pos + op.len()..].trim(), env)?;
                let ok = match op {
                    ">=" => lhs >= rhs,
                    "<=" => lhs <= rhs,
                    "==" => lhs == rhs,
                    "!=" => lhs != rhs,
                    ">" => lhs > rhs,
                    "<" => lhs < rhs,
                    _ => return None,
                };
                if !ok { return Some((false, format!("{lhs} {op} {rhs}"))); }
                break;
            }
        }
    }
    Some((true, String::new()))
}

fn eval_arith_atom(expr: &str, env: &HashMap<&str, i64>) -> Option<i64> {
    let t = expr.trim();
    if let Ok(n) = t.replace('_', "").replace(' ', "").parse::<i64>() { return Some(n); }
    if let Some(&v) = env.get(t) { return Some(v); }
    for op in ['+', '-', '*'] {
        if let Some(pos) = t.rfind(op) {
            if pos > 0 {
                let a = eval_arith_atom(&t[..pos], env)?;
                let b = eval_arith_atom(&t[pos + 1..], env)?;
                return match op {
                    '+' => a.checked_add(b),
                    '-' => a.checked_sub(b),
                    '*' => a.checked_mul(b),
                    _ => None,
                };
            }
        }
    }
    None
}
fn check_strict_memory_safety(program: &Program, diagnostics: &mut Vec<Diagnostic>) {
    use crate::lexer::TokenKind;
    for func in &program.functions {
        let fname = &func.name;
        let safe_only = func.attributes.iter().any(|a| a.name == "safe_only");
        let (tokens, _) = lex(&func.body);
        let mut region_depth = 0usize;
        let mut brace_depth = 0usize;
        let mut region_stack: Vec<usize> = Vec::new();
        let mut allocs_outside: Vec<(String, usize, usize)> = Vec::new();
        let mut freed_handles: Vec<String> = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            if tokens[i].text == "region" {
                region_depth += 1;
                region_stack.push(brace_depth);
            } else if tokens[i].text == "{" {
                brace_depth += 1;
            } else if tokens[i].text == "}" {
                brace_depth = brace_depth.saturating_sub(1);
                if let Some(&d) = region_stack.last() {
                    if brace_depth == d {
                        region_stack.pop();
                        region_depth = region_depth.saturating_sub(1);
                    }
                }
            }
            if safe_only && tokens[i].text == "raw" {
                diagnostics.push(Diagnostic {
                    message: format!("memory safety violation [E0705] in `{fname}`: `raw` block forbidden under @safe_only\n        = help: use a bounds-checked `region` arena instead"),
                    span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[i].span.end },
                    patch: None,
                });
            }
            if region_depth == 0 && i + 3 < tokens.len() && tokens[i].text == "let" && tokens[i + 1].kind == TokenKind::Identifier && tokens[i + 2].text == "=" && (tokens[i + 3].text == "vec_new" || tokens[i + 3].text == "tensor_new") {
                allocs_outside.push((tokens[i + 1].text.clone(), tokens[i + 1].span.start, tokens[i + 3].span.end));
            }
            if i + 2 < tokens.len() && tokens[i].text == "vec_free" && tokens[i + 1].text == "(" && tokens[i + 2].kind == TokenKind::Identifier {
                freed_handles.push(tokens[i + 2].text.clone());
            }
            if i + 5 < tokens.len() && (tokens[i].text == "tensor_get" || tokens[i].text == "tensor_set" || tokens[i].text == "vec_get") && tokens[i + 1].text == "(" {
                if tokens[i + 4].text == "-" {
                    let api_name = &tokens[i].text;
                    diagnostics.push(Diagnostic {
                        message: format!("memory bounds violation [E0706] in `{fname}`: negative index in `{api_name}` is forbidden\n        = help: use index >= 0"),
                        span: Span { start: func.body_span.start + tokens[i].span.start, end: func.body_span.start + tokens[i + 5].span.end },
                        patch: None,
                    });
                }
            }
            i += 1;
        }
        if safe_only { for (hname, s, e) in allocs_outside {
            if !freed_handles.contains(&hname) {
                diagnostics.push(Diagnostic {
                    message: format!("memory leak prevented [E0704] in `{fname}`: `{hname}` allocated outside `region` and never freed\n        = help: wrap inside `region arena {{ ... }}`"),
                    span: Span { start: func.body_span.start + s, end: func.body_span.start + e },
                    patch: None,
                });
            }
        }
    }
}
}
