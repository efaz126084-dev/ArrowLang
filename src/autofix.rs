use crate::checker::{CodePatch, Diagnostic};

pub fn patches(diagnostics: &[Diagnostic]) -> Vec<CodePatch> {
    let mut patches: Vec<_> = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.patch.clone())
        .collect();
    patches.sort_by_key(|patch| patch.span.start);
    patches.dedup_by(|left, right| left.span == right.span);
    patches
}

pub fn apply(source: &str, patches: &[CodePatch]) -> Result<String, String> {
    let mut ordered = patches.to_vec();
    ordered.sort_by_key(|patch| std::cmp::Reverse(patch.span.start));
    let mut output = source.to_owned();
    let mut previous_start = source.len();
    for patch in ordered {
        if patch.span.start > patch.span.end
            || patch.span.end > source.len()
            || patch.span.end > previous_start
        {
            return Err("overlapping or out-of-range code patch".into());
        }
        if !source.is_char_boundary(patch.span.start) || !source.is_char_boundary(patch.span.end) {
            return Err("code patch is not on UTF-8 character boundaries".into());
        }
        output.replace_range(patch.span.range(), &patch.replacement);
        previous_start = patch.span.start;
    }
    Ok(output)
}

pub fn fix_file(path: &std::path::Path) -> Result<usize, Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string(path)?;
    let parsed = crate::parser::parse(&source);
    if !parsed.errors.is_empty() {
        return Err(format!(
            "cannot apply fixes while the file has {} parse error(s)",
            parsed.errors.len()
        )
        .into());
    }
    let diagnostics = crate::checker::check(&source, &parsed.program);
    if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.patch.is_none())
    {
        return Err("cannot apply fixes while the file has unfixable diagnostics".into());
    }
    let patches = patches(&diagnostics);
    if patches.is_empty() {
        return Ok(0);
    }
    let updated = apply(&source, &patches).map_err(std::io::Error::other)?;
    let reparsed = crate::parser::parse(&updated);
    if !reparsed.errors.is_empty() || !crate::checker::check(&updated, &reparsed.program).is_empty()
    {
        return Err("automatic fixes did not resolve all diagnostics".into());
    }
    std::fs::write(path, updated)?;
    Ok(patches.len())
}
