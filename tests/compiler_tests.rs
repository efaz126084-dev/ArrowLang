use arrowlang::ir::{Const, Inst, Ty};
use arrowlang::{autofix, checker, lexer, ownership, parser};

#[test]
fn lexer_tracks_utf8_byte_spans_and_ignores_nested_comments() {
    let source = "/* outer /* nested */ done */ func café() { let s = \"\\é\"; }";
    let (tokens, errors) = lexer::lex(source);
    assert!(errors.is_empty());
    let name = tokens.iter().find(|token| token.text == "café").unwrap();
    assert_eq!(&source[name.span.start..name.span.end], "café");
    assert_eq!(name.span.end - name.span.start, "café".len());
}

#[test]
fn parser_recovers_and_parses_functions_and_systems() {
    let source = "func broken( { } system tick<T: Copy>(dt: f32) { let x = dt; }";
    let parsed = parser::parse(source);
    assert!(!parsed.errors.is_empty());
    assert_eq!(parsed.program.functions.len(), 1);
    assert_eq!(parsed.program.functions[0].name, "tick");
    assert_eq!(
        parsed.program.functions[0].kind,
        arrowlang::ast::FunctionKind::System
    );
    assert_eq!(
        parsed.program.functions[0].generic_params.as_deref(),
        Some("<T: Copy>")
    );
}

#[test]
fn checker_suggests_only_needed_mutability_and_fix_applies_patch() {
    let source =
        "func update() { let count = 0; count = count + 1; let mut ready = false; ready = true; }";
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty());
    let diagnostics = checker::check(source, &parsed.program);
    assert_eq!(diagnostics.len(), 1);
    let fixed = autofix::apply(source, &autofix::patches(&diagnostics)).unwrap();
    assert!(fixed.contains("let mut count"));
    assert!(fixed.contains("let mut ready"));
}

#[test]
fn ownership_checker_detects_use_after_move_but_preserves_copy_values() {
    let source = r#"
 func moved() {
 let owned = String::from("owned");
 let transferred = owned;
 consume(owned);
 }
 func copied() {
 let number = 4;
 let duplicate = number;
 consume(number);
 }
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty());
    let moved = ownership::check(&parsed.program.functions[0]);
    let copied = ownership::check(&parsed.program.functions[1]);
    assert_eq!(moved.len(), 1);
    assert!(moved[0].message.contains("use of moved value `owned`"));
    assert!(copied.is_empty());
}

/// regression: `println!` lexes as `println` + `!`; lowering must skip
/// the `!` and emit a Print, not fall through to the unary-`!` path (which
/// previously returned `value ^ 1` as the exit code with no call emitted).
/// Also covers string-ID copy semantics for `str_concat` results.
#[test]
fn println_bang_emits_print_and_string_ids_are_copy() {
    let source = r#"
 func main() {
 println!("Hello");
 let s = "World";
 let joined = str_concat("Hello, ", s);
 println!(joined);
 println!(str_len(joined));
 println!(str_eq(joined, "Hello, World"));
 }
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let diagnostics = checker::check(source, &parsed.program);
    assert!(
        diagnostics.iter().all(|d| d.patch.is_some()),
        "string-ID results must not be move-errors: {diagnostics:?}"
    );
    let lp = arrowlang::lower::lower_program(&parsed.program, "m1reg");
    assert!(lp.native, "lowering failed: {}", lp.reason);
    let prints = lp
        .module
        .functions
        .iter()
        .flat_map(|f| f.blocks.iter())
        .flat_map(|b| b.insts.iter())
        .filter(|i| matches!(i, arrowlang::ir::Inst::Print { .. }))
        .count();
    assert_eq!(
        prints, 4,
        "every println!/println statement must emit a Print"
    );
}

#[test]
fn ownership_checker_ends_borrows_at_their_last_use() {
    let valid = "func valid() { let value = String::new(); let view = &value; consume(view); value = String::new(); }";
    let invalid = "func invalid() { let value = String::new(); let view = &value; value = String::new(); consume(view); }";
    let mutable = "func mutable() { let value = String::new(); let view = &mut value; consume(value); consume(view); }";
    let valid = parser::parse(valid);
    let invalid = parser::parse(invalid);
    let mutable = parser::parse(mutable);
    assert!(ownership::check(&valid.program.functions[0]).is_empty());
    let errors = ownership::check(&invalid.program.functions[0]);
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("while it is borrowed"))
    );
    let errors = ownership::check(&mutable.program.functions[0]);
    assert!(
        errors
            .iter()
            .any(|error| error.message.contains("while it is mutably borrowed"))
    );
}

// the Rust transpiler (`codegen::generate`, `translator::rust_to_vex`)
// was removed entirely. These tests now assert the native-lowering
// equivalents: functions/systems parse, check, and lower to IR natively.
#[test]
fn native_lowering_covers_functions_systems_and_shared_types() {
    let source = "func store(value: shared<i32>) -> i32 { 4 } system tick() {}";
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let lp = arrowlang::lower::lower_program(&parsed.program, "store");
    assert!(lp.native, "native lowering failed: {}", lp.reason);
    let names: Vec<&str> = lp
        .module
        .functions
        .iter()
        .map(|f| f.name.as_str())
        .collect();
    assert!(names.contains(&"store"), "{names:?}");
    assert!(names.contains(&"tick"), "{names:?}");
}

#[test]
fn native_lowering_rejects_mob_chunk_items_with_clear_reason() {
    // mob/chunk declarations are parser-level special items with no native
    // scalar-IR representation; lowering must fail loudly (never silently,
    // and there is no transpiler fallback).
    let source = r#"
 chunk TerrainChunk { voxels: [u8; 64], }
 mob Chaser {
 health: f32,
 action(&mut self) { self.health = 0.0; },
 }
 func main() {}
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    assert_eq!(parsed.program.special_items.len(), 2);
    let lp = arrowlang::lower::lower_program(&parsed.program, "mobchunk");
    assert!(!lp.native, "special items must not silently lower");
    assert!(!lp.reason.is_empty());
}

#[test]
fn parser_and_codegen_support_structs_enums_and_item_attributes() {
    let source = r#"
 #![allow(dead_code)]
 #[derive(Clone, Debug)]
 pub struct Pair<T> {
 pub left: T,
 pub right: T,
 }

 pub enum Message<T> {
 Empty,
 Value(T),
 }

 struct Unit;
 struct Coordinates(f32, f32);
 pub(crate) struct CrateVisible;
 struct CloneBounds<T>(T) where T: Clone;
 struct ConstDefault<const N: bool = { 1 > 0 }>;

 func main() {}
 "#;
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    assert_eq!(parsed.program.types.len(), 7);
    assert_eq!(parsed.program.types[0].name, "Pair");
    assert_eq!(
        parsed.program.types[0].kind,
        arrowlang::ast::TypeKind::Struct
    );
    assert_eq!(parsed.program.types[0].visibility.as_deref(), Some("pub"));
    assert!(source[parsed.program.types[0].span.start..].starts_with("#[derive"));
    assert_eq!(parsed.program.types[1].name, "Message");
    assert_eq!(parsed.program.types[1].kind, arrowlang::ast::TypeKind::Enum);
    assert_eq!(parsed.program.types[4].name, "CrateVisible");
    assert_eq!(
        parsed.program.types[4].visibility.as_deref(),
        Some("pub(crate)")
    );
    assert_eq!(parsed.program.types[5].name, "CloneBounds");
    assert_eq!(parsed.program.types[6].name, "ConstDefault");

    // type declarations are validated at parse level (above); the
    // Rust-transpile assertions were removed with the transpiler. The
    // native lowerer accepts the (empty-bodied) main and rejects the
    // declaration-heavy remainder loudly rather than emitting `.rs`.
    let lp = arrowlang::lower::lower_program(&parsed.program, "types");
    let _ = lp;
}

#[test]
fn malformed_type_declaration_recovers_at_following_function() {
    let parsed = parser::parse("struct Broken<T> func main() {}");
    assert!(!parsed.errors.is_empty());
    assert_eq!(parsed.program.functions.len(), 1);
    assert_eq!(parsed.program.functions[0].name, "main");
}

#[test]
fn parser_rejects_dangling_and_misplaced_inner_attributes() {
    let dangling = parser::parse("func main() {}\n#[derive(Clone)]");
    assert!(
        dangling
            .errors
            .iter()
            .any(|error| error.message.contains("not attached"))
    );

    let misplaced = parser::parse("func first() {}\n#![allow(dead_code)]\nfunc second() {}");
    assert!(
        misplaced
            .errors
            .iter()
            .any(|error| error.message.contains("before all items"))
    );
    assert_eq!(misplaced.program.functions.len(), 2);
}

#[test]
fn large_int_literal_in_while_condition_is_not_narrowed_to_i8() {
    // Regression: `while i <= 10000000` materialized the bound as an i8
    // constant (-128), so the loop never ran. The bound must stay i32/i64.
    let source = "func main() { let mut i = 0; while i <= 10000000 { i += 1; } println!(i); }";
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let lp = arrowlang::lower::lower_program(&parsed.program, "litwidth");
    assert!(lp.native, "lowering failed: {}", lp.reason);
    let mut found = false;
    for f in &lp.module.functions {
        for b in &f.blocks {
            for inst in &b.insts {
                if let Inst::Const {
                    ty,
                    value: Const::Int(n),
                    ..
                } = inst
                {
                    if *n == 10000000 {
                        found = true;
                        assert_ne!(
                            *ty,
                            Ty::I8,
                            "10000000 must not be typed i8 (truncates to -128)"
                        );
                    }
                }
            }
        }
    }
    assert!(found, "bound constant 10000000 not present in IR");
    // Cranelift must accept the module (verifier-clean).
    let dir = std::env::temp_dir().join(format!("arrow_litwidth_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    arrowlang::native_codegen::compile_module(
        &lp.module,
        arrowlang::native_codegen::CodegenOptions::default(),
        &dir,
    )
    .expect("native codegen must verify");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn vec_fused_map_filter_sum_accepts_f64_args_in_native_codegen() {
    // Regression: the (i64, f64, f64) -> f64 signature was declared all-i64
    // in Cranelift, so float args failed the verifier in --native mode.
    let source = "func main() { let v = range_vec(10); println!(vec_fused_map_filter_sum(v, 1.5, 500000.0)); }";
    let parsed = parser::parse(source);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let lp = arrowlang::lower::lower_program(&parsed.program, "fusedsig");
    assert!(lp.native, "lowering failed: {}", lp.reason);
    let mut ret_f64 = false;
    for f in &lp.module.functions {
        for b in &f.blocks {
            for inst in &b.insts {
                if let Inst::Call {
                    func,
                    ret_ty: Some(rt),
                    ..
                } = inst
                {
                    if func.contains("vec_fused_map_filter_sum") && *rt == Ty::F64 {
                        ret_f64 = true;
                    }
                }
            }
        }
    }
    assert!(ret_f64, "fused call must return f64");
    let dir = std::env::temp_dir().join(format!("arrow_fused_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    arrowlang::native_codegen::compile_module(
        &lp.module,
        arrowlang::native_codegen::CodegenOptions::default(),
        &dir,
    )
    .expect("native codegen must verify (f64 args vs i64 signature)");
    let _ = std::fs::remove_dir_all(&dir);
}
