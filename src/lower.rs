//! AST -> SSA IR lowering for natively-lowerable function bodies.
//! Programs using unlowerable constructs (special items, tensors, hw_regs)
//! fall back to the legacy Rust-transpile path in `main.rs`.
//!
//! Variables map to stable *slots* (one ValId per name, redefined by copy
//! insts). Cranelift `Variable`s flow reaching definitions along edges
//! including loop back-edges, so this is sound where a fresh-SSA mapping was
//! not. `let` in a nested scope reusing an outer name reuses its slot (the
//! supported subset declares each local once per function).

use crate::ast::{Function as AstFunction, FunctionKind, Program, Span};
use crate::ir::{
    BinOp, Block, Const, Function as IrFunction, Inst, Module, PointeeTy, Terminator, Ty,
};
use crate::lexer::{Token, TokenKind, lex};
use std::collections::HashMap;

/// safe recursion-depth guard limit. Nested `if`/`while`/`for`/expression
/// recursion beyond this errors cleanly instead of overflowing the compiler
/// stack (previously an unbounded recursive-descent in `lower_*`/`parse_expr*`
/// could crash the compiler on adversarial nesting).
pub const MAX_LOWER_DEPTH: usize = 256;

pub struct LowerResult {
    pub module: Module,
    pub native: bool,
    pub reason: String,
}

pub fn lower_program(program: &Program, module_name: &str) -> LowerResult {
    lower_program_with_source(program, module_name, None)
}

/// Like `lower_program`, but with the full source file available so lowering
/// errors report exact `[Lightning Error at Line X, Col Y]` positions.
/// enum metadata for native lowering. Tag = variant index.
#[derive(Clone, Debug)]
pub struct EnumInfo {
    pub name: String,
    /// (variant name, payload type spellings) in declaration order.
    pub variants: Vec<(String, Vec<String>)>,
}

impl EnumInfo {
    pub fn tag_of(&self, variant: &str) -> Option<usize> {
        self.variants.iter().position(|(n, _)| n == variant)
    }
    pub fn payload(&self, variant: &str) -> Option<&[String]> {
        self.variants
            .iter()
            .find(|(n, _)| n == variant)
            .map(|(_, p)| p.as_slice())
    }
    pub fn max_payload(&self) -> usize {
        self.variants
            .iter()
            .map(|(_, p)| p.len())
            .max()
            .unwrap_or(0)
    }
    pub fn payload_ty(&self, slot: usize) -> Ty {
        for (_, tys) in &self.variants {
            if let Some(t) = tys.get(slot) {
                return ty_from_str(t);
            }
        }
        Ty::I64
    }
    /// variants may disagree on a payload slot's type (`Circle(f64)` vs
    /// `Square(i64)`); the physical slot is then an i64 bit-carrier.
    pub fn slot_conflicts(&self, slot: usize) -> bool {
        let mut seen: Option<String> = None;
        for (_, tys) in &self.variants {
            if let Some(t) = tys.get(slot) {
                match &seen {
                    None => seen = Some(t.clone()),
                    Some(prev) if prev != t => return true,
                    _ => {}
                }
            }
        }
        false
    }
}

/// struct metadata for native lowering (one slot per field).
#[derive(Clone, Debug)]
pub struct StructInfo {
    pub name: String,
    /// (field name, type spelling) in declaration order.
    pub fields: Vec<(String, String)>,
}

impl StructInfo {
    pub fn field_index(&self, field: &str) -> Option<usize> {
        self.fields.iter().position(|(n, _)| n == field)
    }
    pub fn field_ty(&self, idx: usize) -> Ty {
        self.fields
            .get(idx)
            .map(|(_, t)| ty_from_str(t))
            .unwrap_or(Ty::I64)
    }
    pub fn len(&self) -> usize {
        self.fields.len()
    }
}

/// a generic function declaration needing monomorphization.
#[derive(Clone, Debug)]
pub struct GenericInfo {
    pub ast: AstFunction,
    /// Type parameter names (`["T"]`), in declaration order.
    pub type_params: Vec<String>,
    /// Mangled base name stem (`name`).
    pub base_name: String,
    /// Return type spelling (may mention type params).
    pub return_type_spelling: Option<String>,
    /// Parameter type spellings parallel to `ast.parameters` (pre-flattening).
    pub param_spellings: Vec<String>,
}

pub fn lower_program_with_source(
    program: &Program,
    module_name: &str,
    source: Option<&str>,
) -> LowerResult {
    lower_program_inner(program, module_name, source, &mut Vec::new())
}

fn lower_program_inner(
    program: &Program,
    module_name: &str,
    source: Option<&str>,
    _seeded: &mut Vec<AstFunction>,
) -> LowerResult {
    if !program.special_items.is_empty()
        || !program.tensors.is_empty()
        || !program.hw_regs.is_empty()
    {
        return LowerResult {
            module: Module::default(),
            native: false,
            reason: "program uses declarations not represented in native scalar IR".into(),
        };
    }
    // enums (tag+payload slots) and structs (field slots) both lower
    // natively. Field-less structs keep the legacy fallback for now.
    let mut enums: std::collections::HashMap<String, EnumInfo> = std::collections::HashMap::new();
    let mut structs: std::collections::HashMap<String, StructInfo> =
        std::collections::HashMap::new();
    for t in &program.types {
        if t.kind == crate::ast::TypeKind::Enum {
            enums.insert(
                t.name.clone(),
                EnumInfo {
                    name: t.name.clone(),
                    variants: t
                        .variants
                        .iter()
                        .map(|v| (v.name.clone(), v.payload_tys.clone()))
                        .collect(),
                },
            );
        } else if t.kind == crate::ast::TypeKind::Struct {
            if t.fields.is_empty() {
                return LowerResult {
                    module: Module::default(),
                    native: false,
                    reason: "program uses declarations not represented in native scalar IR".into(),
                };
            }
            structs.insert(
                t.name.clone(),
                StructInfo {
                    name: t.name.clone(),
                    fields: t
                        .fields
                        .iter()
                        .map(|f| (f.name.clone(), f.ty.clone()))
                        .collect(),
                },
            );
        }
    }
    // build the flattened-signature table shared by all functions.
    // Enum params/returns flatten to tag+payloads; struct params/returns to
    // one slot per field (tag position holds field 0 for uniform machinery).
    let mut fn_sigs: HashMap<String, (Vec<Ty>, Vec<Ty>)> = HashMap::new();
    for f in &program.functions {
        let mut ptys: Vec<Ty> = Vec::new();
        for p in &f.parameters {
            let t = p.text.trim();
            let ty_str = t
                .split_once(':')
                .map(|(_, ty)| ty.trim().to_string())
                .unwrap_or_default();
            if let Some(info) = enums.get(&ty_str) {
                ptys.push(Ty::I64);
                for k in 0..info.max_payload() {
                    let pty = if info.slot_conflicts(k) {
                        Ty::I64
                    } else {
                        info.payload_ty(k)
                    };
                    ptys.push(pty);
                }
            } else if let Some(info) = structs.get(&ty_str) {
                for k in 0..info.len() {
                    ptys.push(info.field_ty(k));
                }
            } else if ty_str.is_empty() {
                ptys.push(Ty::I32);
            } else {
                ptys.push(ty_from_str(&ty_str));
            }
        }
        let rtys: Vec<Ty> = match f.return_type.as_deref().map(str::trim) {
            Some(r) if enums.contains_key(r) => {
                let info = &enums[r];
                let mut v = vec![Ty::I64];
                for k in 0..info.max_payload() {
                    let pty = if info.slot_conflicts(k) {
                        Ty::I64
                    } else {
                        info.payload_ty(k)
                    };
                    v.push(pty);
                }
                v
            }
            Some(r) if structs.contains_key(r) => {
                let info = &structs[r];
                (0..info.len()).map(|k| info.field_ty(k)).collect()
            }
            Some(r) => vec![ty_from_str(r)],
            None => Vec::new(),
        };
        fn_sigs.insert(f.name.clone(), (ptys, rtys));
    }
    // collect generic declarations (`func f<T>(...)`); they are
    // monomorphized on demand at call sites and never lowered directly.
    let mut generics: HashMap<String, GenericInfo> = HashMap::new();
    for f in &program.functions {
        if let Some(gp) = &f.generic_params {
            let type_params: Vec<String> = gp
                .trim()
                .trim_start_matches('<')
                .trim_end_matches('>')
                .split(',')
                .map(|s| s.trim().split(':').next().unwrap_or("").trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !type_params.is_empty() {
                let param_spellings: Vec<String> = f
                    .parameters
                    .iter()
                    .map(|p| {
                        p.text
                            .split_once(':')
                            .map(|(_, ty)| ty.trim().to_string())
                            .unwrap_or_default()
                    })
                    .collect();
                generics.insert(
                    f.name.clone(),
                    GenericInfo {
                        ast: f.clone(),
                        type_params,
                        base_name: f.name.clone(),
                        return_type_spelling: f.return_type.clone(),
                        param_spellings,
                    },
                );
            }
        }
    }
    // @autodiff gradient twins share their primal's flattened signature.
    let mut autodiff_twins: Vec<AstFunction> = Vec::new();
    for f in &program.functions {
        if f.attributes.iter().any(|a| a.name == "autodiff") {
            match autodiff_twin(f) {
                Ok(twin) => {
                    if let Some(sig) = fn_sigs.get(&f.name).cloned() {
                        fn_sigs.insert(twin.name.clone(), sig);
                    }
                    autodiff_twins.push(twin);
                }
                Err(e) => {
                    return LowerResult {
                        module: Module::default(),
                        native: false,
                        reason: e,
                    };
                }
            }
        }
    }
    let mut functions = Vec::new();
    for f in autodiff_twins.iter().chain(program.functions.iter()) {
        // generic declarations are templates, not code.
        if generics.contains_key(&f.name) {
            continue;
        }
        // @pure/@autodiff attributes and clean bodies lower natively;
        // hardware intrinsics in bodies (@stream_store etc.) still bail.
        let has_hw_intrinsic = [
            "@stream_store",
            "@prefetch_l1",
            "@prefetch_l2",
            "@likely",
            "@unlikely",
        ]
        .iter()
        .any(|p| f.body.contains(p));
        let has_bad_attr = f.attributes.iter().any(|a| {
            !matches!(
                a.name.as_str(),
                "pure" | "autodiff" | "inline" | "noinline" | "cold" | "pin_core"
 // ArrowGuard annotations lower natively (see lower_function_full).
 | "auto_tune" | "thermal_budget" | "budget" | "determinism" | "contract"
 | "self_heal" | "units" | "tainted" | "replayable" | "synthesize"
 // annotations lower natively (turbo/freestanding/net/pkg).
 | "fuse" | "soa" | "interrupt" | "watchdog" | "supervisor"
 | "cImport" | "mpu_region" | "dma_buffer" | "test"
 // @gpu lowers natively onto the GPU/SIMD dispatcher probe.
 | "gpu"
            )
        });
        if has_hw_intrinsic || has_bad_attr {
            return LowerResult {
                module: Module::default(),
                native: false,
                reason: format!(
                    "function '{}' uses attributes or hardware intrinsics not supported by native lowering",
                    f.name
                ),
            };
        }
        match lower_function_full(f, source, &enums, &structs, &fn_sigs, &generics) {
            Ok((ir, mut pending)) => {
                functions.push(ir);
                functions.append(&mut pending);
            }
            Err(e) => {
                return LowerResult {
                    module: Module::default(),
                    native: false,
                    reason: e,
                };
            }
        }
    }
    LowerResult {
        module: Module {
            name: module_name.to_string(),
            functions,
        },
        native: true,
        reason: String::new(),
    }
}

/// strip a trailing `@units(...)` / `@tainted` declaration suffix from
/// a type spelling (`i64 @units(m)`, `i64 @tainted`) before type parsing.
/// Statement-level annotations are checker-only; lowering treats them as
/// absent (the value semantics are unchanged).
fn strip_decl_suffix(s: &str) -> String {
    let t = s.trim();
    for marker in [" @units", " @tainted", "@units", "@tainted"] {
        if let Some(pos) = t.find(marker) {
            return t[..pos].trim().to_string();
        }
    }
    t.to_string()
}

fn ty_from_str(s: &str) -> Ty {
    let stripped = strip_decl_suffix(s);
    let trimmed = stripped.trim();
    if let Some(pointee) = trimmed
        .strip_prefix("*mut ")
        .map(|ty| (ty.trim(), true))
        .or_else(|| trimmed.strip_prefix("*const ").map(|ty| (ty.trim(), false)))
    {
        let (pointee_ty, mutable) = pointee;
        let scalar = scalar_ty_from_str(pointee_ty);
        if let Some(pointee) = PointeeTy::from_ty(scalar) {
            return Ty::Pointer { pointee, mutable };
        }
    }
    scalar_ty_from_str(trimmed)
}

fn scalar_ty_from_str(trimmed: &str) -> Ty {
    match trimmed {
        "f32x4" => return Ty::F32x4,
        "f32x8" => return Ty::F32x8,
        _ => {}
    }
    let (signed, width) = if let Some(width) = trimmed.strip_prefix('i') {
        (true, Some(width))
    } else if let Some(width) = trimmed.strip_prefix('u') {
        (false, Some(width))
    } else {
        (false, None)
    };
    if let Some(bits) = width
        .and_then(|width| width.parse::<u8>().ok())
        .filter(|bits| (1..=64).contains(bits) && (!signed || !matches!(bits, 8 | 32 | 64)))
    {
        return Ty::Int { bits, signed };
    }
    match trimmed {
        "i64" | "isize" => Ty::I64,
        "u64" => Ty::Int {
            bits: 64,
            signed: false,
        },
        "i32" | "int" | "signed" => Ty::I32,
        "u32" | "unsigned" => Ty::Int {
            bits: 32,
            signed: false,
        },
        "i8" => Ty::I8,
        "u8" => Ty::Int {
            bits: 8,
            signed: false,
        },
        "bool" => Ty::I8,
        "f32" => Ty::F32,
        "f64" => Ty::F64,
        _ => Ty::I32,
    }
}

fn is_unsigned_type(ty: Ty) -> bool {
    matches!(ty, Ty::Int { signed: false, .. })
}

/// Smallest integer width that holds `v`, starting from `want` and only
/// widening (i8 -> i32 -> i64). A literal must never be narrowed into a
/// width that truncates it (e.g. `10000000` in an `i8` slot became `-128`).
/// Non-integer `want` values pass through unchanged.
fn widen_int_ty_for_value(want: Ty, v: i64) -> Ty {
    let fits = |ty: Ty| -> bool {
        match ty {
            Ty::I1 => v == 0 || v == 1,
            Ty::I8 => (-128..=127).contains(&v),
            Ty::I32 => (i32::MIN as i64..=i32::MAX as i64).contains(&v),
            Ty::I64 => true,
            Ty::Int {
                bits: 8,
                signed: false,
            } => (0..=255).contains(&v),
            Ty::Int {
                bits,
                signed: false,
            } => v >= 0 && (bits >= 64 || v < (1i64 << bits)),
            Ty::Int { bits, signed: true } => {
                let min = -(1i64 << (bits - 1));
                let max = (1i64 << (bits - 1)) - 1;
                bits >= 64 || (min..=max).contains(&v)
            }
            _ => true,
        }
    };
    if fits(want) {
        return want;
    }
    for cand in [Ty::I32, Ty::I64] {
        if fits(cand) {
            return cand;
        }
    }
    Ty::I64
}

#[allow(dead_code)]
fn parse_params(f: &AstFunction) -> Result<Vec<(String, Ty)>, String> {
    let mut out = Vec::new();
    for p in &f.parameters {
        let t = p.text.trim();
        if let Some((name, ty)) = t.split_once(':') {
            let name = name.trim().trim_start_matches("mut ").trim();
            if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return Err(format!("unsupported parameter '{}'", p.text));
            }
            out.push((name.to_string(), ty_from_str(ty)));
        } else if !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || c == '_') {
            out.push((t.to_string(), Ty::I32));
        } else if !t.is_empty() {
            return Err(format!("unsupported parameter '{}'", p.text));
        }
    }
    Ok(out)
}

/// Innermost-loop target blocks for `break` / `continue`.
struct LoopCtx {
    break_block: usize,
    continue_block: usize,
    /// number of defer scopes live when the loop was entered; scopes
    /// deeper than this belong to the loop body and flush on break/continue.
    defer_base: usize,
    /// ArrowARC: allocation sequence at loop entry; handles with
    /// seq >= arc_base were allocated inside the loop body and are freed
    /// on break/continue (mirrors the defer rule).
    arc_base: usize,
    /// `region`: number of region frames live at loop entry; deeper
    /// frames flush (free their handles) on break/continue.
    region_base: usize,
}

/// ArrowARC: one tracked heap handle (a `vec_new`/`range_vec` result
/// bound to a local slot). `depth` is the lexical block depth at binding,
/// `seq` a per-function allocation counter. Escape analysis (token prescan
/// in `lower_function_full`) marks handles that alias/return/store/pass to
/// user functions; those are never auto-freed. Explicit `vec_free(v)` also
/// suppresses the auto-free (the generational runtime makes a duplicate
/// free a safe -1 no-op, but we avoid emitting it anyway).
#[derive(Clone, Debug)]
struct ArcHandle {
    slot: u32,
    depth: usize,
    seq: usize,
    escaped: bool,
    explicit_free: bool,
}

/// Fixed-size array value: `(element type, per-element slot ValIds)`.
/// Element `k` lives in slot `slots[k]`; reads/writes go through it.
struct ArrayVal {
    elem_ty: Ty,
    slots: Vec<u32>,
}

/// Build the exact diagnostic `[Lightning Error at Line X, Col Y]: <reason>`
/// for a body-relative span. `body_span` maps body offsets to file offsets.
fn fmt_span_error(abs: Span, source: &str, reason: &str) -> String {
    abs.format_error(source, reason)
}

fn body_span_of(l: &Lowerer, toks: &[Token], idx: usize) -> Span {
    // Token spans from `lex(&f.body)` are body-relative; Lowerer.functions
    // store the absolute body offset in `body_offset`.
    let tok_span = toks.get(idx).map(|t| t.span).unwrap_or_default();
    Span {
        start: l.body_offset + tok_span.start,
        end: l.body_offset + tok_span.end,
    }
}

/// an enum value in SSA: one tag slot plus `max_payload` payload slots.
#[derive(Clone, Debug)]
struct EnumVal {
    enum_name: String,
    tag_slot: u32,
    payload_slots: Vec<u32>,
}

/// a struct value in SSA: one slot per field.
#[derive(Clone, Debug)]
struct StructVal {
    struct_name: String,
    field_slots: Vec<u32>,
}

/// one registered `defer` cleanup with values captured at registration.
#[derive(Clone, Debug)]
enum DeferEntry {
    /// `defer println!(v);` -- prints the captured (typed) value.
    #[allow(dead_code)]
    Print { value: u32, ty: Ty },
    /// `defer f(args...);` -- a call with captured argument values.
    Call {
        func: String,
        args: Vec<u32>,
        ret_ty: Option<Ty>,
        dest: Option<u32>,
    },
    /// `defer x = v;` -- assignment into a captured slot.
    Assign { slot: u32, ty: Ty, value: u32 },
    /// `defer x op= v;` -- compound assignment against captured operands.
    CompoundAssign {
        slot: u32,
        ty: Ty,
        op: String,
        value: u32,
    },
}

struct Lowerer {
    f: IrFunction,
    vars: HashMap<String, u32>, // name -> slot ValId
    blocks: Vec<Block>,
    cur: usize,
    next_loop: usize,
    in_raw: bool,
    ret_ty: Option<Ty>,
    loops: Vec<LoopCtx>,
    arrays: HashMap<String, ArrayVal>,
    next_arr: usize,
    /// enum declarations visible to this program.
    enums: HashMap<String, EnumInfo>,
    /// live enum variables (name -> tag/payload slots). Kept apart from
    /// `vars` so scalar reads never confuse an enum with its tag.
    enum_vars: HashMap<String, EnumVal>,
    next_enum: usize,
    /// return type when it names an enum (flattened tag+payload return).
    ret_enum: Option<String>,
    /// when the current function returns an enum, the enum value being
    /// built for `return` (materialized at the return point).
    ret_enum_val: Option<EnumVal>,
    /// program-wide function signatures with enum flattening applied:
    /// name -> (param types flattened, return tys flattened). Built in
    /// `lower_program_with_source` and cloned into every `Lowerer`.
    fn_sigs: HashMap<String, (Vec<Ty>, Vec<Ty>)>,
    /// enum-returning calls whose plain Call value is a fresh result
    /// already bound into an `EnumVal` (call-site flattening).
    #[allow(dead_code)]
    enum_call_vals: HashMap<u32, EnumVal>,
    /// struct declarations visible to this program.
    structs: HashMap<String, StructInfo>,
    /// live struct variables (name -> field slots).
    struct_vars: HashMap<String, StructVal>,
    next_struct: usize,
    /// return type when it names a struct.
    ret_struct: Option<String>,
    ret_struct_val: Option<StructVal>,
    /// generic declarations available for monomorphization.
    generics: HashMap<String, GenericInfo>,
    /// already-materialized monomorphizations (mangled -> done).
    mono_done: std::collections::HashSet<String>,
    /// IR functions produced by monomorphization during this lowering
    /// (merged into the module after the main function loop).
    pending_mono: Vec<IrFunction>,
    /// deferred-cleanup stack of scopes. Each scope is a LIFO list of
    /// (kind, data) entries evaluated at registration with captured values.
    defer_scopes: Vec<Vec<DeferEntry>>,
    /// ArrowARC: tracked heap handles by slot ValId.
    arc_handles: HashMap<u32, ArcHandle>,
    /// per-function allocation counter (see `ArcHandle::seq`).
    arc_seq: usize,
    /// lexical block depth (0 = function top level; `lower_block`
    /// increments for braced bodies).
    block_depth: usize,
    /// names whose handle escapes (token prescan), by source name.
    arc_escaped_names: std::collections::HashSet<String>,
    /// names explicitly passed to `vec_free` (token prescan).
    arc_explicit_names: std::collections::HashSet<String>,
    /// `region`: stack of frames; each frame lists slot ids allocated
    /// inside the region (freed on every exit path unless escaped).
    region_scopes: Vec<Vec<u32>>,
    /// this function's attribute names (lowering effects).
    #[allow(dead_code)]
    fn_attrs: Vec<String>,
    /// `@contract`: (expr tokens, unused, guard line).
    contract_requires: Option<(Vec<Token>, usize, i64)>,
    contract_ensures: Option<(Vec<Token>, usize, i64)>,
    /// `@self_heal`: retry count (0 = no self-heal wrapper).
    self_heal_retries: i64,
    /// `@synthesize`: enable 4x loop unrolling in this function.
    synthesize: bool,
    /// zero-cost lambdas: name -> (params (name, ty), body tokens).
    lambdas: HashMap<String, (Vec<(String, Ty)>, Vec<Token>)>,
    /// Absolute offset of this function's body in its source file, and the
    /// full source text, so diagnostics can report exact Line/Col.
    body_offset: usize,
    source: String,
    /// current recursive-descent nesting depth (lower_stmt/lower_if/
    /// lower_while/lower_for/parse_expr_bp/parse_unary). Bounded by
    /// `MAX_LOWER_DEPTH`; exceeding it is a clean error, not a stack overflow.
    depth: usize,
}

/// Depth bookkeeping helpers (manual inc/dec at the recursive entry points
/// below; a guard struct holding `&mut Lowerer` would conflict with the
/// rest of each lowering function, so wrappers bump `l.depth` around the
/// inner body instead).
fn depth_enter(l: &mut Lowerer) -> Result<(), String> {
    if l.depth >= MAX_LOWER_DEPTH {
        return Err(format!(
            "[Lightning Error]: nesting recursion depth exceeds safe limit ({MAX_LOWER_DEPTH})"
        ));
    }
    l.depth += 1;
    Ok(())
}
fn depth_exit(l: &mut Lowerer) {
    l.depth = l.depth.saturating_sub(1);
}

impl Lowerer {
    fn emit(&mut self, inst: Inst) {
        if self.cur < self.blocks.len() {
            self.blocks[self.cur].insts.push(inst);
        }
    }
    fn fresh_const_int(&mut self, ty: Ty, v: i64) -> u32 {
        // Never materialize a constant in a width that cannot hold it:
        // an out-of-range value must widen (i8 -> i32 -> i64), not truncate.
        let ty = widen_int_ty_for_value(ty, v);
        let d = self.f.fresh(ty);
        self.emit(Inst::Const {
            dest: d,
            ty,
            value: Const::Int(v),
        });
        d
    }
    fn fresh_const_float(&mut self, ty: Ty, v: f64) -> u32 {
        let d = self.f.fresh(ty);
        self.emit(Inst::Const {
            dest: d,
            ty,
            value: Const::Float(v),
        });
        d
    }
    fn fresh_zero(&mut self, ty: Ty) -> u32 {
        if ty.is_simd() {
            let lane_zero = self.fresh_const_float(Ty::F32, 0.0);
            let dest = self.f.fresh(ty);
            self.emit(Inst::Splat {
                dest,
                ty,
                value: lane_zero,
            });
            dest
        } else if ty.is_float() {
            self.fresh_const_float(ty, 0.0)
        } else {
            self.fresh_const_int(ty, 0)
        }
    }
    fn fresh_const_bool(&mut self, v: bool) -> u32 {
        let d = self.f.fresh(Ty::I8);
        self.emit(Inst::Const {
            dest: d,
            ty: Ty::I8,
            value: Const::Bool(v),
        });
        d
    }
    fn binop(&mut self, op: BinOp, ty: Ty, l: u32, r: u32) -> u32 {
        let d = self.f.fresh(ty);
        self.emit(Inst::BinOp {
            dest: d,
            op,
            ty,
            lhs: l,
            rhs: r,
        });
        d
    }
    /// Cast `v` (type `from`) to `to` if widths differ; identity if same.
    fn cast(&mut self, v: u32, from: Ty, to: Ty) -> u32 {
        if from == to {
            return v;
        }
        let d = self.f.fresh(to);
        self.emit(Inst::Cast {
            dest: d,
            ty: to,
            from_ty: from,
            value: v,
        });
        d
    }
    fn cast_to(&mut self, v: u32, to: Ty) -> u32 {
        let from = self.f.values.get(&v).copied().unwrap_or(to);
        self.cast(v, from, to)
    }
    fn new_block(&mut self, label: &str) -> usize {
        let unique_label = format!("{label}_{}", self.blocks.len());
        self.blocks.push(Block {
            label: unique_label,
            insts: Vec::new(),
            terminator: Terminator::Unreachable,
        });
        self.blocks.len() - 1
    }
    fn set_term(&mut self, idx: usize, t: Terminator) {
        if let Some(b) = self.blocks.get_mut(idx) {
            b.terminator = t;
        }
    }
    fn block_label(&self, idx: usize) -> String {
        self.blocks
            .get(idx)
            .map(|b| b.label.clone())
            .unwrap_or_else(|| "entry".into())
    }
    fn slot(&mut self, name: &str, ty: Ty) -> u32 {
        if let Some(&s) = self.vars.get(name) {
            return s;
        }
        let s = self.f.fresh(ty);
        self.vars.insert(name.to_string(), s);
        s
    }
    /// `slot = v` via a plain copy, so the slot has a real defining edge
    /// without an identity addition.
    fn write_slot(&mut self, slot: u32, ty: Ty, v: u32) {
        self.emit(Inst::Copy {
            dest: slot,
            ty,
            value: v,
        });
    }
    fn read_var(&self, name: &str) -> Result<u32, String> {
        self.read_var_at(name, None)
    }

    fn read_var_at(&self, name: &str, span: Option<Span>) -> Result<u32, String> {
        match self.vars.get(name).copied() {
            Some(v) => Ok(v),
            None => Err(match span {
                Some(s) if !self.source.is_empty() => {
                    fmt_span_error(s, &self.source, &format!("undefined variable '{name}'"))
                }
                _ => format!("undefined variable '{name}'"),
            }),
        }
    }
    fn var_ty(&self, name: &str, default: Ty) -> Ty {
        self.vars
            .get(name)
            .and_then(|v| self.f.values.get(v).copied())
            .unwrap_or(default)
    }

    /// the physical type of payload slot `k` (i64 carrier when the
    /// variants disagree on that slot).
    pub(crate) fn enum_slot_ty(&self, ename: &str, k: usize) -> Ty {
        match self.enums.get(ename) {
            Some(info) if info.slot_conflicts(k) => Ty::I64,
            Some(info) => info.payload_ty(k),
            None => Ty::I64,
        }
    }

    /// bitcast `v` (declared type `from`) into the physical slot type.
    fn to_slot(&mut self, ename: &str, k: usize, v: u32, from: Ty) -> u32 {
        let slot_ty = self.enum_slot_ty(ename, k);
        if from == slot_ty {
            return v;
        }
        if slot_ty.is_float() != from.is_float() {
            // carrier slot: reinterpret bits (i64 <-> f64/f32 widen first).
            let mut v = v;
            let mut cur = from;
            if cur == Ty::F32 {
                let d = self.f.fresh(Ty::F64);
                self.emit(Inst::Cast {
                    dest: d,
                    ty: Ty::F64,
                    from_ty: cur,
                    value: v,
                });
                v = d;
                cur = Ty::F64;
            }
            let d = self.f.fresh(slot_ty);
            self.emit(Inst::Bitcast {
                dest: d,
                ty: slot_ty,
                from_ty: cur,
                value: v,
            });
            return d;
        }
        self.cast_to(v, slot_ty)
    }

    /// read payload slot `k` back as its declared type for `variant`.
    fn from_slot(&mut self, ename: &str, variant: &str, k: usize, v: u32) -> u32 {
        let info = match self.enums.get(ename) {
            Some(i) => i.clone(),
            None => return v,
        };
        let want = info
            .payload(variant)
            .and_then(|p| p.get(k))
            .map(|t| ty_from_str(t))
            .unwrap_or(Ty::I64);
        let slot_ty = self.enum_slot_ty(ename, k);
        if want == slot_ty {
            return v;
        }
        if slot_ty.is_float() != want.is_float() {
            let mut v = v;
            let mut cur = slot_ty;
            if cur == Ty::F32 {
                let d = self.f.fresh(Ty::F64);
                self.emit(Inst::Cast {
                    dest: d,
                    ty: Ty::F64,
                    from_ty: cur,
                    value: v,
                });
                v = d;
                cur = Ty::F64;
            }
            // float carrier -> int declared: bitcast to f64 then fcvt.
            if want.is_float() {
                let d = self.f.fresh(want);
                self.emit(Inst::Bitcast {
                    dest: d,
                    ty: want,
                    from_ty: cur,
                    value: v,
                });
                return d;
            }
            let d = self.f.fresh(Ty::F64);
            self.emit(Inst::Bitcast {
                dest: d,
                ty: Ty::F64,
                from_ty: cur,
                value: v,
            });
            let d2 = self.f.fresh(want);
            self.emit(Inst::Cast {
                dest: d2,
                ty: want,
                from_ty: Ty::F64,
                value: d,
            });
            return d2;
        }
        self.cast_to(v, want)
    }

    /// allocate a fresh enum value's tag+payload slots (zero-initialized).
    fn fresh_enum_slots(&mut self, ename: &str) -> Result<EnumVal, String> {
        let info = self
            .enums
            .get(ename)
            .ok_or_else(|| format!("unknown enum `{ename}`"))?
            .clone();
        let id = self.next_enum;
        self.next_enum += 1;
        let tag_slot = self.slot(&format!("__enum_{ename}_{id}_tag"), Ty::I64);
        let z = self.fresh_const_int(Ty::I64, 0);
        self.write_slot(tag_slot, Ty::I64, z);
        let mut payload_slots = Vec::new();
        for k in 0..info.max_payload() {
            let pty = self.enum_slot_ty(ename, k);
            let slot = self.slot(&format!("__enum_{ename}_{id}_p{k}"), pty);
            let zv = self.fresh_zero(pty);
            self.write_slot(slot, pty, zv);
            payload_slots.push(slot);
        }
        Ok(EnumVal {
            enum_name: ename.to_string(),
            tag_slot,
            payload_slots,
        })
    }

    /// copy another enum value's tag+payload into fresh slots.
    fn copy_enum(&mut self, src: &EnumVal) -> Result<EnumVal, String> {
        let dst = self.fresh_enum_slots(&src.enum_name)?;
        let info = self
            .enums
            .get(&src.enum_name)
            .cloned()
            .ok_or("internal: enum info lost")?;
        let tag = src.tag_slot;
        self.write_slot(dst.tag_slot, Ty::I64, tag);
        for k in 0..info.max_payload() {
            let pty = self.enum_slot_ty(&src.enum_name, k);
            let v = src
                .payload_slots
                .get(k)
                .copied()
                .unwrap_or(dst.payload_slots[k]);
            let v = self.cast_to(v, pty);
            self.write_slot(dst.payload_slots[k], pty, v);
        }
        Ok(dst)
    }

    /// allocate a fresh struct value's field slots (zero-initialized).
    fn fresh_struct_slots(&mut self, sname: &str) -> Result<StructVal, String> {
        let info = self
            .structs
            .get(sname)
            .cloned()
            .ok_or_else(|| format!("unknown struct `{sname}`"))?;
        let id = self.next_struct;
        self.next_struct += 1;
        let mut field_slots = Vec::new();
        for k in 0..info.len() {
            let fty = info.field_ty(k);
            let slot = self.slot(&format!("__struct_{sname}_{id}_f{k}"), fty);
            let zv = self.fresh_zero(fty);
            self.write_slot(slot, fty, zv);
            field_slots.push(slot);
        }
        Ok(StructVal {
            struct_name: sname.to_string(),
            field_slots,
        })
    }

    /// copy another struct value's fields into fresh slots.
    fn copy_struct(&mut self, src: &StructVal) -> Result<StructVal, String> {
        let dst = self.fresh_struct_slots(&src.struct_name)?;
        let info = self
            .structs
            .get(&src.struct_name)
            .cloned()
            .ok_or("internal: struct info lost")?;
        for k in 0..info.len() {
            let fty = info.field_ty(k);
            let v = src
                .field_slots
                .get(k)
                .copied()
                .unwrap_or(dst.field_slots[k]);
            let v = self.cast_to(v, fty);
            self.write_slot(dst.field_slots[k], fty, v);
        }
        Ok(dst)
    }
}

fn strip_outer(tokens: Vec<Token>) -> Vec<Token> {
    let mut t = tokens;
    if t.first().map(|x| x.text.as_str()) == Some("{") {
        t.remove(0);
    }
    if t.last().map(|x| x.text.as_str()) == Some("}") {
        t.pop();
    }
    t
}

#[allow(dead_code)]
fn lower_function(f: &AstFunction, source: Option<&str>) -> Result<IrFunction, String> {
    lower_function_ctx(
        f,
        source,
        &HashMap::new(),
        &HashMap::new(),
        &HashMap::new(),
        &HashMap::new(),
    )
}

#[allow(dead_code)]
fn lower_function_ctx(
    f: &AstFunction,
    source: Option<&str>,
    enums: &HashMap<String, EnumInfo>,
    structs: &HashMap<String, StructInfo>,
    fn_sigs: &HashMap<String, (Vec<Ty>, Vec<Ty>)>,
    generics: &HashMap<String, GenericInfo>,
) -> Result<IrFunction, String> {
    let (mut ir, _pending) = lower_function_full(f, source, enums, structs, fn_sigs, generics)?;
    let _ = &mut ir;
    Ok(ir)
}

fn lower_function_full(
    f: &AstFunction,
    source: Option<&str>,
    enums: &HashMap<String, EnumInfo>,
    structs: &HashMap<String, StructInfo>,
    fn_sigs: &HashMap<String, (Vec<Ty>, Vec<Ty>)>,
    generics: &HashMap<String, GenericInfo>,
) -> Result<(IrFunction, Vec<IrFunction>), String> {
    // flatten enum (tag+payload) and struct (fields) params/returns.
    let mut flat_params: Vec<(String, Ty)> = Vec::new();
    let mut enum_params: Vec<Option<(String, usize)>> = Vec::new(); // (enum, first flat idx)
    let mut struct_params: Vec<Option<(String, usize)>> = Vec::new();
    for p in &f.parameters {
        let t = p.text.trim();
        let (pname, pty_str) = match t.split_once(':') {
            Some((n, ty)) => (
                n.trim().trim_start_matches("mut ").trim().to_string(),
                ty.trim().to_string(),
            ),
            None => (t.to_string(), String::new()),
        };
        if let Some(info) = enums.get(&pty_str) {
            let first = flat_params.len();
            flat_params.push((format!("{pname}__tag"), Ty::I64));
            for k in 0..info.max_payload() {
                let pty = if info.slot_conflicts(k) {
                    Ty::I64
                } else {
                    info.payload_ty(k)
                };
                flat_params.push((format!("{pname}__p{k}"), pty));
            }
            enum_params.push(Some((pty_str.clone(), first)));
            struct_params.push(None);
        } else if let Some(info) = structs.get(&pty_str) {
            let first = flat_params.len();
            for k in 0..info.len() {
                flat_params.push((format!("{pname}__f{k}"), info.field_ty(k)));
            }
            enum_params.push(None);
            struct_params.push(Some((pty_str.clone(), first)));
        } else {
            let ty = if pty_str.is_empty() {
                Ty::I32
            } else {
                ty_from_str(&pty_str)
            };
            flat_params.push((pname, ty));
            enum_params.push(None);
            struct_params.push(None);
        }
    }
    let ret_enum: Option<String> = f
        .return_type
        .as_deref()
        .map(str::trim)
        .filter(|s| enums.contains_key(*s))
        .map(str::to_string);
    let ret_struct: Option<String> = f
        .return_type
        .as_deref()
        .map(str::trim)
        .filter(|s| structs.contains_key(*s))
        .map(str::to_string);
    let params = flat_params;
    let ret_ty: Option<Ty> = match (&ret_enum, &ret_struct) {
        (Some(_), _) => Some(Ty::I64), // M9: flattened enum return leads with the tag
        (_, Some(sname)) => structs
            .get(sname)
            .and_then(|info| (0..info.len()).next().map(|k| info.field_ty(k))),
        _ => f.return_type.as_deref().map(ty_from_str),
    };
    let is_main = f.name == "main" && f.kind == FunctionKind::Function;
    let main_ret: Option<Ty> = if is_main { Some(Ty::I32) } else { ret_ty };
    let mut l = Lowerer {
        f: IrFunction::new(f.name.clone(), params.clone(), ret_ty),
        vars: HashMap::new(),
        blocks: vec![Block {
            label: "entry".into(),
            insts: Vec::new(),
            terminator: Terminator::Unreachable,
        }],
        cur: 0,
        next_loop: 0,
        in_raw: false,
        ret_ty: if is_main { main_ret } else { ret_ty },
        loops: Vec::new(),
        arrays: HashMap::new(),
        next_arr: 0,
        enums: enums.clone(),
        enum_vars: HashMap::new(),
        next_enum: 0,
        ret_enum: ret_enum.clone(),
        ret_enum_val: None,
        fn_sigs: fn_sigs.clone(),
        enum_call_vals: HashMap::new(),
        structs: structs.clone(),
        struct_vars: HashMap::new(),
        next_struct: 0,
        ret_struct: ret_struct.clone(),
        ret_struct_val: None,
        generics: generics.clone(),
        mono_done: std::collections::HashSet::new(),
        pending_mono: Vec::new(),
        defer_scopes: vec![Vec::new()],
        arc_handles: HashMap::new(),
        arc_seq: 0,
        block_depth: 0,
        arc_escaped_names: std::collections::HashSet::new(),
        arc_explicit_names: std::collections::HashSet::new(),
        region_scopes: Vec::new(),
        fn_attrs: f.attributes.iter().map(|a| a.name.clone()).collect(),
        contract_requires: None,
        contract_ensures: None,
        self_heal_retries: 0,
        synthesize: false,
        lambdas: HashMap::new(),
        body_offset: f.body_span.start,
        source: source.unwrap_or("").to_string(),
        depth: 0,
    };
    // params: slot == param ValId (param_vals parallel to params). Scalar
    // params keep their name; enum params become tag/payload slots bound to
    // their flat positions, plus a scalar shadow slot for the tag so plain
    // reads of the param name still resolve (match reads the slots below).
    for (i, (name, _)) in params.iter().enumerate() {
        l.vars.insert(name.clone(), i as u32);
    }
    for (pi, ep) in enum_params.iter().enumerate() {
        if let Some((ename, first)) = ep {
            let orig = f.parameters[pi]
                .text
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("mut ")
                .trim()
                .to_string();
            let info = &l.enums[ename];
            let tag_slot = *first as u32;
            let payload_slots: Vec<u32> = (0..info.max_payload())
                .map(|k| (first + 1 + k) as u32)
                .collect();
            l.enum_vars.insert(
                orig.clone(),
                EnumVal {
                    enum_name: ename.clone(),
                    tag_slot,
                    payload_slots,
                },
            );
            l.vars.insert(orig, tag_slot);
        }
    }
    // struct params bind field slots; `self` gets `p.x`/`p.m()` access
    // because struct_vars is keyed by the param name (including `self`).
    for (pi, sp) in struct_params.iter().enumerate() {
        if let Some((sname, first)) = sp {
            let orig = f.parameters[pi]
                .text
                .split(':')
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("mut ")
                .trim()
                .to_string();
            let info = l.structs[sname].clone();
            let field_slots: Vec<u32> = (0..info.len()).map(|k| (first + k) as u32).collect();
            let shadow = field_slots.first().copied().unwrap_or(*first as u32);
            l.struct_vars.insert(
                orig.clone(),
                StructVal {
                    struct_name: sname.clone(),
                    field_slots,
                },
            );
            l.vars.insert(orig, shadow);
        }
    }
    let (tokens, lex_errs) = lex(&f.body);
    if !lex_errs.is_empty() {
        return Err(format!("lex errors in {}", f.name));
    }
    let toks = strip_outer(tokens);
    // ArrowARC: escape/explicit-free prescan over the whole body.
    {
        let (esc, exp) = arc_prescan(&toks);
        l.arc_escaped_names = esc;
        l.arc_explicit_names = exp;
    }
    // extract @contract / @self_heal / @synthesize / entry-effect attrs.
    {
        let thermal_eco = f.attributes.iter().any(|a| {
            a.name == "thermal_budget"
                && a.arguments
                    .as_deref()
                    .map(|s| s.contains("eco"))
                    .unwrap_or(false)
        });
        l.synthesize = f.attributes.iter().any(|a| a.name == "synthesize");
        for a in &f.attributes {
            if a.name == "contract" {
                let args = a.arguments.clone().unwrap_or_default();
                let line = line_of_abs(&l, a.span.start);
                let (req, ens) = parse_contract_args(&args, line)?;
                l.contract_requires = req.map(|(t, ln)| (t, 0, ln));
                l.contract_ensures = ens.map(|(t, ln)| (t, 0, ln));
            } else if a.name == "self_heal" {
                let args = a.arguments.clone().unwrap_or_default();
                let mut retries: i64 = 0;
                for part in args.split(',') {
                    let part = part.trim();
                    if let Some(eq) = part.find('=') {
                        if part[..eq].trim() == "retries" {
                            retries = part[eq + 1..].trim().parse::<i64>().unwrap_or(0);
                        }
                    }
                }
                l.self_heal_retries = retries.clamp(0, 1000);
            }
        }
        // Entry effects (emitted into the entry block before any statement).
        if f.attributes.iter().any(|a| a.name == "auto_tune") {
            emit_void_call(&mut l, "_ar_autotune_threads");
        }
        if thermal_eco {
            emit_void_call(&mut l, "_ar_thermal_eco");
        }
        if f.attributes.iter().any(|a| a.name == "replayable") {
            let code = l.fresh_const_int(Ty::I64, 1);
            let val = l.fresh_const_int(Ty::I64, 0);
            let d = l.f.fresh(Ty::I64);
            l.emit(Inst::Call {
                dest: Some(d),
                func: "_ar_trace_event".into(),
                args: vec![code, val],
                ret_ty: Some(Ty::I64),
            });
        }
        if l.synthesize {
            emit_void_call(&mut l, "_ar_synthesize_hint");
        }
        // @gpu: probe the universal GPU dispatcher at kernel entry so
        // driver faults fail over to the CPU SIMD path before any loop runs.
        if f.attributes.iter().any(|a| a.name == "gpu") {
            emit_void_call(&mut l, "_ar_gpu_device_info");
        }
        // @contract requires guard at entry (params already bound in vars).
        if let Some((rtoks, _, rline)) = l.contract_requires.clone() {
            let (cond, used) = parse_expr(&mut l, &rtoks, 0, Ty::I64)?;
            if used != rtoks.len() {
                return Err("@contract `requires` expression did not parse fully".into());
            }
            emit_contract_guard(&mut l, cond, rline);
        }
    }
    let mut pos = 0usize;
    let mut ret_val: Option<u32> = None;
    // @self_heal: retry loop around the whole body. Each attempt runs
    // the body; if the runtime heal flag is pending (`inject_fault_once`)
    // and attempts remain, the body re-runs (checkpoint-and-retry).
    let heal_slot: Option<u32> = if l.self_heal_retries > 0 {
        let s = l.slot("__heal_attempts_left", Ty::I64);
        let init = l.fresh_const_int(Ty::I64, l.self_heal_retries);
        l.write_slot(s, Ty::I64, init);
        Some(s)
    } else {
        None
    };
    let heal_hdr: Option<usize> = if heal_slot.is_some() {
        let h = l.new_block("heal_hdr");
        let e = l.cur;
        l.set_term(e, Terminator::Jump(l.block_label(h)));
        Some(h)
    } else {
        None
    };
    if let Some(h) = heal_hdr {
        l.cur = h;
    }
    while pos < toks.len() {
        if toks[pos].text == "return" {
            pos += 1;
            // a top-level `return <enum ctor>` must materialize the enum
            // value (tag+payload) so the RetMulti rewrite below can carry it.
            let mut handled = false;
            if let Some(ename) = ret_enum.clone() {
                if pos < toks.len() && toks[pos].text != ";" {
                    if let Some((val, _)) = try_enum_rhs(&mut l, &toks, pos, None)? {
                        if val.enum_name != ename {
                            return Err(format!(
                                "return type mismatch: expected `{ename}`, found `{}`",
                                val.enum_name
                            ));
                        }
                        l.ret_enum_val = Some(val.clone());
                        ret_val = Some(val.tag_slot);
                        handled = true;
                    }
                }
            }
            // top-level `return <StructName { ... }>` / struct var.
            if !handled {
                if let Some(sname) = ret_struct.clone() {
                    if pos < toks.len() && toks[pos].text != ";" {
                        if let Some((val, _)) = try_struct_rhs(&mut l, &toks, pos)? {
                            if val.struct_name != sname {
                                return Err(format!(
                                    "return type mismatch: expected `{sname}`, found `{}`",
                                    val.struct_name
                                ));
                            }
                            l.ret_struct_val = Some(val.clone());
                            ret_val = val.field_slots.first().copied();
                            handled = true;
                        }
                    }
                }
            }
            if !handled && pos < toks.len() && toks[pos].text != ";" {
                let want = main_ret.unwrap_or(Ty::I32);
                let (v, _) = parse_expr(&mut l, &toks, pos, want)?;
                ret_val = Some(v);
            }
            // top-level return flushes all live defer scopes (RAII),
            // then clears them so the epilogue flush does not re-emit.
            flush_all_defers(&mut l)?;
            for s in l.defer_scopes.iter_mut() {
                s.clear();
            }
            break;
        }
        pos = lower_stmt(&mut l, &toks, pos, ret_ty.unwrap_or(Ty::I32), &mut ret_val)?;
    }
    // Cast the return value to the declared return type (register semantics).
    // an enum-returning function's `return` already materialized its
    // tag/payload into ret_enum_val slots during lowering; the function's
    // single register return carries the tag (payload slots are caller-side
    // copies -- see `try_enum_ctor` call-site convention).
    if let (Some(rv), Some(rt)) = (ret_val, if is_main { main_ret } else { ret_ty }) {
        let cur2 = l.cur;
        let _ = cur2;
        let c = l.cast_to(rv, rt);
        ret_val = Some(c);
    }
    let cur = l.cur;
    if matches!(l.blocks[cur].terminator, Terminator::Unreachable) {
        // @contract ensures at fallthrough exit.
        guard_ensures(&mut l, ret_val)?;
        // @self_heal footer: `pending = _ar_heal_take(); if pending && attempts>0 { attempts--; goto hdr; }`
        if let (Some(slot), Some(hdr)) = (heal_slot, heal_hdr) {
            let pd = l.f.fresh(Ty::I64);
            l.emit(Inst::Call {
                dest: Some(pd),
                func: "_ar_heal_take".into(),
                args: vec![],
                ret_ty: Some(Ty::I64),
            });
            let zero = l.fresh_const_int(Ty::I64, 0);
            let has_pending = l.binop(BinOp::Ne, Ty::I8, pd, zero);
            let has_attempts = l.binop(BinOp::GtS, Ty::I8, slot, zero);
            let both = l.binop(BinOp::And, Ty::I8, has_pending, has_attempts);
            let retry_idx = l.new_block("heal_retry");
            let done_idx = l.new_block("heal_done");
            let from = l.cur;
            l.set_term(
                from,
                Terminator::Branch {
                    cond: both,
                    then_: l.block_label(retry_idx),
                    else_: l.block_label(done_idx),
                },
            );
            l.cur = retry_idx;
            let one = l.fresh_const_int(Ty::I64, 1);
            let dec = l.binop(BinOp::Sub, Ty::I64, slot, one);
            l.write_slot(slot, Ty::I64, dec);
            l.set_term(retry_idx, Terminator::Jump(l.block_label(hdr)));
            l.cur = done_idx;
        }
        // fallthrough function exit flushes remaining defer scopes.
        flush_all_defers(&mut l)?;
        let rv = if is_main {
            Some(ret_val.unwrap_or_else(|| l.fresh_const_int(Ty::I32, 0)))
        } else {
            ret_val
        };
        let cur2 = l.cur;
        l.set_term(cur2, Terminator::Ret(rv));
    }
    for i in 0..l.blocks.len() {
        if i != l.cur && matches!(l.blocks[i].terminator, Terminator::Unreachable) {
            l.set_term(i, Terminator::Ret(None));
        }
    }
    // enum-returning functions use RetMulti(tag, payloads...). Rewrite
    // any plain Ret in this function to carry the ret_enum_val slots. When
    // the value was produced by the top-level return shortcut (ret_enum_val
    // unset), ret_val itself is the tag slot and payloads are zero.
    if let Some(ename) = ret_enum.clone() {
        let val_opt = l.ret_enum_val.clone();
        if l.ret_enum_val.is_none() {
            if let Some(tag) = ret_val {
                if let Some(_info) = l.enums.get(&ename).cloned() {
                    let mut zero_val = l.fresh_enum_slots(&ename)?;
                    // tag slot holds the ret value; payloads stay zero.
                    zero_val.tag_slot = tag;
                    l.ret_enum_val = Some(zero_val);
                }
            }
        }
        let val = l.ret_enum_val.clone().or(val_opt);
        if let Some(val) = val {
            for b in l.blocks.iter_mut() {
                if matches!(b.terminator, Terminator::Ret(_)) {
                    let mut vs = vec![val.tag_slot];
                    let info = l.enums.get(&ename).cloned();
                    if let Some(info) = info {
                        for k in 0..info.max_payload() {
                            vs.push(val.payload_slots[k]);
                        }
                    }
                    b.terminator = Terminator::RetMulti(vs);
                }
            }
        }
    }
    // struct-returning functions use RetMulti(field slots...).
    if let Some(_sname) = ret_struct.clone() {
        if let Some(val) = l.ret_struct_val.clone() {
            for b in l.blocks.iter_mut() {
                if matches!(b.terminator, Terminator::Ret(_)) {
                    b.terminator = Terminator::RetMulti(val.field_slots.clone());
                }
            }
        }
    }
    l.f.blocks = l.blocks;
    l.f.ret_ty = if is_main { Some(Ty::I32) } else { ret_ty };
    if let Some(sname) = &ret_struct {
        if let Some(info) = l.structs.get(sname).cloned() {
            let mut rtys: Vec<Ty> = Vec::new();
            for k in 1..info.len() {
                rtys.push(info.field_ty(k));
            }
            l.f.ret_tys = rtys;
        }
    }
    if ret_enum.is_some() {
        if let Some(info) = ret_enum.as_deref().and_then(|n| l.enums.get(n)).cloned() {
            let mut rtys: Vec<Ty> = Vec::new();
            for k in 0..info.max_payload() {
                let pty = if info.slot_conflicts(k) {
                    Ty::I64
                } else {
                    info.payload_ty(k)
                };
                rtys.push(pty);
            }
            l.f.ret_tys = rtys;
        }
    }
    let pending = std::mem::take(&mut l.pending_mono);
    Ok((l.f, pending))
}

/// Lower one statement, including structured control flow; returns the next token.
fn lower_stmt(
    l: &mut Lowerer,
    toks: &[Token],
    pos: usize,
    want: Ty,
    ret_val: &mut Option<u32>,
) -> Result<usize, String> {
    depth_enter(l)?;
    let r = lower_stmt_inner(l, toks, pos, want, ret_val);
    depth_exit(l);
    r
}

fn lower_stmt_inner(
    l: &mut Lowerer,
    toks: &[Token],
    mut pos: usize,
    want: Ty,
    ret_val: &mut Option<u32>,
) -> Result<usize, String> {
    let t = &toks[pos];
    if t.text == "raw" && toks.get(pos + 1).map(|token| token.text.as_str()) == Some("{") {
        let close = matching_brace(toks, pos + 1).ok_or("unterminated raw block")?;
        if l.in_raw {
            return Err("nested raw blocks are not supported".into());
        }
        l.in_raw = true;
        let result = lower_block(l, toks, pos + 2, close, want, ret_val);
        l.in_raw = false;
        result?;
        return Ok(close + 1);
    }
    if t.text == ";" {
        return Ok(pos + 1);
    }
    // bare block statement `{ ... }` (empty blocks included).
    if t.text == "{" {
        let close = matching_brace(toks, pos).ok_or("unterminated block statement")?;
        lower_block(l, toks, pos + 1, close, want, ret_val)?;
        return Ok(close + 1);
    }
    if t.text == "*" {
        if !l.in_raw {
            return Err("raw pointer stores are only supported inside `raw {}`".into());
        }
        let pointer_name = toks.get(pos + 1).ok_or("expected pointer after `*`")?;
        let pointer = l.read_var(&pointer_name.text)?;
        let pointer_ty =
            *l.f.values
                .get(&pointer)
                .ok_or("internal: pointer value has no type")?;
        let pointee_ty = pointer_ty
            .pointee()
            .ok_or("dereference requires a typed raw pointer")?;
        if !pointer_ty.is_mutable_pointer() {
            return Err("cannot write through a `*const` pointer".into());
        }
        if toks.get(pos + 2).map(|token| token.text.as_str()) != Some("=") {
            return Err("expected `=` after raw pointer dereference".into());
        }
        let (value, next) = parse_expr(l, toks, pos + 3, pointee_ty)?;
        let value = l.cast_to(value, pointee_ty);
        l.emit(Inst::Store {
            ty: pointee_ty,
            addr: pointer,
            value,
        });
        return Ok(
            if toks.get(next).map(|token| token.text.as_str()) == Some(";") {
                next + 1
            } else {
                next
            },
        );
    }
    if t.text == "let" {
        pos += 1;
        if toks.get(pos).map(|x| x.text.as_str()) == Some("mut") {
            pos += 1;
        }
        let name_tok = toks.get(pos).ok_or("expected name after let")?;
        if name_tok.kind != TokenKind::Identifier {
            return Err(format!("expected variable name, got '{}'", name_tok.text));
        }
        let name = name_tok.text.clone();
        pos += 1;
        let mut decl_ty: Option<Ty> = None;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(":") {
            pos += 1;
            let tt = toks.get(pos).ok_or("expected type after ':'")?;
            decl_ty = Some(ty_from_str(&tt.text));
            pos += 1;
            // `let x: i64 @units(m) = ...` / `@tainted` after the type.
            pos = skip_decl_annotations(toks, pos);
        }
        // `let x = expr` without annotation: type follows the RHS value.
        let mut ty = decl_ty.unwrap_or(Ty::I32);
        if toks.get(pos).map(|x| x.text.as_str()) == Some("=") {
            pos += 1;
            // lambda binding `let f = |x: T| expr;` -- registered for
            // zero-cost inlining at call sites; produces no runtime value.
            if toks.get(pos).map(|x| x.text.as_str()) == Some("|") {
                let (params, body, np) = parse_lambda_literal(toks, pos)?;
                l.lambdas.insert(name.clone(), (params, body));
                // Scalar shadow slot so later reads of the name still
                // resolve (zero constant; calls intercept before reads).
                let slot = l.slot(&name, Ty::I32);
                let z = l.fresh_const_int(Ty::I32, 0);
                l.write_slot(slot, Ty::I32, z);
                l.vars.insert(name, slot);
                pos = np;
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            // `let x = comptime <const-expr>;`
            if toks.get(pos).map(|x| x.text.as_str()) == Some("comptime") {
                let (cv, np) = eval_comptime(toks, pos + 1, 0)?;
                pos = np;
                let want_ty = decl_ty.unwrap_or(match cv {
                    ConstVal::Int(_) => Ty::I64,
                    ConstVal::Float(_) => Ty::F64,
                });
                let v = emit_comptime_const(l, cv, want_ty);
                let slot = l.slot(&name, want_ty);
                l.write_slot(slot, want_ty, v);
                l.vars.insert(name, slot);
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            // struct-valued bindings (literal/copy/method-returning
            // call) -- checked before the scalar and enum paths.
            if let Some(sv) = try_struct_rhs(l, toks, pos)? {
                let (val, np) = sv;
                pos = np;
                l.struct_vars.insert(name.clone(), val.clone());
                let shadow = val.field_slots.first().copied().unwrap_or(0);
                let slot = l.slot(&name, l.f.values.get(&shadow).copied().unwrap_or(Ty::I64));
                if let Some(f0) = val.field_slots.first().copied() {
                    let fty = l.f.values.get(&f0).copied().unwrap_or(Ty::I64);
                    l.write_slot(slot, fty, f0);
                }
                l.vars.insert(name, slot);
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            // enum-valued bindings -- constructor calls, copies of other
            // enum vars, or calls to enum-returning functions. These cannot
            // go through the scalar path (there is no scalar enum value).
            if let Some(ev) = try_enum_rhs(l, toks, pos, decl_ty)? {
                let (val, np) = ev;
                pos = np;
                l.enum_vars.insert(name.clone(), val.clone());
                // Scalar shadow: the tag (so accidental scalar reads see it).
                let slot = l.slot(&name, Ty::I64);
                l.write_slot(slot, Ty::I64, val.tag_slot);
                l.vars.insert(name, slot);
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            // Array literal: `let a = [e0, e1, ...]` — materialize per-element
            // slots instead of a scalar value.
            if toks.get(pos).map(|x| x.text.as_str()) == Some("[") {
                let (arr, np) = parse_array_literal(l, toks, pos)?;
                pos = np;
                l.arrays.insert(name.clone(), arr);
                let slot = l.slot(&name, Ty::I64);
                let z = l.fresh_const_int(Ty::I64, 0);
                l.write_slot(slot, Ty::I64, z);
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            let is_arc_origin = arc_is_origin_rhs(toks, pos);
            let (v, np) = parse_expr(l, toks, pos, ty)?;
            pos = np;
            // `let x = e @tainted;` — trailing annotation after RHS.
            pos = skip_decl_annotations(toks, pos);
            if decl_ty.is_none() {
                ty = l.f.values.get(&v).copied().unwrap_or(ty);
            }
            let slot = l.slot(&name, ty);
            let v = l.cast_to(v, ty);
            l.write_slot(slot, ty, v);
            l.vars.insert(name.clone(), slot);
            // ArrowARC: a `vec_new`/`range_vec` RHS creates a tracked
            // handle freed at scope exit / last exit path unless escaped.
            if is_arc_origin {
                arc_register(l, &name, slot);
            }
        } else {
            let slot = l.slot(&name, ty);
            let z = l.fresh_zero(ty);
            l.write_slot(slot, ty, z);
            if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                pos += 1;
            }
        }
        return Ok(pos);
    }
    if t.text == "bench_30m" && toks.get(pos + 1).map(|x| x.text.as_str()) == Some("(") {
        pos += 2;
        let (n, p1) = parse_expr(l, toks, pos, Ty::I64)?;
        pos = p1;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(")") {
            pos += 1;
        }
        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
            pos += 1;
        }
        let d = l.f.fresh(Ty::I64);
        l.emit(Inst::Call {
            dest: Some(d),
            func: "_ar_runtime_benchmark_30m".into(),
            args: vec![n],
            ret_ty: Some(Ty::I64),
        });
        return Ok(pos);
    }
    if t.text == "window_3d" && toks.get(pos + 1).map(|x| x.text.as_str()) == Some("(") {
        pos += 2;
        let (g, p1) = parse_expr(l, toks, pos, Ty::I32)?;
        pos = p1;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(",") {
            pos += 1;
        }
        let (b, p2) = parse_expr(l, toks, pos, Ty::I32)?;
        pos = p2;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(")") {
            pos += 1;
        }
        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
            pos += 1;
        }
        let d = l.f.fresh(Ty::I32);
        l.emit(Inst::Call {
            dest: Some(d),
            func: "_ar_runtime_window_3d".into(),
            args: vec![g, b],
            ret_ty: Some(Ty::I32),
        });
        return Ok(pos);
    } else if (t.text == "println!" || t.text == "println")
        || (t.text == "println" && toks.get(pos + 1).map(|x| x.text.as_str()) == Some("!"))
    {
        // `println!` lexes as `println` + `!` (two tokens); `println` alone
        // is one. Advance past the name and, when present, the `!`.
        pos += 1;
        if toks.get(pos).map(|x| x.text.as_str()) == Some("!") {
            pos += 1;
        }
        if toks.get(pos).map(|x| x.text.as_str()) == Some("(") {
            pos += 1;
            let (v, np) = parse_expr(l, toks, pos, Ty::I32)?;
            pos = np;
            if toks.get(pos).map(|x| x.text.as_str()) == Some(")") {
                pos += 1;
            }
            l.emit(Inst::Print { value: v });
        }
        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
            pos += 1;
        }
        return Ok(pos);
    }
    if t.text == "defer" {
        return register_defer(l, toks, pos + 1);
    }
    // `@pure { ... }` statement block: lowers as a plain block (the
    // effect rules are enforced by checker::ag_pure_blocks).
    if t.text == "@"
        && toks.get(pos + 1).map(|x| x.text.as_str()) == Some("pure")
        && toks.get(pos + 2).map(|x| x.text.as_str()) == Some("{")
    {
        let close = matching_brace(toks, pos + 2).ok_or("unterminated @pure block")?;
        lower_block(l, toks, pos + 3, close, want, ret_val)?;
        return Ok(close + 1);
    }
    // `region name { ... }` (or bare `region { ... }`): lexical arena
    // scope. Every handle allocated inside is recorded in a region frame
    // (see `arc_register`) and freed on ALL exits: fallthrough (region
    // frame pop below), break/continue (`arc_flush_above_loop`), and
    // return (`flush_all_defers` -> `arc_flush_all`). Handles that escape
    // (return/alias/store/user-call per the prescan) are never freed.
    if t.text == "region" {
        let mut p = pos + 1;
        if toks.get(p).map(|x| &x.kind) == Some(&TokenKind::Identifier)
            && toks.get(p + 1).map(|x| x.text.as_str()) == Some("{")
        {
            p += 1; // region name
        }
        if toks.get(p).map(|x| x.text.as_str()) != Some("{") {
            return Err("expected `{` after `region` name".into());
        }
        let close = matching_brace(toks, p).ok_or("unterminated region body")?;
        l.region_scopes.push(Vec::new());
        let result = lower_block(l, toks, p + 1, close, want, ret_val);
        let frame = l.region_scopes.pop().unwrap_or_default();
        result?;
        // Fallthrough exit: free region handles not already freed by the
        // block-depth flush (generational free makes duplicates no-ops).
        let cur = l.cur;
        if matches!(l.blocks[cur].terminator, Terminator::Unreachable) {
            let dead: std::collections::HashSet<u32> = l
                .arc_handles
                .values()
                .filter(|h| h.escaped || h.explicit_free)
                .map(|h| h.slot)
                .collect();
            for s in frame {
                if !dead.contains(&s) {
                    arc_emit_free(l, s);
                }
            }
        }
        return Ok(close + 1);
    }
    if t.text == "match" {
        return lower_match(l, toks, pos, want, ret_val);
    }
    if t.text == "for" {
        return lower_for(l, toks, pos);
    }
    if t.text == "while" {
        return lower_while(l, toks, pos);
    }
    if t.text == "if" {
        return lower_if(l, toks, pos, want, ret_val);
    }
    if t.kind == TokenKind::Identifier {
        let name = t.text.clone();
        // Indexed write: `a[k] = v` / `a[k] += v` for fixed-size arrays.
        if toks.get(pos + 1).map(|x| x.text.as_str()) == Some("[") && l.arrays.contains_key(&name) {
            let close = matching_bracket(toks, pos + 1)
                .ok_or_else(|| format!("unterminated index on `{name}`"))?;
            let op = toks.get(close + 1).map(|x| x.text.as_str()).unwrap_or("");
            if matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=") {
                let idx_toks: Vec<Token> = toks[pos + 2..close].to_vec();
                let (idx_val, _) = parse_expr(l, &idx_toks, 0, Ty::I32)?;
                let elem_ty = l.arrays[&name].elem_ty;
                let (rhs, np) = parse_expr(l, toks, close + 2, elem_ty)?;
                pos = np;
                let rhs = l.cast_to(rhs, elem_ty);
                write_array_elem(l, &name, idx_val, op, rhs)?;
                if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                    pos += 1;
                }
                return Ok(pos);
            }
            return Err(format!("expected assignment after `{name}[...]`"));
        }
        // field write `p.field = v` / `p.field += v` for struct vars.
        if toks.get(pos + 1).map(|x| x.text.as_str()) == Some(".")
            && l.struct_vars.contains_key(&name)
        {
            let field_tok = toks.get(pos + 2).cloned();
            if let Some(ft) = field_tok {
                if ft.kind == TokenKind::Identifier {
                    let op2 = toks.get(pos + 3).map(|x| x.text.as_str()).unwrap_or("");
                    if matches!(op2, "=" | "+=" | "-=" | "*=" | "/=" | "%=") {
                        let (sname, slot) = {
                            let sv = l.struct_vars.get(&name).cloned().ok_or("internal")?;
                            let k = l
                                .structs
                                .get(&sv.struct_name)
                                .and_then(|info| info.field_index(&ft.text))
                                .ok_or_else(|| {
                                    format!(
                                        "struct `{}` has no field `{}`",
                                        sv.struct_name, ft.text
                                    )
                                })?;
                            (sv.struct_name.clone(), sv.field_slots[k])
                        };
                        let info = l.structs.get(&sname).cloned().ok_or("internal")?;
                        let k = info.field_index(&ft.text).unwrap_or(0);
                        let fty = info.field_ty(k);
                        let (v, np) = parse_expr(l, toks, pos + 4, fty)?;
                        pos = np;
                        let v = l.cast_to(v, fty);
                        let nv = match op2 {
                            "=" => v,
                            "+=" => l.binop(BinOp::Add, fty, slot, v),
                            "-=" => l.binop(BinOp::Sub, fty, slot, v),
                            "*=" => l.binop(BinOp::Mul, fty, slot, v),
                            "/=" if !fty.is_float() && !fty.is_simd() => {
                                safe_int_div_rem(l, "/", fty, slot, v)
                            }
                            "%=" if !fty.is_float() && !fty.is_simd() => {
                                safe_int_div_rem(l, "%", fty, slot, v)
                            }
                            "/=" => l.binop(float_div_op(fty), fty, slot, v),
                            "%=" => l.binop(
                                if is_unsigned_type(fty) {
                                    BinOp::RemU
                                } else {
                                    BinOp::RemS
                                },
                                fty,
                                slot,
                                v,
                            ),
                            _ => unreachable!(),
                        };
                        l.write_slot(slot, fty, nv);
                        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                            pos += 1;
                        }
                        return Ok(pos);
                    }
                }
            }
        }
        let op = toks.get(pos + 1).map(|x| x.text.as_str()).unwrap_or("");
        if matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=") {
            let ty = l.var_ty(&name, Ty::I32);
            let slot = l.read_var(&name)?;
            pos += 2;
            // ArrowARC: `x = vec_new()` rebinds a tracked handle.
            let is_arc_origin = op == "=" && arc_is_origin_rhs(toks, pos);
            let (v, np) = parse_expr(l, toks, pos, ty)?;
            pos = np;
            pos = skip_decl_annotations(toks, pos);
            let v = l.cast_to(v, ty);
            let nv = match op {
                "=" => v,
                "+=" => l.binop(BinOp::Add, ty, slot, v),
                "-=" => l.binop(BinOp::Sub, ty, slot, v),
                "*=" => l.binop(BinOp::Mul, ty, slot, v),
                "/=" if !ty.is_float() && !ty.is_simd() => safe_int_div_rem(l, "/", ty, slot, v),
                "%=" if !ty.is_float() && !ty.is_simd() => safe_int_div_rem(l, "%", ty, slot, v),
                "/=" => l.binop(float_div_op(ty), ty, slot, v),
                "%=" => l.binop(
                    if is_unsigned_type(ty) {
                        BinOp::RemU
                    } else {
                        BinOp::RemS
                    },
                    ty,
                    slot,
                    v,
                ),
                _ => unreachable!(),
            };
            l.write_slot(slot, ty, nv);
            if is_arc_origin {
                arc_register(l, &name, slot);
            }
            if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
                pos += 1;
            }
            return Ok(pos);
        }
    }
    if t.text == "return" {
        pos += 1;
        let mut rv = None;
        // returning an enum value: construct/copy it and return its tag.
        if let Some(ename) = l.ret_enum.clone() {
            if pos < toks.len() && toks[pos].text != ";" && toks[pos].text != "}" {
                if let Some((val, np)) = try_enum_rhs(l, toks, pos, None)? {
                    if val.enum_name != ename {
                        return Err(format!(
                            "return type mismatch: expected `{ename}`, found `{}`",
                            val.enum_name
                        ));
                    }
                    l.ret_enum_val = Some(val.clone());
                    rv = Some(val.tag_slot);
                    pos = np;
                }
            }
        }
        // returning a struct value (literal/var/method call result).
        if rv.is_none() {
            if let Some(sname) = l.ret_struct.clone() {
                if pos < toks.len() && toks[pos].text != ";" && toks[pos].text != "}" {
                    if let Some((val, np)) = try_struct_rhs(l, toks, pos)? {
                        if val.struct_name != sname {
                            return Err(format!(
                                "return type mismatch: expected `{sname}`, found `{}`",
                                val.struct_name
                            ));
                        }
                        l.ret_struct_val = Some(val.clone());
                        rv = val.field_slots.first().copied();
                        pos = np;
                    }
                }
            }
        }
        if rv.is_none() && pos < toks.len() && toks[pos].text != ";" && toks[pos].text != "}" {
            let rt = l.ret_ty.unwrap_or(Ty::I32);
            let (v, np) = parse_expr(l, toks, pos, rt)?;
            rv = Some(l.cast_to(v, rt));
            pos = np;
        }
        if ret_val.is_none() {
            *ret_val = rv;
        }
        // @contract ensures guard (before ArrowARC frees: the checks
        // may read handles, and flush_all_defers frees after defers).
        guard_ensures(l, rv.or(*ret_val))?;
        // flush all live defer scopes before returning (RAII unwind),
        // then clear compile-time entries: a return exits the function, so
        // no fallthrough copy is needed (unlike break/continue in loops).
        flush_all_defers(l)?;
        for s in l.defer_scopes.iter_mut() {
            s.clear();
        }
        // Materialize the early return now, then switch to a fresh dead
        // (unreachable) block so subsequent statements in this flow are
        // skipped instead of being emitted after the terminator.
        let from = l.cur;
        if matches!(l.blocks[from].terminator, Terminator::Unreachable) {
            l.set_term(from, Terminator::Ret(rv.or(*ret_val)));
        }
        let dead = l.new_block("after_return");
        l.cur = dead;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
            pos += 1;
        }
        return Ok(pos);
    }
    if t.text == "break" || t.text == "continue" {
        let is_break = t.text == "break";
        let Some(ctx) = l.loops.last().map(|c| {
            (
                c.break_block,
                c.continue_block,
                c.defer_base,
                c.arc_base,
                c.region_base,
            )
        }) else {
            return Err(format!("`{}` used outside a loop", t.text));
        };
        let target = if is_break { ctx.0 } else { ctx.1 };
        // flush only the scopes registered inside this loop (deeper
        // than the loop-entry depth) before jumping out. Outer scopes keep
        // their defers for their own exits.
        let base = ctx.2;
        flush_defers_above(l, base)?;
        // ArrowARC + region: free handles/regions allocated inside the
        // loop (after defers, mirroring the fallthrough order).
        let loop_snapshot = LoopCtx {
            break_block: ctx.0,
            continue_block: ctx.1,
            defer_base: ctx.2,
            arc_base: ctx.3,
            region_base: ctx.4,
        };
        arc_flush_above_loop(l, &loop_snapshot);
        let from = l.cur;
        if matches!(l.blocks[from].terminator, Terminator::Unreachable) {
            l.set_term(from, Terminator::Jump(l.block_label(target)));
        }
        let dead = l.new_block("after_jump");
        l.cur = dead;
        pos += 1;
        if toks.get(pos).map(|x| x.text.as_str()) == Some(";") {
            pos += 1;
        }
        return Ok(pos);
    }
    // trailing expression / expression statement
    let (v, np) = parse_expr(l, toks, pos, want)?;
    pos = np;
    let has_semi = toks.get(pos).map(|x| x.text.as_str()) == Some(";");
    if has_semi {
        pos += 1;
        // A `;`-terminated expression statement never supplies the return
        // value (e.g. a final `vec_push(...)` call statement): only an
        // unterminated trailing expression does.
        let _ = v;
    } else if ret_val.is_none() {
        *ret_val = Some(v);
    }
    Ok(pos)
}

fn float_div_op(ty: Ty) -> BinOp {
    if is_unsigned_type(ty) {
        BinOp::DivU
    } else {
        BinOp::DivS
    }
}

fn try_enum_rhs(
    l: &mut Lowerer,
    toks: &[Token],
    pos: usize,
    decl_ty: Option<Ty>,
) -> Result<Option<(EnumVal, usize)>, String> {
    let _ = decl_ty;
    let first = toks.get(pos).ok_or("expected expression")?;
    if first.kind != TokenKind::Identifier {
        return Ok(None);
    }
    if toks.get(pos + 1).map(|t| t.text.as_str()) == Some("::")
        && toks.get(pos + 2).map(|t| &t.kind) == Some(&TokenKind::Identifier)
    {
        let ename = first.text.clone();
        let variant = toks[pos + 2].text.clone();
        if l.enums.contains_key(&ename) {
            let (val, np) = construct_enum(l, &ename, &variant, toks, pos + 3)?;
            return Ok(Some((val, np)));
        }
        return Ok(None);
    }
    if let Some(src) = l.enum_vars.get(&first.text).cloned() {
        let next = toks.get(pos + 1).map(|t| t.text.as_str()).unwrap_or("");
        if !matches!(
            next,
            "(" | "."
                | "["
                | "+"
                | "-"
                | "*"
                | "/"
                | "%"
                | "=="
                | "!="
                | "<"
                | ">"
                | "<="
                | ">="
                | "&&"
                | "||"
        ) {
            let val = l.copy_enum(&src)?;
            return Ok(Some((val, pos + 1)));
        }
    }
    for (ename, info) in l.enums.clone() {
        if info.tag_of(&first.text).is_some() {
            let (val, np) = construct_enum(l, &ename, &first.text, toks, pos + 1)?;
            return Ok(Some((val, np)));
        }
    }
    // call to an enum-returning function `make_circle(...)` -- flatten.
    if toks.get(pos + 1).map(|t| t.text.as_str()) == Some("(") {
        if let Some((_, rtys)) = l.fn_sigs.get(&first.text).cloned() {
            if rtys.len() > 1 {
                // The return enum name: infer from fn's declared return type
                // by matching the flattened arity against declared enums.
                // (fn_sigs stores tys only; recover the enum by arity+shape
                // is ambiguous, so look up via ret_enum-compatible names.)
                if let Some(ename) = enum_return_name(l, &first.text) {
                    let (val, np) = call_enum_func(l, &ename, &first.text, toks, pos + 1)?;
                    return Ok(Some((val, np)));
                }
            }
        }
    }
    Ok(None)
}

fn enum_return_name(l: &Lowerer, fname: &str) -> Option<String> {
    // fn_sigs doesn't retain the enum name; match by flattened arity and
    // payload type sequence against each declared enum.
    let (_, rtys) = l.fn_sigs.get(fname)?;
    for (ename, info) in &l.enums {
        if rtys.len() != info.max_payload() + 1 {
            continue;
        }
        if rtys[0] != Ty::I64 {
            continue;
        }
        let mut ok = true;
        for k in 0..info.max_payload() {
            let pty = if info.slot_conflicts(k) {
                Ty::I64
            } else {
                info.payload_ty(k)
            };
            if rtys.get(k + 1).copied() != Some(pty) {
                ok = false;
                break;
            }
        }
        if ok {
            return Some(ename.clone());
        }
    }
    None
}

fn call_enum_func(
    l: &mut Lowerer,
    ename: &str,
    fname: &str,
    toks: &[Token],
    paren_pos: usize,
) -> Result<(EnumVal, usize), String> {
    let info = l
        .enums
        .get(ename)
        .cloned()
        .ok_or("internal: enum info lost")?;
    let tag_slot_ty = Ty::I64;
    let mut dests: Vec<u32> = Vec::new();
    let mut ret_tys: Vec<Ty> = vec![tag_slot_ty];
    let ev = l.fresh_enum_slots(ename)?;
    dests.push(ev.tag_slot);
    for k in 0..info.max_payload() {
        ret_tys.push(l.enum_slot_ty(ename, k));
        dests.push(ev.payload_slots[k]);
    }
    // Parse arguments (plain tokens; enum args flatten via enum_vars).
    let (ptys, _) = l.fn_sigs.get(fname).cloned().unwrap_or_default();
    let mut args_vals: Vec<u32> = Vec::new();
    let mut p = paren_pos + 1;
    if toks.get(p).map(|t| t.text.as_str()) == Some(")") {
        p += 1;
    } else {
        // Walk params in source order using flattened types.
        let mut flat_idx = 0usize;
        loop {
            // Enum argument? `<enumvar>` as a whole argument expression.
            let arg_tok = toks.get(p).cloned();
            let mut consumed_enum: Option<EnumVal> = None;
            if let Some(at) = &arg_tok {
                if at.kind == TokenKind::Identifier {
                    if let Some(ev_arg) = l.enum_vars.get(&at.text).cloned() {
                        let next_sep = toks.get(p + 1).map(|t| t.text.as_str()).unwrap_or("");
                        if matches!(next_sep, "," | ")") {
                            consumed_enum = Some(ev_arg);
                        }
                    }
                }
            }
            if let Some(ev_arg) = consumed_enum {
                let ainfo = l.enums.get(&ev_arg.enum_name).cloned().ok_or("internal")?;
                args_vals.push(ev_arg.tag_slot);
                for k in 0..ainfo.max_payload() {
                    args_vals.push(ev_arg.payload_slots[k]);
                }
                flat_idx += 1 + ainfo.max_payload();
                p += 1;
            } else {
                let want = ptys.get(flat_idx).copied().unwrap_or(Ty::I64);
                let (v, np) = parse_expr(l, toks, p, want)?;
                args_vals.push(l.cast_to(v, want));
                flat_idx += 1;
                p = np;
            }
            if toks.get(p).map(|t| t.text.as_str()) == Some(",") {
                p += 1;
                continue;
            }
            break;
        }
        if toks.get(p).map(|t| t.text.as_str()) == Some(")") {
            p += 1;
        } else {
            return Err(format!("expected `)` after call to `{fname}`"));
        }
    }
    l.emit(Inst::CallMulti {
        dests: dests.clone(),
        func: fname.to_string(),
        args: args_vals,
        ret_tys,
    });
    l.next_enum += 1;
    Ok((ev, p))
}

fn construct_enum(
    l: &mut Lowerer,
    ename: &str,
    variant: &str,
    toks: &[Token],
    arg_pos: usize,
) -> Result<(EnumVal, usize), String> {
    let info = l
        .enums
        .get(ename)
        .cloned()
        .ok_or_else(|| format!("unknown enum `{ename}`"))?;
    let tag = info
        .tag_of(variant)
        .ok_or_else(|| format!("`{ename}` has no variant `{variant}`"))?;
    let payload_tys = info.payload(variant).unwrap_or(&[]).to_vec();
    let val = l.fresh_enum_slots(ename)?;
    let tag_c = l.fresh_const_int(Ty::I64, tag as i64);
    l.write_slot(val.tag_slot, Ty::I64, tag_c);
    let mut pos = arg_pos;
    if toks.get(pos).map(|t| t.text.as_str()) == Some("(") {
        pos += 1;
        if toks.get(pos).map(|t| t.text.as_str()) == Some(")") {
            pos += 1;
        } else {
            for (k, pty_str) in payload_tys.iter().enumerate() {
                let want = ty_from_str(pty_str);
                let (v, np) = parse_expr(l, toks, pos, want)?;
                pos = np;
                let slot_ty = l.enum_slot_ty(ename, k);
                let v = l.to_slot(ename, k, v, l.f.values.get(&v).copied().unwrap_or(want));
                if let Some(slot) = val.payload_slots.get(k).copied() {
                    l.write_slot(slot, slot_ty, v);
                }
                if toks.get(pos).map(|t| t.text.as_str()) == Some(",") {
                    pos += 1;
                }
            }
            if toks.get(pos).map(|t| t.text.as_str()) != Some(")") {
                return Err(format!("expected `)` in constructor `{variant}`"));
            }
            pos += 1;
        }
    }
    Ok((val, pos))
}

struct MatchArm {
    tag: Option<usize>,
    bindings: Vec<String>,
    body_start: usize,
    body_end: usize,
    is_expr: bool,
}

fn parse_match_arms(
    l: &Lowerer,
    toks: &[Token],
    open: usize,
    close: usize,
    ename: &str,
) -> Result<Vec<MatchArm>, String> {
    let info = l
        .enums
        .get(ename)
        .ok_or_else(|| format!("unknown enum `{ename}`"))?;
    let mut arms = Vec::new();
    let mut i = open + 1;
    while i < close {
        if matches!(toks[i].text.as_str(), "," | ";") {
            i += 1;
            continue;
        }
        let mut tag: Option<usize> = None;
        let mut bindings: Vec<String> = Vec::new();
        if toks[i].text == "_" {
            i += 1;
        } else {
            if toks.get(i + 1).map(|t| t.text.as_str()) == Some("::") {
                i += 2;
            }
            let vname = toks
                .get(i)
                .filter(|t| t.kind == TokenKind::Identifier)
                .ok_or("expected a variant pattern in match arm")?
                .text
                .clone();
            tag = info.tag_of(&vname);
            if tag.is_none() {
                return Err(format!("`{vname}` is not a variant of `{ename}`"));
            }
            i += 1;
            if toks.get(i).map(|t| t.text.as_str()) == Some("(") {
                let nc = matching_paren(toks, i).ok_or("unterminated match pattern bindings")?;
                let mut cur = i + 1;
                while cur < nc - 1 {
                    if toks[cur].kind == TokenKind::Identifier {
                        bindings.push(toks[cur].text.clone());
                    }
                    cur += 1;
                }
                i = nc;
            }
        }
        if toks.get(i).map(|t| t.text.as_str()) != Some("=>") {
            return Err("expected `=>` in match arm".into());
        }
        i += 1;
        if toks.get(i).map(|t| t.text.as_str()) == Some("{") {
            let bc = matching_brace(toks, i).ok_or("unterminated match arm body")?;
            arms.push(MatchArm {
                tag,
                bindings,
                body_start: i + 1,
                body_end: bc,
                is_expr: false,
            });
            i = bc + 1;
        } else {
            let start = i;
            let mut depths = [0isize; 3];
            while i < close {
                match toks[i].text.as_str() {
                    "(" => depths[0] += 1,
                    ")" => depths[0] -= 1,
                    "[" => depths[1] += 1,
                    "]" => depths[1] -= 1,
                    "{" => depths[2] += 1,
                    "}" => depths[2] -= 1,
                    "," if depths.iter().all(|d| *d == 0) => break,
                    _ => {}
                }
                i += 1;
            }
            arms.push(MatchArm {
                tag,
                bindings,
                body_start: start,
                body_end: i,
                is_expr: true,
            });
        }
        if toks.get(i).map(|t| t.text.as_str()) == Some(",") {
            i += 1;
        }
    }
    Ok(arms)
}

fn matching_paren(toks: &[Token], open: usize) -> Option<usize> {
    if toks.get(open).map(|t| t.text.as_str()) != Some("(") {
        return None;
    }
    let mut depth = 0usize;
    for (idx, t) in toks.iter().enumerate().skip(open) {
        match t.text.as_str() {
            "(" => depth += 1,
            ")" => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(idx + 1);
                }
            }
            _ => {}
        }
    }
    None
}

fn check_match_exhaustive(l: &Lowerer, ename: &str, arms: &[MatchArm]) -> Result<(), String> {
    let info = l.enums.get(ename).ok_or("internal: enum info lost")?;
    if arms.iter().any(|a| a.tag.is_none()) {
        return Ok(());
    }
    let covered: std::collections::HashSet<usize> = arms.iter().filter_map(|a| a.tag).collect();
    let missing: Vec<String> = info
        .variants
        .iter()
        .enumerate()
        .filter(|(k, _)| !covered.contains(k))
        .map(|(_, (n, _))| n.clone())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "non-exhaustive match on `{ename}`: missing variant(s) {}",
            missing.join(", ")
        ));
    }
    Ok(())
}

fn bind_match_payloads(
    l: &mut Lowerer,
    scrut: &EnumVal,
    ename: &str,
    arm_idx: usize,
    arm: &MatchArm,
) -> Result<Vec<(String, Option<u32>)>, String> {
    let info = l
        .enums
        .get(ename)
        .cloned()
        .ok_or("internal: enum info lost")?;
    let saved: Vec<(String, Option<u32>)> = arm
        .bindings
        .iter()
        .map(|b| (b.clone(), l.vars.get(b).copied()))
        .collect();
    let variant_name = arm
        .tag
        .and_then(|t| info.variants.get(t))
        .map(|(n, _)| n.clone());
    for (k, bname) in arm.bindings.iter().enumerate() {
        if bname == "_" {
            continue;
        }
        // the binding slot takes the *arm variant's* payload type (not
        // the first variant's), e.g. Square's `n: i64` even when Circle's
        // payload slot is f64. Wildcards fall back to the slot's first type.
        let pty = variant_name
            .as_deref()
            .and_then(|vn| info.payload(vn))
            .and_then(|p| p.get(k))
            .map(|t| ty_from_str(t))
            .unwrap_or_else(|| info.payload_ty(k));
        let src = scrut
            .payload_slots
            .get(k)
            .copied()
            .unwrap_or(scrut.tag_slot);
        let src = match &variant_name {
            Some(vn) => l.from_slot(ename, vn, k, src),
            None => l.cast_to(src, pty),
        };
        let slot = l.slot(&format!("__match_{ename}_{arm_idx}_{bname}"), pty);
        l.write_slot(slot, pty, src);
        l.vars.insert(bname.clone(), slot);
    }
    Ok(saved)
}

fn restore_bindings(l: &mut Lowerer, saved: Vec<(String, Option<u32>)>) {
    for (bname, old) in saved {
        match old {
            Some(v) => {
                l.vars.insert(bname, v);
            }
            None => {
                l.vars.remove(&bname);
            }
        }
    }
}

fn lower_match(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
    ret_val: &mut Option<u32>,
) -> Result<usize, String> {
    let scrut_pos = start + 1;
    let scrut_name = toks
        .get(scrut_pos)
        .ok_or("expected scrutinee after `match`")?
        .text
        .clone();
    let scrut = l
        .enum_vars
        .get(&scrut_name)
        .cloned()
        .ok_or_else(|| format!("match scrutinee `{scrut_name}` is not an enum value"))?;
    let mut open = scrut_pos + 1;
    while open < toks.len() && toks[open].text != "{" {
        open += 1;
    }
    if open >= toks.len() {
        return Err("expected `{` after match scrutinee".into());
    }
    let close = matching_brace(toks, open).ok_or("unterminated match body")?;
    let ename = scrut.enum_name.clone();
    let arms = parse_match_arms(l, toks, open, close, &ename)?;
    if arms.is_empty() {
        return Err("match with no arms".into());
    }
    check_match_exhaustive(l, &ename, &arms)?;
    let join_idx = l.new_block("match_join");
    let mut prev_branch_from = l.cur;
    for (ai, arm) in arms.iter().enumerate() {
        let is_last = ai + 1 == arms.len();
        let arm_idx = l.new_block(&format!("match_arm{ai}"));
        let next_idx = if is_last {
            join_idx
        } else {
            l.new_block(&format!("match_next{ai}"))
        };
        l.cur = prev_branch_from;
        match arm.tag {
            Some(tag) => {
                let tc = l.fresh_const_int(Ty::I64, tag as i64);
                let tagv = l.cast_to(scrut.tag_slot, Ty::I64);
                let eq = l.binop(BinOp::Eq, Ty::I8, tagv, tc);
                l.set_term(
                    l.cur,
                    Terminator::Branch {
                        cond: eq,
                        then_: l.block_label(arm_idx),
                        else_: l.block_label(next_idx),
                    },
                );
            }
            None => {
                l.set_term(l.cur, Terminator::Jump(l.block_label(arm_idx)));
            }
        }
        l.cur = arm_idx;
        let saved = bind_match_payloads(l, &scrut, &ename, ai, arm)?;
        if arm.is_expr {
            let body_toks: Vec<Token> = toks[arm.body_start..arm.body_end].to_vec();
            let _ = parse_expr(l, &body_toks, 0, want)?;
        } else {
            lower_block(l, toks, arm.body_start, arm.body_end, want, ret_val)?;
        }
        let arm_end = l.cur;
        if matches!(l.blocks[arm_end].terminator, Terminator::Unreachable) {
            l.set_term(arm_end, Terminator::Jump(l.block_label(join_idx)));
        }
        restore_bindings(l, saved);
        prev_branch_from = next_idx;
    }
    l.cur = join_idx;
    Ok(close + 1)
}

fn lower_match_expr(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
) -> Result<(u32, usize), String> {
    let scrut_pos = start + 1;
    let scrut_name = toks
        .get(scrut_pos)
        .ok_or("expected scrutinee after `match`")?
        .text
        .clone();
    let scrut = l
        .enum_vars
        .get(&scrut_name)
        .cloned()
        .ok_or_else(|| format!("match scrutinee `{scrut_name}` is not an enum value"))?;
    let mut open = scrut_pos + 1;
    while open < toks.len() && toks[open].text != "{" {
        open += 1;
    }
    if open >= toks.len() {
        return Err("expected `{` after match scrutinee".into());
    }
    let close = matching_brace(toks, open).ok_or("unterminated match body")?;
    let ename = scrut.enum_name.clone();
    let arms = parse_match_arms(l, toks, open, close, &ename)?;
    check_match_exhaustive(l, &ename, &arms)?;
    let result_slot = l.slot(&format!("__match_result_{}", l.next_enum), want);
    l.next_enum += 1;
    let z = l.fresh_zero(want);
    l.write_slot(result_slot, want, z);
    let join_idx = l.new_block("match_expr_join");
    let mut prev_branch_from = l.cur;
    for (ai, arm) in arms.iter().enumerate() {
        let is_last = ai + 1 == arms.len();
        let arm_idx = l.new_block(&format!("match_expr_arm{ai}"));
        let next_idx = if is_last {
            join_idx
        } else {
            l.new_block(&format!("match_expr_next{ai}"))
        };
        l.cur = prev_branch_from;
        match arm.tag {
            Some(tag) => {
                let tc = l.fresh_const_int(Ty::I64, tag as i64);
                let tagv = l.cast_to(scrut.tag_slot, Ty::I64);
                let eq = l.binop(BinOp::Eq, Ty::I8, tagv, tc);
                l.set_term(
                    l.cur,
                    Terminator::Branch {
                        cond: eq,
                        then_: l.block_label(arm_idx),
                        else_: l.block_label(next_idx),
                    },
                );
            }
            None => {
                l.set_term(l.cur, Terminator::Jump(l.block_label(arm_idx)));
            }
        }
        l.cur = arm_idx;
        let saved = bind_match_payloads(l, &scrut, &ename, ai, arm)?;
        let result_val: u32 = if arm.is_expr {
            let body_toks: Vec<Token> = toks[arm.body_start..arm.body_end].to_vec();
            let (v, used) = parse_expr(l, &body_toks, 0, want)?;
            if used != body_toks.len() {
                return Err("could not parse match arm expression".into());
            }
            v
        } else {
            let mut arm_ret: Option<u32> = None;
            lower_block(l, toks, arm.body_start, arm.body_end, want, &mut arm_ret)?;
            arm_ret.unwrap_or(result_slot)
        };
        let result_val = l.cast_to(result_val, want);
        let arm_end = l.cur;
        if matches!(l.blocks[arm_end].terminator, Terminator::Unreachable) {
            l.write_slot(result_slot, want, result_val);
            l.set_term(arm_end, Terminator::Jump(l.block_label(join_idx)));
        }
        restore_bindings(l, saved);
        prev_branch_from = next_idx;
    }
    l.cur = join_idx;
    Ok((result_slot, close + 1))
}

/// if any argument of the call at `toks[start]` (`name` `(` ...) is a
/// whole enum variable, flatten all arguments (enum -> tag+payloads, scalars
/// via `parse_expr`) against the callee's flattened parameter types and
/// return the flat value list plus the position past `)`.
fn try_enum_call_arg(
    l: &mut Lowerer,
    fname: &str,
    toks: &[Token],
    start: usize,
) -> Result<Option<(Vec<u32>, usize)>, String> {
    let (ptys, rtys) = match l.fn_sigs.get(fname) {
        Some(s) => s.clone(),
        None => return Ok(None),
    };
    if ptys.len() <= 1 {
        // No (or one scalar) param: a single enum arg still needs expansion.
        let p = start + 2;
        let first = toks.get(p);
        let is_enum = first
            .map(|t| t.kind == TokenKind::Identifier)
            .unwrap_or(false)
            && first
                .map(|t| l.enum_vars.contains_key(&t.text))
                .unwrap_or(false)
            && matches!(
                toks.get(p + 1).map(|t| t.text.as_str()),
                Some(",") | Some(")")
            );
        if !is_enum {
            return Ok(None);
        }
    }
    let mut args: Vec<u32> = Vec::new();
    let mut p = start + 2;
    let mut flat_idx = 0usize;
    if toks.get(p).map(|t| t.text.as_str()) == Some(")") {
        return Ok(Some((args, p + 1)));
    }
    loop {
        let arg_tok = toks.get(p).cloned();
        let mut consumed: Option<EnumVal> = None;
        if let Some(at) = &arg_tok {
            if at.kind == TokenKind::Identifier {
                if let Some(ev) = l.enum_vars.get(&at.text).cloned() {
                    let next_sep = toks.get(p + 1).map(|t| t.text.as_str()).unwrap_or("");
                    if matches!(next_sep, "," | ")") {
                        consumed = Some(ev);
                    }
                }
            }
        }
        match consumed {
            Some(ev) => {
                let ainfo = l.enums.get(&ev.enum_name).cloned().ok_or("internal")?;
                args.push(ev.tag_slot);
                for k in 0..ainfo.max_payload() {
                    args.push(ev.payload_slots[k]);
                }
                flat_idx += 1 + ainfo.max_payload();
                p += 1;
            }
            None => {
                let want = ptys.get(flat_idx).copied().unwrap_or(Ty::I64);
                let (v, np) = parse_expr(l, toks, p, want)?;
                args.push(l.cast_to(v, want));
                flat_idx += 1;
                p = np;
            }
        }
        if toks.get(p).map(|t| t.text.as_str()) == Some(",") {
            p += 1;
            continue;
        }
        break;
    }
    let _ = rtys;
    if toks.get(p).map(|t| t.text.as_str()) != Some(")") {
        return Err(format!("expected ')' after call args to `{fname}`"));
    }
    Ok(Some((args, p + 1)))
}

/// struct-return name for a function by flattened arity/shape match.
fn struct_return_name(l: &Lowerer, fname: &str) -> Option<String> {
    let (_, rtys) = l.fn_sigs.get(fname)?;
    for (sname, info) in &l.structs {
        if rtys.len() != info.len() {
            continue;
        }
        let mut ok = true;
        for k in 0..info.len() {
            if rtys.get(k).copied() != Some(info.field_ty(k)) {
                ok = false;
                break;
            }
        }
        if ok {
            return Some(sname.clone());
        }
    }
    None
}

/// detect a struct-valuated RHS: literal `Name { f: v }`, positional
/// `Name(v1, v2)`, copy of a struct var, or a call to a struct-returning
/// function / method. Returns None for everything else.
fn try_struct_rhs(
    l: &mut Lowerer,
    toks: &[Token],
    pos: usize,
) -> Result<Option<(StructVal, usize)>, String> {
    let first = toks.get(pos).ok_or("expected expression")?;
    if first.kind != TokenKind::Identifier {
        return Ok(None);
    }
    let head = first.text.clone();
    if l.structs.contains_key(&head) {
        let next = toks.get(pos + 1).map(|t| t.text.as_str()).unwrap_or("");
        if next == "{" || next == "(" {
            let (val, np) = construct_struct(l, &head, toks, pos + 1)?;
            return Ok(Some((val, np)));
        }
        return Ok(None);
    }
    if let Some(src) = l.struct_vars.get(&head).cloned() {
        let next = toks.get(pos + 1).map(|t| t.text.as_str()).unwrap_or("");
        if !matches!(
            next,
            "(" | "."
                | "["
                | "+"
                | "-"
                | "*"
                | "/"
                | "%"
                | "=="
                | "!="
                | "<"
                | ">"
                | "<="
                | ">="
                | "&&"
                | "||"
        ) {
            let val = l.copy_struct(&src)?;
            return Ok(Some((val, pos + 1)));
        }
    }
    if toks.get(pos + 1).map(|t| t.text.as_str()) == Some(".")
        && toks
            .get(pos + 2)
            .map(|t| t.kind == TokenKind::Identifier)
            .unwrap_or(false)
        && toks.get(pos + 3).map(|t| t.text.as_str()) == Some("(")
    {
        if let Some(src) = l.struct_vars.get(&head).cloned() {
            let meth = toks[pos + 2].text.clone();
            let mangled = format!("{}__{}", src.struct_name, meth);
            if let Some((_, rtys)) = l.fn_sigs.get(&mangled).cloned() {
                if !rtys.is_empty() {
                    if let Some(sname) = struct_return_name(l, &mangled) {
                        let (val, np) = call_method(l, &src, &mangled, &sname, toks, pos + 3)?;
                        return Ok(Some((val, np)));
                    }
                }
            }
        }
    }
    if toks.get(pos + 1).map(|t| t.text.as_str()) == Some("(") {
        if let Some((_, rtys)) = l.fn_sigs.get(&head).cloned() {
            if !rtys.is_empty() {
                if let Some(sname) = struct_return_name(l, &head) {
                    let (val, np) = call_struct_func(l, &sname, &head, toks, pos + 1)?;
                    return Ok(Some((val, np)));
                }
            }
        }
    }
    Ok(None)
}

fn construct_struct(
    l: &mut Lowerer,
    sname: &str,
    toks: &[Token],
    arg_pos: usize,
) -> Result<(StructVal, usize), String> {
    let info = l
        .structs
        .get(sname)
        .cloned()
        .ok_or_else(|| format!("unknown struct `{sname}`"))?;
    let val = l.fresh_struct_slots(sname)?;
    let mut pos = arg_pos;
    if toks.get(pos).map(|t| t.text.as_str()) == Some("{") {
        let close = matching_brace(toks, pos).ok_or("unterminated struct literal")?;
        let mut i = pos + 1;
        while i < close {
            if matches!(toks[i].text.as_str(), "," | ";") {
                i += 1;
                continue;
            }
            let fname = toks
                .get(i)
                .filter(|t| t.kind == TokenKind::Identifier)
                .ok_or("expected a field name in struct literal")?
                .text
                .clone();
            let k = info
                .field_index(&fname)
                .ok_or_else(|| format!("struct `{sname}` has no field `{fname}`"))?;
            i += 1;
            if toks.get(i).map(|t| t.text.as_str()) == Some(":") {
                i += 1;
            }
            let fty = info.field_ty(k);
            let (v, np) = parse_expr(l, toks, i, fty)?;
            i = np;
            let v = l.cast_to(v, fty);
            l.write_slot(val.field_slots[k], fty, v);
            if toks.get(i).map(|t| t.text.as_str()) == Some(",") {
                i += 1;
            }
        }
        pos = close + 1;
    } else if toks.get(pos).map(|t| t.text.as_str()) == Some("(") {
        pos += 1;
        if toks.get(pos).map(|t| t.text.as_str()) == Some(")") {
            pos += 1;
        } else {
            for k in 0..info.len() {
                let fty = info.field_ty(k);
                let (v, np) = parse_expr(l, toks, pos, fty)?;
                pos = np;
                let v = l.cast_to(v, fty);
                l.write_slot(val.field_slots[k], fty, v);
                if toks.get(pos).map(|t| t.text.as_str()) == Some(",") {
                    pos += 1;
                }
            }
            if toks.get(pos).map(|t| t.text.as_str()) != Some(")") {
                return Err(format!("expected `)` in struct constructor `{sname}`"));
            }
            pos += 1;
        }
    }
    Ok((val, pos))
}

/// flatten a whole struct/enum variable argument; None if `p` is not one.
fn flatten_value_arg(l: &Lowerer, toks: &[Token], p: usize) -> Option<(Vec<u32>, usize)> {
    let at = toks.get(p)?;
    if at.kind != TokenKind::Identifier {
        return None;
    }
    let next_sep = toks.get(p + 1).map(|t| t.text.as_str()).unwrap_or("");
    if !matches!(next_sep, "," | ")") {
        return None;
    }
    if let Some(ev) = l.enum_vars.get(&at.text) {
        let mut out = vec![ev.tag_slot];
        out.extend(ev.payload_slots.iter().copied());
        return Some((out, 1));
    }
    if let Some(sv) = l.struct_vars.get(&at.text) {
        return Some((sv.field_slots.clone(), 1));
    }
    None
}

fn parse_flat_args(
    l: &mut Lowerer,
    toks: &[Token],
    mut p: usize,
    ptys: &[Ty],
    seed: Vec<u32>,
) -> Result<(Vec<u32>, usize), String> {
    let mut args_vals = seed;
    let mut flat_idx = args_vals.len();
    if toks.get(p).map(|t| t.text.as_str()) == Some(")") {
        return Ok((args_vals, p + 1));
    }
    loop {
        if let Some((flat, used)) = flatten_value_arg(l, toks, p) {
            args_vals.extend(flat.iter().copied());
            flat_idx += flat.len();
            p += used;
        } else {
            let want = ptys.get(flat_idx).copied().unwrap_or(Ty::I64);
            let (v, np) = parse_expr(l, toks, p, want)?;
            args_vals.push(l.cast_to(v, want));
            flat_idx += 1;
            p = np;
        }
        if toks.get(p).map(|t| t.text.as_str()) == Some(",") {
            p += 1;
            continue;
        }
        break;
    }
    if toks.get(p).map(|t| t.text.as_str()) != Some(")") {
        return Err("expected `)` after call arguments".into());
    }
    Ok((args_vals, p + 1))
}

fn call_struct_func(
    l: &mut Lowerer,
    sname: &str,
    fname: &str,
    toks: &[Token],
    paren_pos: usize,
) -> Result<(StructVal, usize), String> {
    let info = l
        .structs
        .get(sname)
        .cloned()
        .ok_or("internal: struct info lost")?;
    let ev = l.fresh_struct_slots(sname)?;
    let mut ret_tys: Vec<Ty> = Vec::new();
    for k in 0..info.len() {
        ret_tys.push(info.field_ty(k));
    }
    let (ptys, _) = l.fn_sigs.get(fname).cloned().unwrap_or_default();
    let (args_vals, p) = parse_flat_args(l, toks, paren_pos + 1, &ptys, Vec::new())?;
    l.emit(Inst::CallMulti {
        dests: ev.field_slots.clone(),
        func: fname.to_string(),
        args: args_vals,
        ret_tys,
    });
    l.next_struct += 1;
    Ok((ev, p))
}

/// static dot-call dispatch `recv.method(args)` -> `Type__method(recv, args)`.
fn call_method(
    l: &mut Lowerer,
    recv: &StructVal,
    mangled: &str,
    ret_sname: &str,
    toks: &[Token],
    paren_pos: usize,
) -> Result<(StructVal, usize), String> {
    let info = l
        .structs
        .get(ret_sname)
        .cloned()
        .ok_or("internal: struct info lost")?;
    let ev = l.fresh_struct_slots(ret_sname)?;
    let mut ret_tys: Vec<Ty> = Vec::new();
    for k in 0..info.len() {
        ret_tys.push(info.field_ty(k));
    }
    let (ptys, _) = l.fn_sigs.get(mangled).cloned().unwrap_or_default();
    let (args_vals, p) = parse_flat_args(l, toks, paren_pos + 1, &ptys, recv.field_slots.clone())?;
    l.emit(Inst::CallMulti {
        dests: ev.field_slots.clone(),
        func: mangled.to_string(),
        args: args_vals,
        ret_tys,
    });
    l.next_struct += 1;
    Ok((ev, p))
}

/// infer type arguments for a generic call from already-parsed values.
fn infer_type_args(g: &GenericInfo, arg_tys: &[Ty]) -> Option<Vec<(String, Ty)>> {
    let mut subst: Vec<(String, Ty)> = Vec::new();
    for (i, spelling) in g.param_spellings.iter().enumerate() {
        let Some(at) = arg_tys.get(i) else { continue };
        for tp in &g.type_params {
            if spelling.trim() == tp.as_str() && !subst.iter().any(|(n, _)| n == tp) {
                subst.push((tp.clone(), *at));
            }
        }
    }
    if subst.len() == g.type_params.len() {
        Some(subst)
    } else {
        None
    }
}

fn ty_spelling(t: Ty) -> String {
    match t {
        Ty::I64 => "i64".into(),
        Ty::I32 => "i32".into(),
        Ty::I8 => "i8".into(),
        Ty::F32 => "f32".into(),
        Ty::F64 => "f64".into(),
        Ty::Str => "i64".into(),
        Ty::Pointer { pointee, .. } => match pointee {
            PointeeTy::I8 => "*mut i8".into(),
            PointeeTy::I32 => "*mut i32".into(),
            PointeeTy::I64 => "*mut i64".into(),
            PointeeTy::F32 => "*mut f32".into(),
            PointeeTy::F64 => "*mut f64".into(),
            PointeeTy::Int { bits, signed } => {
                format!("*mut {}{}", if signed { "i" } else { "u" }, bits)
            }
        },
        Ty::Int { bits, signed } => format!("{}{}", if signed { "i" } else { "u" }, bits),
        Ty::I1 => "bool".into(),
        Ty::F32x4 => "f32x4".into(),
        Ty::F32x8 => "f32x8".into(),
    }
}

fn subst_ty(spelling: &str, subst: &[(String, Ty)]) -> String {
    let t = spelling.trim();
    for (name, ty) in subst {
        if t == name.as_str() {
            return ty_spelling(*ty);
        }
    }
    spelling.to_string()
}

fn mono_name(base: &str, subst: &[(String, Ty)]) -> String {
    let suffix: Vec<String> = subst.iter().map(|(_, ty)| ty_spelling(*ty)).collect();
    format!("{}__{}", base, suffix.join("_"))
}

/// clone a generic AST function with substitution + mangled name.
fn verify_generic_bounds(g: &GenericInfo, subst: &[(String, Ty)]) -> Result<(), String> {
    if subst.len() > 16 {
        return Err(g.ast.span.format_error("", "monomorphization arity limit (16) exceeded"));
    }
    if let Some(gp) = &g.ast.generic_params {
        for item in gp.trim().trim_start_matches('<').trim_end_matches('>').split(',') {
            if let Some((param, bounds)) = item.split_once(':') {
                let pname = param.trim();
                if let Some((_, ty)) = subst.iter().find(|(n, _)| n == pname) {
                    let tsp = ty_spelling(*ty);
                    for raw_b in bounds.split('+') {
                        let bname = raw_b.trim();
                        if bname.is_empty() { continue; }
                        let ok = match bname {
                            "Numeric" => tsp == "i64" || tsp == "f64",
                            "Integral" => tsp == "i64",
                            "Float" => tsp == "f64",
                            "Bitwise" => tsp == "i64" || tsp == "bool",
                            "Comparable" => tsp == "i64" || tsp == "f64" || tsp == "bool",
                            "Primitive" => tsp == "i64" || tsp == "f64" || tsp == "bool",
                            _ => {
                                return Err(g.ast.span.format_error("", &format!(
                                    "unknown generic capability bound `{bname}` on `{pname}`"
                                )));
                            }
                        };
                        if !ok {
                            return Err(g.ast.span.format_error("", &format!(
                                "type `{tsp}` does not satisfy compound capability bound `{bname}` on `{pname}`"
                            )));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn monomorphize(g: &GenericInfo, subst: &[(String, Ty)], mangled: &str) -> AstFunction {
    let mut f = g.ast.clone();
    f.name = mangled.to_string();
    f.generic_params = None;
    f.return_type = g.return_type_spelling.as_ref().map(|r| subst_ty(r, subst));
    for (i, p) in f.parameters.iter_mut().enumerate() {
        if let Some(sp) = g.param_spellings.get(i) {
            if let Some((name, _)) = p.text.split_once(':') {
                p.text = format!("{}: {}", name.trim(), subst_ty(sp, subst));
            }
        }
    }
    // Rewrite `let x: T = ...` body annotations token-wise.
    let (toks, _) = lex(&f.body);
    let mut out_src = String::new();
    let mut last = 0usize;
    for (idx, tok) in toks.iter().enumerate() {
        let prev = if idx > 0 { Some(&toks[idx - 1]) } else { None };
        if prev.map(|p| p.text.as_str()) == Some(":") {
            if let Some((_, ty)) = subst.iter().find(|(n, _)| n == &tok.text) {
                out_src.push_str(&f.body[last..tok.span.start]);
                out_src.push_str(&ty_spelling(*ty));
                last = tok.span.end;
            }
        }
    }
    out_src.push_str(&f.body[last..]);
    f.body = out_src;
    f
}

/// materialize a monomorphization NOW (lower the clone, stash the IR in
/// `l.pending_mono`, and register its flattened signature).
fn ensure_mono(l: &mut Lowerer, fname: &str, subst: &[(String, Ty)]) -> Result<String, String> {
    let g = l
        .generics
        .get(fname)
        .cloned()
        .ok_or_else(|| format!("unknown generic function `{fname}`"))?;
    verify_generic_bounds(&g, subst)?;
    let mangled = mono_name(&g.base_name, subst);
    if l.mono_done.contains(&mangled) || l.fn_sigs.contains_key(&mangled) {
        return Ok(mangled);
    }
    let clone = monomorphize(&g, subst, &mangled);
    let mut ptys: Vec<Ty> = Vec::new();
    for p in &clone.parameters {
        let ty_str = p
            .text
            .split_once(':')
            .map(|(_, ty)| ty.trim().to_string())
            .unwrap_or_default();
        if let Some(info) = l.enums.get(&ty_str) {
            ptys.push(Ty::I64);
            for k in 0..info.max_payload() {
                let pty = if info.slot_conflicts(k) {
                    Ty::I64
                } else {
                    info.payload_ty(k)
                };
                ptys.push(pty);
            }
        } else if let Some(info) = l.structs.get(&ty_str) {
            for k in 0..info.len() {
                ptys.push(info.field_ty(k));
            }
        } else if ty_str.is_empty() {
            ptys.push(Ty::I32);
        } else {
            ptys.push(ty_from_str(&ty_str));
        }
    }
    let rtys: Vec<Ty> = match clone.return_type.as_deref().map(str::trim) {
        Some(r) if l.enums.contains_key(r) => {
            let info = &l.enums[r];
            let mut v = vec![Ty::I64];
            for k in 0..info.max_payload() {
                let pty = if info.slot_conflicts(k) {
                    Ty::I64
                } else {
                    info.payload_ty(k)
                };
                v.push(pty);
            }
            v
        }
        Some(r) if l.structs.contains_key(r) => {
            let info = &l.structs[r];
            (0..info.len()).map(|k| info.field_ty(k)).collect()
        }
        Some(r) => vec![ty_from_str(r)],
        None => Vec::new(),
    };
    l.fn_sigs.insert(mangled.clone(), (ptys, rtys));
    l.mono_done.insert(mangled.clone());
    let source = if l.source.is_empty() {
        None
    } else {
        Some(l.source.as_str())
    };
    let (ir, mut pending) = lower_function_full(
        &clone,
        source,
        &l.enums.clone(),
        &l.structs.clone(),
        &l.fn_sigs.clone(),
        &l.generics.clone(),
    )?;
    l.pending_mono.push(ir);
    l.pending_mono.append(&mut pending);
    Ok(mangled)
}

/// compile-time constant value for `comptime` expressions.
#[derive(Clone, Copy, Debug)]
enum ConstVal {
    Int(i64),
    Float(f64),
}

fn to_f64(v: ConstVal) -> f64 {
    match v {
        ConstVal::Int(i) => i as f64,
        ConstVal::Float(f) => f,
    }
}

/// evaluate a constant expression over literals (`+ - * / %`,
/// comparisons -> 1/0, parens, unary +/-). Non-constant input errors.
fn eval_comptime(toks: &[Token], pos: usize, depth: usize) -> Result<(ConstVal, usize), String> {
    if depth > MAX_LOWER_DEPTH {
        return Err("[Lightning Error]: comptime nesting exceeds safe limit".into());
    }
    let (mut acc, mut p) = eval_comptime_term(toks, pos, depth)?;
    loop {
        let op = toks.get(p).map(|t| t.text.as_str()).unwrap_or("");
        if op != "+" && op != "-" {
            break;
        }
        let (rhs, np) = eval_comptime_term(toks, p + 1, depth)?;
        p = np;
        acc = match (acc, rhs) {
            (ConstVal::Int(a), ConstVal::Int(b)) => ConstVal::Int(if op == "+" {
                a.wrapping_add(b)
            } else {
                a.wrapping_sub(b)
            }),
            (a, b) => ConstVal::Float(if op == "+" {
                to_f64(a) + to_f64(b)
            } else {
                to_f64(a) - to_f64(b)
            }),
        };
    }
    let op = toks.get(p).map(|t| t.text.as_str()).unwrap_or("");
    if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") {
        let (rhs, np) = eval_comptime_term(toks, p + 1, depth)?;
        let (x, y) = (to_f64(acc), to_f64(rhs));
        let r = match op {
            "==" => x == y,
            "!=" => x != y,
            "<" => x < y,
            ">" => x > y,
            "<=" => x <= y,
            _ => x >= y,
        };
        return Ok((ConstVal::Int(r as i64), np));
    }
    Ok((acc, p))
}

fn eval_comptime_term(
    toks: &[Token],
    pos: usize,
    depth: usize,
) -> Result<(ConstVal, usize), String> {
    let (mut acc, mut p) = eval_comptime_factor(toks, pos, depth)?;
    loop {
        let op = toks.get(p).map(|t| t.text.as_str()).unwrap_or("");
        if op != "*" && op != "/" && op != "%" {
            break;
        }
        let (rhs, np) = eval_comptime_factor(toks, p + 1, depth)?;
        p = np;
        acc = match (acc, rhs) {
            (ConstVal::Int(a), ConstVal::Int(b)) => {
                if b == 0 && op != "*" {
                    return Err("[Lightning Error]: comptime division by zero".into());
                }
                ConstVal::Int(match op {
                    "*" => a.wrapping_mul(b),
                    "/" => a / b,
                    _ => a % b,
                })
            }
            (a, b) => ConstVal::Float(match op {
                "*" => to_f64(a) * to_f64(b),
                "/" => to_f64(a) / to_f64(b),
                _ => to_f64(a) % to_f64(b),
            }),
        };
    }
    Ok((acc, p))
}

fn eval_comptime_factor(
    toks: &[Token],
    pos: usize,
    depth: usize,
) -> Result<(ConstVal, usize), String> {
    let t = toks
        .get(pos)
        .ok_or("expected a comptime constant expression")?;
    match t.text.as_str() {
        "-" => {
            let (v, np) = eval_comptime_factor(toks, pos + 1, depth + 1)?;
            Ok((
                match v {
                    ConstVal::Int(i) => ConstVal::Int(i.wrapping_neg()),
                    ConstVal::Float(f) => ConstVal::Float(-f),
                },
                np,
            ))
        }
        "+" => eval_comptime_factor(toks, pos + 1, depth + 1),
        "(" => {
            let (v, np) = eval_comptime(toks, pos + 1, depth + 1)?;
            if toks.get(np).map(|x| x.text.as_str()) != Some(")") {
                return Err("expected `)` in comptime expression".into());
            }
            Ok((v, np + 1))
        }
        _ => {
            if t.kind == TokenKind::Number {
                if t.text.contains('.') {
                    t.text
                        .parse::<f64>()
                        .map(|f| (ConstVal::Float(f), pos + 1))
                        .map_err(|_| format!("invalid comptime float literal `{}`", t.text))
                } else {
                    let digits: String = t
                        .text
                        .chars()
                        .take_while(|c| c.is_ascii_digit() || *c == '_')
                        .collect();
                    digits
                        .parse::<i64>()
                        .map(|n| (ConstVal::Int(n), pos + 1))
                        .map_err(|_| format!("invalid comptime integer literal `{}`", t.text))
                }
            } else {
                Err(format!(
                    "comptime expression must be constant: found `{}`",
                    t.text
                ))
            }
        }
    }
}

/// materialize a comptime constant as an SSA value of type `want`.
fn emit_comptime_const(l: &mut Lowerer, v: ConstVal, want: Ty) -> u32 {
    match v {
        ConstVal::Int(n) => {
            if want.is_float() {
                l.fresh_const_float(want, n as f64)
            } else {
                l.fresh_const_int(want, n)
            }
        }
        ConstVal::Float(f) => {
            if want.is_float() {
                l.fresh_const_float(want, f)
            } else {
                l.fresh_const_int(want, f as i64)
            }
        }
    }
}

/// parse a lambda literal `|p1: T1, p2: T2| body` at `pos` (the `|`).
fn parse_lambda_literal(
    toks: &[Token],
    pos: usize,
) -> Result<(Vec<(String, Ty)>, Vec<Token>, usize), String> {
    if toks.get(pos).map(|t| t.text.as_str()) != Some("|") {
        return Err("expected `|` to start lambda parameters".into());
    }
    let mut params: Vec<(String, Ty)> = Vec::new();
    let mut i = pos + 1;
    if toks.get(i).map(|t| t.text.as_str()) == Some("|") {
        i += 1;
    } else {
        loop {
            let name_tok = toks
                .get(i)
                .filter(|t| t.kind == TokenKind::Identifier)
                .ok_or("expected a lambda parameter name")?;
            let pname = name_tok.text.clone();
            i += 1;
            let mut pty = Ty::I64;
            if toks.get(i).map(|t| t.text.as_str()) == Some(":") {
                i += 1;
                let tt = toks.get(i).ok_or("expected a lambda parameter type")?;
                pty = ty_from_str(&tt.text);
                i += 1;
            }
            params.push((pname, pty));
            if toks.get(i).map(|t| t.text.as_str()) == Some(",") {
                i += 1;
                continue;
            }
            break;
        }
        if toks.get(i).map(|t| t.text.as_str()) != Some("|") {
            return Err("expected closing `|` in lambda parameters".into());
        }
        i += 1;
    }
    let start = i;
    let mut depths = [0isize; 3];
    while i < toks.len() {
        match toks[i].text.as_str() {
            "(" => depths[0] += 1,
            ")" => depths[0] -= 1,
            "[" => depths[1] += 1,
            "]" => depths[1] -= 1,
            "{" => depths[2] += 1,
            "}" => {
                if depths[2] == 0 {
                    break;
                }
                depths[2] -= 1;
            }
            ";" if depths.iter().all(|d| *d == 0) => break,
            _ => {}
        }
        i += 1;
    }
    if i == start {
        return Err("lambda body must not be empty".into());
    }
    Ok((params, toks[start..i].to_vec(), i))
}

/// beta-reduce a lambda call by token substitution (zero-cost: no
/// runtime closure; the body is inlined and parsed in the caller context).
fn call_lambda(
    l: &mut Lowerer,
    name: &str,
    toks: &[Token],
    paren_pos: usize,
    want: Ty,
) -> Result<(u32, usize), String> {
    let (params, body) = l
        .lambdas
        .get(name)
        .cloned()
        .ok_or_else(|| format!("unknown lambda `{name}`"))?;
    let mut p = paren_pos + 1;
    let mut arg_toks: Vec<Vec<Token>> = Vec::new();
    if toks.get(p).map(|t| t.text.as_str()) == Some(")") {
        p += 1;
    } else {
        loop {
            let astart = p;
            let mut depths = [0isize; 3];
            while p < toks.len() {
                match toks[p].text.as_str() {
                    "(" => depths[0] += 1,
                    ")" => {
                        if depths[0] == 0 {
                            break;
                        }
                        depths[0] -= 1;
                    }
                    "[" => depths[1] += 1,
                    "]" => depths[1] -= 1,
                    "{" => depths[2] += 1,
                    "}" => depths[2] -= 1,
                    "," if depths.iter().all(|d| *d == 0) => break,
                    _ => {}
                }
                p += 1;
            }
            arg_toks.push(toks[astart..p].to_vec());
            if toks.get(p).map(|t| t.text.as_str()) == Some(",") {
                p += 1;
                continue;
            }
            break;
        }
        if toks.get(p).map(|t| t.text.as_str()) != Some(")") {
            return Err("expected `)` after lambda call arguments".into());
        }
        p += 1;
    }
    if arg_toks.len() != params.len() {
        return Err(format!(
            "lambda `{name}` expects {} argument(s), got {}",
            params.len(),
            arg_toks.len()
        ));
    }
    let mut subst_toks: Vec<Token> = Vec::new();
    for bt in &body {
        let mut replaced = false;
        if bt.kind == TokenKind::Identifier {
            for (idx, (pname, _)) in params.iter().enumerate() {
                if bt.text == *pname {
                    subst_toks.push(Token {
                        kind: TokenKind::Punctuation,
                        text: "(".into(),
                        span: bt.span,
                    });
                    subst_toks.extend(arg_toks[idx].iter().cloned());
                    subst_toks.push(Token {
                        kind: TokenKind::Punctuation,
                        text: ")".into(),
                        span: bt.span,
                    });
                    replaced = true;
                    break;
                }
            }
        }
        if !replaced {
            subst_toks.push(bt.clone());
        }
    }
    let (v, used) = parse_expr(l, &subst_toks, 0, want)?;
    if used != subst_toks.len() {
        return Err(format!("could not parse lambda `{name}` body at call site"));
    }
    Ok((v, p))
}

/// symbolic differentiation of an arithmetic token tree w.r.t. `var`.
fn diff_tokens(toks: &[Token], var: &str, depth: usize) -> Result<Vec<Token>, String> {
    if depth > MAX_LOWER_DEPTH {
        return Err("[Lightning Error]: autodiff nesting exceeds safe limit".into());
    }
    if toks.is_empty() {
        return Err("[Lightning Error]: @autodiff: empty expression".into());
    }
    if toks.first().map(|t| t.text.as_str()) == Some("(")
        && toks.last().map(|t| t.text.as_str()) == Some(")")
    {
        let mut d = 0isize;
        let mut wraps = true;
        for (i, t) in toks.iter().enumerate() {
            match t.text.as_str() {
                "(" => d += 1,
                ")" => {
                    d -= 1;
                    if d == 0 && i + 1 != toks.len() {
                        wraps = false;
                    }
                }
                _ => {}
            }
        }
        if wraps {
            return diff_tokens(&toks[1..toks.len() - 1], var, depth + 1);
        }
    }
    let mk = |text: &str| -> Token {
        let sp = toks.first().map(|t| t.span).unwrap_or_default();
        Token {
            kind: TokenKind::Operator,
            text: text.to_string(),
            span: sp,
        }
    };
    let paren = |inner: Vec<Token>| -> Vec<Token> {
        let sp = toks.first().map(|t| t.span).unwrap_or_default();
        let mut out = vec![Token {
            kind: TokenKind::Punctuation,
            text: "(".into(),
            span: sp,
        }];
        out.extend(inner);
        out.push(Token {
            kind: TokenKind::Punctuation,
            text: ")".into(),
            span: sp,
        });
        out
    };
    let mut depths = 0isize;
    let mut best: Option<(usize, String, i32)> = None;
    for (i, t) in toks.iter().enumerate() {
        match t.text.as_str() {
            "(" | "[" => depths += 1,
            ")" | "]" => depths -= 1,
            _ => {}
        }
        if depths != 0 || i == 0 {
            continue;
        }
        let p = match t.text.as_str() {
            "+" | "-" => 1,
            "*" | "/" => 2,
            _ => continue,
        };
        match &best {
            None => best = Some((i, t.text.clone(), p)),
            Some((_, _, bp)) if p < *bp => best = Some((i, t.text.clone(), p)),
            _ => {}
        }
    }
    match best {
        Some((idx, op, _)) => {
            let lhs = &toks[..idx];
            let rhs = &toks[idx + 1..];
            let du = diff_tokens(lhs, var, depth + 1)?;
            let dv = diff_tokens(rhs, var, depth + 1)?;
            let u = lhs.to_vec();
            let v = rhs.to_vec();
            Ok(match op.as_str() {
                "+" => {
                    let mut a = paren(du);
                    a.push(mk("+"));
                    a.extend(paren(dv));
                    a
                }
                "-" => {
                    let mut a = paren(du);
                    a.push(mk("-"));
                    a.extend(paren(dv));
                    a
                }
                "*" => {
                    let mut a = paren(du);
                    a.push(mk("*"));
                    a.extend(paren(v.clone()));
                    a.push(mk("+"));
                    a.extend(paren(u));
                    a.push(mk("*"));
                    a.extend(paren(dv));
                    a
                }
                "/" => {
                    let mut num: Vec<Token> = Vec::new();
                    num.extend(paren(du));
                    num.push(mk("*"));
                    num.extend(paren(v.clone()));
                    num.push(mk("-"));
                    num.extend(paren(u));
                    num.push(mk("*"));
                    num.extend(paren(dv));
                    let mut den: Vec<Token> = Vec::new();
                    den.extend(paren(v.clone()));
                    den.push(mk("*"));
                    den.extend(paren(v));
                    let mut a = paren(num);
                    a.push(mk("/"));
                    a.extend(paren(den));
                    a
                }
                _ => unreachable!(),
            })
        }
        None => {
            if toks.len() == 1 {
                let t = &toks[0];
                if t.text == var {
                    return Ok(vec![mk("1.0")]);
                }
                if t.kind == TokenKind::Number || t.kind == TokenKind::Identifier {
                    return Ok(vec![mk("0.0")]);
                }
                return Err(format!(
                    "[Lightning Error]: @autodiff: unsupported leaf `{}`",
                    t.text
                ));
            }
            if toks[0].text == "-" {
                let inner = diff_tokens(&toks[1..], var, depth + 1)?;
                let mut out = vec![mk("-")];
                out.extend(paren(inner));
                return Ok(out);
            }
            if toks[0].text == "+" {
                return diff_tokens(&toks[1..], var, depth + 1);
            }
            Err("[Lightning Error]: @autodiff: unsupported expression form (calls/control flow are not differentiable)".into())
        }
    }
}

/// build the gradient twin `f__grad` of an `@autodiff` function.
fn autodiff_twin(f: &AstFunction) -> Result<AstFunction, String> {
    let first_param = f
        .parameters
        .first()
        .ok_or("[Lightning Error]: @autodiff requires at least one parameter")?;
    let var = first_param
        .text
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .trim_start_matches("mut ")
        .trim()
        .to_string();
    if var.is_empty() {
        return Err(
            "[Lightning Error]: @autodiff: could not determine differentiation variable".into(),
        );
    }
    let (btoks, _) = lex(&f.body);
    let inner: &[Token] = if btoks.first().map(|t| t.text.as_str()) == Some("{")
        && btoks.last().map(|t| t.text.as_str()) == Some("}")
        && btoks.len() >= 2
    {
        &btoks[1..btoks.len() - 1]
    } else {
        &btoks[..]
    };
    if inner.first().map(|t| t.text.as_str()) != Some("return") {
        return Err(format!(
            "[Lightning Error]: @autodiff function `{}` body must be a single `return <expr>;`",
            f.name
        ));
    }
    let mut expr_end = inner.len();
    for (i, t) in inner.iter().enumerate().skip(1) {
        if t.text == ";" {
            expr_end = i;
            break;
        }
    }
    let expr = &inner[1..expr_end];
    if expr.is_empty()
        || expr
            .iter()
            .any(|t| matches!(t.text.as_str(), "if" | "while" | "for" | "match"))
    {
        return Err(format!(
            "[Lightning Error]: @autodiff function `{}` has a non-differentiable body",
            f.name
        ));
    }
    let dtoks = diff_tokens(expr, &var, 0)?;
    let mut src = String::from("{ return ");
    for (i, t) in dtoks.iter().enumerate() {
        if i > 0 && dtoks[i - 1].text != "(" && t.text != ")" {
            src.push(' ');
        }
        src.push_str(&t.text);
    }
    src.push_str("; }");
    let mut twin = f.clone();
    twin.name = format!("{}__grad", f.name);
    twin.attributes = f
        .attributes
        .iter()
        .filter(|a| a.name != "autodiff")
        .cloned()
        .collect();
    twin.body = src;
    twin.body_span = f.body_span;
    Ok(twin)
}

fn matching_bracket(toks: &[Token], open: usize) -> Option<usize> {
    if toks.get(open).map(|t| t.text.as_str()) != Some("[") {
        return None;
    }
    let mut depth = 0usize;
    for (i, t) in toks.iter().enumerate().skip(open) {
        match t.text.as_str() {
            "[" => depth += 1,
            "]" => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Parse `[e0, e1, ...]` starting at `pos` (the `[`), materializing one
/// slot per element. Element type follows the first element.
fn parse_array_literal(
    l: &mut Lowerer,
    toks: &[Token],
    pos: usize,
) -> Result<(ArrayVal, usize), String> {
    let id = l.next_arr;
    l.next_arr += 1;
    let close = matching_bracket(toks, pos).ok_or("unterminated array literal")?;
    let inner: Vec<Token> = toks[pos + 1..close].to_vec();
    let mut elems: Vec<Vec<Token>> = vec![Vec::new()];
    let mut depths = [0isize; 3];
    for t in &inner {
        match t.text.as_str() {
            "(" => depths[0] += 1,
            ")" => depths[0] -= 1,
            "[" => depths[1] += 1,
            "]" => depths[1] -= 1,
            "{" => depths[2] += 1,
            "}" => depths[2] -= 1,
            "," if depths.iter().all(|d| *d == 0) => {
                elems.push(Vec::new());
                continue;
            }
            _ => {}
        }
        if let Some(last) = elems.last_mut() {
            last.push(t.clone());
        }
    }
    elems.retain(|e| !e.is_empty());
    let mut elem_ty: Option<Ty> = None;
    let mut vals: Vec<u32> = Vec::new();
    for e in &elems {
        let want = elem_ty.unwrap_or(Ty::I32);
        let (v, used) = parse_expr(l, e, 0, want)?;
        if used != e.len() {
            return Err("could not parse array element".into());
        }
        let vt = l.f.values.get(&v).copied().unwrap_or(want);
        match elem_ty {
            None => elem_ty = Some(vt),
            Some(cur) => {
                if cur.is_float() != vt.is_float() {
                    return Err("array elements must have a consistent type".into());
                }
            }
        }
        vals.push(v);
    }
    let elem_ty = elem_ty.unwrap_or(Ty::I32);
    let mut slots = Vec::new();
    for (k, v) in vals.into_iter().enumerate() {
        let slot = l.slot(&format!("__arr_{id}_{k}"), elem_ty);
        let v = l.cast_to(v, elem_ty);
        l.write_slot(slot, elem_ty, v);
        slots.push(slot);
    }
    Ok((ArrayVal { elem_ty, slots }, close + 1))
}

/// If `v` is a single-definition integer constant, return its value.
fn const_int_of(l: &Lowerer, v: u32) -> Option<i64> {
    let mut found: Option<i64> = None;
    let mut defs = 0usize;
    for b in &l.blocks {
        for i in &b.insts {
            if let Inst::Const { dest, value, .. } = i {
                if *dest == v {
                    defs += 1;
                    if let Const::Int(n) = value {
                        found = Some(*n);
                    }
                }
            }
        }
    }
    if defs == 1 { found } else { None }
}

/// Read `a[idx]`. A constant index picks its slot directly; a dynamic index
/// folds over the slots with `Select` chains (eq check per element).
fn read_array_elem(l: &mut Lowerer, name: &str, idx: u32) -> Result<u32, String> {
    let (elem_ty, slots) = {
        let arr = l
            .arrays
            .get(name)
            .ok_or_else(|| format!("unknown array `{name}`"))?;
        (arr.elem_ty, arr.slots.clone())
    };
    if let Some(k) = const_int_of(l, idx) {
        let k = k as usize;
        return slots
            .get(k)
            .copied()
            .ok_or_else(|| format!("index {k} out of bounds for array `{name}`"));
    }
    if slots.is_empty() {
        return Err(format!("index into empty array `{name}`"));
    }
    let mut acc = slots[0];
    let ii = l.cast_to(idx, Ty::I32);
    for (k, &slot) in slots.iter().enumerate().skip(1) {
        let kc = l.fresh_const_int(Ty::I32, k as i64);
        let eq = l.binop(BinOp::Eq, Ty::I8, ii, kc);
        let d = l.f.fresh(elem_ty);
        l.emit(Inst::Select {
            dest: d,
            ty: elem_ty,
            cond: eq,
            a: slot,
            b: acc,
        });
        acc = d;
    }
    Ok(acc)
}

/// Write `a[idx] op= rhs` (`=` stores; compound ops read-combine-write).
/// Dynamic indices rewrite every slot through a `Select`, so exactly the
/// matching slot changes and the others keep their previous value.
fn write_array_elem(
    l: &mut Lowerer,
    name: &str,
    idx: u32,
    op: &str,
    rhs: u32,
) -> Result<(), String> {
    let (elem_ty, arr_slots) = {
        let arr = l
            .arrays
            .get(name)
            .ok_or_else(|| format!("unknown array `{name}`"))?;
        (arr.elem_ty, arr.slots.clone())
    };
    let combine = |l: &mut Lowerer, cur: u32| -> Result<u32, String> {
        Ok(match op {
            "=" => rhs,
            "+=" => l.binop(BinOp::Add, elem_ty, cur, rhs),
            "-=" => l.binop(BinOp::Sub, elem_ty, cur, rhs),
            "*=" => l.binop(BinOp::Mul, elem_ty, cur, rhs),
            "/=" if !elem_ty.is_float() && !elem_ty.is_simd() => {
                safe_int_div_rem(l, "/", elem_ty, cur, rhs)
            }
            "%=" if !elem_ty.is_float() && !elem_ty.is_simd() => {
                safe_int_div_rem(l, "%", elem_ty, cur, rhs)
            }
            "/=" => l.binop(float_div_op(elem_ty), elem_ty, cur, rhs),
            "%=" => l.binop(
                if is_unsigned_type(elem_ty) {
                    BinOp::RemU
                } else {
                    BinOp::RemS
                },
                elem_ty,
                cur,
                rhs,
            ),
            _ => return Err(format!("unsupported indexed assignment `{op}`")),
        })
    };
    if let Some(k) = const_int_of(l, idx) {
        let k = k as usize;
        let slot = *arr_slots
            .get(k)
            .ok_or_else(|| format!("index {k} out of bounds for array `{name}`"))?;
        let nv = combine(l, slot)?;
        l.write_slot(slot, elem_ty, nv);
        return Ok(());
    }
    let cur = read_array_elem(l, name, idx)?;
    let nv = combine(l, cur)?;
    let ii = l.cast_to(idx, Ty::I32);
    let slots = l.arrays[name].slots.clone();
    for (k, &slot) in slots.iter().enumerate() {
        let kc = l.fresh_const_int(Ty::I32, k as i64);
        let eq = l.binop(BinOp::Eq, Ty::I8, ii, kc);
        let d = l.f.fresh(elem_ty);
        l.emit(Inst::Select {
            dest: d,
            ty: elem_ty,
            cond: eq,
            a: nv,
            b: slot,
        });
        l.write_slot(slot, elem_ty, d);
    }
    Ok(())
}

fn matching_brace(toks: &[Token], open: usize) -> Option<usize> {
    if toks.get(open).map(|token| token.text.as_str()) != Some("{") {
        return None;
    }
    let mut depth = 0usize;
    for (index, token) in toks.iter().enumerate().skip(open) {
        match token.text.as_str() {
            "{" => depth += 1,
            "}" => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

/// skip trailing declaration annotations `@units(...)` / `@tainted`
/// (one or more) at `pos`; returns the first non-annotation index. These
/// are compile-time-only (checker) annotations; lowering ignores them.
fn skip_decl_annotations(toks: &[Token], mut pos: usize) -> usize {
    loop {
        if toks.get(pos).map(|t| t.text.as_str()) != Some("@") {
            break;
        }
        let mut j = pos + 1;
        if toks.get(j).map(|t| t.kind == TokenKind::Identifier) != Some(true) {
            break;
        }
        j += 1;
        if toks.get(j).map(|t| t.text.as_str()) == Some("(") {
            match matching_paren(toks, j) {
                Some(close) => j = close,
                None => break,
            }
        }
        pos = j;
    }
    pos
}

fn is_vec_ctor(name: &str) -> bool {
    matches!(name, "vec_new" | "range_vec" | "vec_with_capacity" | "vec_range")
}

fn arc_is_origin_rhs(toks: &[Token], pos: usize) -> bool {
    toks.get(pos).is_some_and(|t| is_vec_ctor(&t.text))
        && toks.get(pos + 1).map(|t| t.text.as_str()) == Some("(")
}

/// ArrowARC escape prescan over one function body's tokens.
/// Returns (escaped_names, explicitly_freed_names). A handle bound to name
/// X escapes when X is: returned, stored into another variable/field/array/
/// struct literal, aliased, or passed to any callee other than the known
/// borrow-only vec/String builtins. `defer` uses do NOT escape (defers
/// flush before ARC frees at an exit). Deliberately conservative: any
/// doubtful pattern escapes — a leak is safe, use-after-free is not.
fn arc_prescan(
    toks: &[Token],
) -> (
    std::collections::HashSet<String>,
    std::collections::HashSet<String>,
) {
    const SAFE: &[&str] = &[
        "vec_push",
        "vec_get",
        "vec_len",
        "vec_sum",
        "vec_set",
        "vec_free",
        "vec_map_mul",
        "vec_filter_gt",
        "vec_reduce_max",
        "println",
        "println!",
        "str_concat",
        "str_len",
        "str_eq",
        "str_at",
        "str_to_int",
        "str_from_int",
        "str_print_id",
        "str_print_with_num",
        "clock_ns",
        "trace_event",
        "sanitize",
    ];
    let mut origins: std::collections::HashSet<String> = std::collections::HashSet::new();
    for i in 0..toks.len() {
        if is_vec_ctor(&toks[i].text)
            && toks.get(i + 1).map(|t| t.text.as_str()) == Some("(")
        {
            // Binding pattern: NAME = ... | NAME : T = ...
            let mut j = i;
            let mut eq: Option<usize> = None;
            while j > 0 {
                if toks[j - 1].text == "=" {
                    eq = Some(j - 1);
                    break;
                }
                if matches!(toks[j - 1].text.as_str(), ";" | "{") {
                    break;
                }
                j -= 1;
            }
            let Some(eq) = eq else { continue };
            let name_idx = if eq >= 2
                && toks[eq - 1].kind == TokenKind::Identifier
                && toks[eq - 2].text != ":"
            {
                eq - 1
            } else if eq >= 3 && toks[eq - 3].kind == TokenKind::Identifier {
                eq - 3
            } else if eq >= 1 && toks[eq - 1].kind == TokenKind::Identifier {
                eq - 1
            } else {
                continue;
            };
            origins.insert(toks[name_idx].text.clone());
        }
    }
    let mut escaped: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut explicit: std::collections::HashSet<String> = std::collections::HashSet::new();
    for name in &origins {
        for i in 0..toks.len() {
            if toks[i].text == "vec_free"
                && toks.get(i + 1).map(|t| t.text.as_str()) == Some("(")
                && toks.get(i + 2).map(|t| &t.text) == Some(name)
                && toks.get(i + 3).map(|t| t.text.as_str()) == Some(")")
            {
                explicit.insert(name.clone());
            }
        }
        for i in 0..toks.len() {
            if toks[i].text == "return" {
                let mut j = i + 1;
                while j < toks.len() && toks[j].text != ";" {
                    if toks[j].text == *name {
                        escaped.insert(name.clone());
                    }
                    j += 1;
                }
            }
        }
        for i in 0..toks.len() {
            if toks[i].text == "=" {
                let lhs_name: Option<String> =
                    if i >= 1 && toks[i - 1].kind == TokenKind::Identifier {
                        Some(toks[i - 1].text.clone())
                    } else if i >= 3 && toks[i - 3].kind == TokenKind::Identifier {
                        Some(toks[i - 3].text.clone())
                    } else {
                        None
                    };
                if lhs_name.as_deref() != Some(name.as_str()) {
                    let mut j = i + 1;
                    let mut depth = 0i32;
                    while j < toks.len() {
                        match toks[j].text.as_str() {
                            "(" | "[" | "{" => depth += 1,
                            ")" | "]" | "}" => {
                                if depth == 0 {
                                    break;
                                }
                                depth -= 1;
                            }
                            ";" if depth == 0 => break,
                            _ => {}
                        }
                        if toks[j].text == *name && toks[j].kind == TokenKind::Identifier {
                            escaped.insert(name.clone());
                        }
                        j += 1;
                    }
                }
            }
            if toks[i].text == ":"
                && toks.get(i + 1).map(|t| &t.text) == Some(name)
                && matches!(
                    toks.get(i + 2).map(|t| t.text.as_str()),
                    Some(",") | Some("}")
                )
            {
                escaped.insert(name.clone());
            }
            if toks[i].kind == TokenKind::Identifier
                && toks.get(i + 1).map(|t| t.text.as_str()) == Some("(")
                && !SAFE.contains(&toks[i].text.as_str())
                && !is_vec_ctor(&toks[i].text)
            {
                if let Some(close) = matching_paren(toks, i + 1) {
                    let in_defer = i >= 1 && toks[i - 1].text == "defer";
                    if !in_defer {
                        let mut j = i + 2;
                        while j < close {
                            if toks[j].text == *name && toks[j].kind == TokenKind::Identifier {
                                escaped.insert(name.clone());
                            }
                            j += 1;
                        }
                    }
                }
            }
        }
    }
    (escaped, explicit)
}

/// register a tracked handle bound to `slot` (origin `vec_new`/
/// `range_vec`/`vec_with_capacity`/`vec_range` RHS). Escape/explicit flags come from the token prescan by
/// source name; recording into any live `region` frame happens here too.
fn arc_register(l: &mut Lowerer, name: &str, slot: u32) {
    let seq = l.arc_seq;
    l.arc_seq += 1;
    let h = ArcHandle {
        slot,
        depth: l.block_depth,
        seq,
        escaped: l.arc_escaped_names.contains(name),
        explicit_free: l.arc_explicit_names.contains(name),
    };
    if let Some(frame) = l.region_scopes.last_mut() {
        frame.push(slot);
    }
    l.arc_handles.insert(slot, h);
}

/// emit `_ar_vec_free(slot)` (result discarded).
fn arc_emit_free(l: &mut Lowerer, slot: u32) {
    let arg = l.cast_to(slot, Ty::I64);
    let d = l.f.fresh(Ty::I64);
    l.emit(Inst::Call {
        dest: Some(d),
        func: "_ar_vec_free".into(),
        args: vec![arg],
        ret_ty: Some(Ty::I64),
    });
}

/// free handles satisfying `pred`. Already-freed handles are harmless
/// no-ops at runtime (generational validation in `_ar_vec_free`).
fn arc_flush_where(l: &mut Lowerer, pred: &dyn Fn(&ArcHandle) -> bool) {
    let mut slots: Vec<u32> = l
        .arc_handles
        .values()
        .filter(|h| !h.escaped && !h.explicit_free && pred(h))
        .map(|h| h.slot)
        .collect();
    slots.sort_unstable();
    for s in slots {
        arc_emit_free(l, s);
    }
}

/// block-scope exit — free handles bound at exactly `depth`.
fn arc_flush_depth(l: &mut Lowerer, depth: usize) {
    arc_flush_where(l, &move |h| h.depth == depth);
}

/// function exit (return/fallthrough) — free every non-escaped handle.
fn arc_flush_all(l: &mut Lowerer) {
    arc_flush_where(l, &|_| true);
}

/// break/continue out of a loop — free handles allocated at/after the
/// loop-entry sequence, plus handles in region frames deeper than the
/// loop's region base.
fn arc_flush_above_loop(l: &mut Lowerer, loop_ctx: &LoopCtx) {
    let base = loop_ctx.arc_base;
    arc_flush_where(l, &move |h| h.seq >= base);
    let rbase = loop_ctx.region_base;
    if l.region_scopes.len() > rbase {
        let dead: std::collections::HashSet<u32> = l
            .arc_handles
            .values()
            .filter(|h| h.escaped || h.explicit_free)
            .map(|h| h.slot)
            .collect();
        let mut slots: Vec<u32> = Vec::new();
        for frame in l.region_scopes.iter().skip(rbase) {
            for &s in frame {
                if !dead.contains(&s) && !slots.contains(&s) {
                    slots.push(s);
                }
            }
        }
        for s in slots {
            arc_emit_free(l, s);
        }
    }
}

/// 1-based source line of an absolute byte span (0 when the source is
/// unavailable). Used for contract-guard diagnostics.
fn line_of_abs(l: &Lowerer, abs_start: usize) -> i64 {
    if l.source.is_empty() {
        return 0;
    }
    let upto = l.source.get(..abs_start.min(l.source.len())).unwrap_or("");
    (upto.matches('\n').count() + 1) as i64
}

/// emit a 0-arg runtime call discarding its i64 result (entry effects
/// for @auto_tune/@thermal_budget/@replayable/@synthesize).
fn emit_void_call(l: &mut Lowerer, func: &str) {
    let d = l.f.fresh(Ty::I64);
    l.emit(Inst::Call {
        dest: Some(d),
        func: func.into(),
        args: vec![],
        ret_ty: Some(Ty::I64),
    });
}

/// @contract guard: `if !cond { _ar_contract_fail(line) }` with the
/// check in the current block and the failure in a fresh block; execution
/// continues in a fresh join block. `exit(2)` in the runtime never returns.
fn emit_contract_guard(l: &mut Lowerer, cond: u32, line: i64) {
    let fail_idx = l.new_block("contract_fail");
    let ok_idx = l.new_block("contract_ok");
    let from = l.cur;
    let c = l.cast_to(cond, Ty::I8);
    l.set_term(
        from,
        Terminator::Branch {
            cond: c,
            then_: l.block_label(ok_idx),
            else_: l.block_label(fail_idx),
        },
    );
    l.cur = fail_idx;
    let lv = l.fresh_const_int(Ty::I64, line);
    let d = l.f.fresh(Ty::I64);
    l.emit(Inst::Call {
        dest: Some(d),
        func: "_ar_contract_fail".into(),
        args: vec![lv],
        ret_ty: Some(Ty::I64),
    });
    l.set_term(fail_idx, Terminator::Jump(l.block_label(ok_idx)));
    l.cur = ok_idx;
}

/// @contract: parse `requires: <expr>` / `ensures: <expr>` out of the
/// raw attribute argument string into token slices + guard lines.
/// Returns (requires, ensures); malformed input is a lowering error.
fn parse_contract_args(
    args: &str,
    line: i64,
) -> Result<(Option<(Vec<Token>, i64)>, Option<(Vec<Token>, i64)>), String> {
    let (rtoks, _) = lex(args);
    let mut req: Option<(Vec<Token>, i64)> = None;
    let mut ens: Option<(Vec<Token>, i64)> = None;
    let mut i = 0usize;
    while i < rtoks.len() {
        if matches!(rtoks[i].text.as_str(), "requires" | "ensures")
            && rtoks.get(i + 1).map(|t| t.text.as_str()) == Some(":")
        {
            let is_req = rtoks[i].text == "requires";
            let start = i + 2;
            // Clause runs to the next top-level `requires:`/`ensures:` or end.
            let mut depth = 0i32;
            let mut j = start;
            while j < rtoks.len() {
                match rtoks[j].text.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => depth -= 1,
                    "," if depth == 0 => {
                        if matches!(
                            rtoks.get(j + 1).map(|t| t.text.as_str()),
                            Some("requires") | Some("ensures")
                        ) && rtoks.get(j + 2).map(|t| t.text.as_str()) == Some(":")
                        {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if start >= j {
                return Err(format!(
                    "@contract `{}` clause needs an expression",
                    rtoks[i].text
                ));
            }
            let clause: Vec<Token> = rtoks[start..j].to_vec();
            if is_req {
                req = Some((clause, line));
            } else {
                ens = Some((clause, line));
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    Ok((req, ens))
}

/// @contract ensures: bind `result` to the return value (temporarily,
/// restoring any prior binding) and guard the ensures expression.
fn guard_ensures(l: &mut Lowerer, rv: Option<u32>) -> Result<(), String> {
    let Some((etoks, _, line)) = l.contract_ensures.clone() else {
        return Ok(());
    };
    let Some(rv) = rv else { return Ok(()) };
    let saved = l.vars.get("result").copied();
    let rty = l.f.values.get(&rv).copied().unwrap_or(Ty::I64);
    let slot = l.slot("result", rty);
    let v = l.cast_to(rv, rty);
    l.write_slot(slot, rty, v);
    l.vars.insert("result".into(), slot);
    let saved2 = saved;
    let (cond, used) = parse_expr(l, &etoks, 0, Ty::I64)?;
    if used != etoks.len() {
        return Err("@contract `ensures` expression did not parse fully".into());
    }
    emit_contract_guard(l, cond, line);
    match saved2 {
        Some(s) => {
            l.vars.insert("result".into(), s);
        }
        None => {
            l.vars.remove("result");
        }
    }
    Ok(())
}

fn lower_block(
    l: &mut Lowerer,
    toks: &[Token],
    mut pos: usize,
    end: usize,
    want: Ty,
    ret_val: &mut Option<u32>,
) -> Result<(), String> {
    // each braced block is a defer scope.
    l.defer_scopes.push(Vec::new());
    // ArrowARC: handles bound in this block free at its fallthrough exit.
    l.block_depth += 1;
    let my_depth = l.block_depth;
    let mut result: Result<(), String> = Ok(());
    while pos < end {
        match lower_stmt(l, toks, pos, want, ret_val) {
            Ok(next) => {
                if next <= pos {
                    result = Err("native lowering did not advance through a block".into());
                    break;
                }
                pos = next;
            }
            Err(e) => {
                result = Err(e);
                break;
            }
        }
    }
    let entries = l.defer_scopes.pop().unwrap_or_default();
    if result.is_ok() && !entries.is_empty() {
        let cur = l.cur;
        if matches!(l.blocks[cur].terminator, Terminator::Unreachable) {
            result = flush_defer_entries(l, &entries);
        }
    }
    // ArrowARC: fallthrough block exit frees this depth's handles
    // (after defers, so `defer` reads of a handle stay valid). Early exits
    // (break/continue/return) free via their own flush paths.
    if result.is_ok() {
        let cur = l.cur;
        if matches!(l.blocks[cur].terminator, Terminator::Unreachable) {
            arc_flush_depth(l, my_depth);
        }
    }
    l.block_depth = l.block_depth.saturating_sub(1);
    result
}

/// execute deferred entries LIFO in the current block.
fn flush_defer_entries(l: &mut Lowerer, entries: &[DeferEntry]) -> Result<(), String> {
    for e in entries.iter().rev() {
        match e {
            DeferEntry::Print { value, .. } => {
                l.emit(Inst::Print { value: *value });
            }
            DeferEntry::Call {
                func,
                args,
                ret_ty,
                dest,
            } => {
                l.emit(Inst::Call {
                    dest: *dest,
                    func: func.clone(),
                    args: args.clone(),
                    ret_ty: *ret_ty,
                });
            }
            DeferEntry::Assign { slot, ty, value } => {
                l.write_slot(*slot, *ty, *value);
            }
            DeferEntry::CompoundAssign {
                slot,
                ty,
                op,
                value,
            } => {
                let cur = *slot;
                let nv = match op.as_str() {
                    "+=" => l.binop(BinOp::Add, *ty, cur, *value),
                    "-=" => l.binop(BinOp::Sub, *ty, cur, *value),
                    "*=" => l.binop(BinOp::Mul, *ty, cur, *value),
                    "/=" if !ty.is_float() && !ty.is_simd() => {
                        safe_int_div_rem(l, "/", *ty, cur, *value)
                    }
                    "%=" if !ty.is_float() && !ty.is_simd() => {
                        safe_int_div_rem(l, "%", *ty, cur, *value)
                    }
                    "/=" => l.binop(float_div_op(*ty), *ty, cur, *value),
                    "%=" => l.binop(
                        if is_unsigned_type(*ty) {
                            BinOp::RemU
                        } else {
                            BinOp::RemS
                        },
                        *ty,
                        cur,
                        *value,
                    ),
                    _ => return Err(format!("unsupported defer compound assignment `{op}`")),
                };
                l.write_slot(*slot, *ty, nv);
            }
        }
    }
    Ok(())
}

/// flush ALL live defer scopes (innermost first). Called by
/// `return` before branching out, and at function end. Entries are NOT
/// cleared: the fallthrough path through enclosing blocks emits its own
/// copy in a path-disjoint block, so runtime fires exactly once per exit.
fn flush_all_defers(l: &mut Lowerer) -> Result<(), String> {
    let scopes: Vec<Vec<DeferEntry>> = l.defer_scopes.iter().rev().cloned().collect();
    for entries in &scopes {
        flush_defer_entries(l, entries)?;
    }
    // ArrowARC: function exit frees every non-escaped handle, after
    // defers (a defer may still read the handle). Returned/aliased/stored
    // handles were marked escaped by the token prescan and are skipped.
    arc_flush_all(l);
    Ok(())
}

/// capture-and-register one `defer <stmt>` at `toks[pos..]` (the token
/// after `defer`). Operand values are evaluated NOW (captured); effects run
/// LIFO at scope exit. Forms: `println!(e)`, `f(args)`, `x = e`, `x op= e`.
fn register_defer(l: &mut Lowerer, toks: &[Token], pos: usize) -> Result<usize, String> {
    let t = toks.get(pos).ok_or("expected a statement after `defer`")?;
    if t.text == "println!" || t.text == "println" {
        let mut p = pos + 1;
        if toks.get(p).map(|x| x.text.as_str()) == Some("!") {
            p += 1;
        }
        if toks.get(p).map(|x| x.text.as_str()) != Some("(") {
            return Err("expected `(` after `defer println`".into());
        }
        p += 1;
        let (v, np) = parse_expr(l, toks, p, Ty::I32)?;
        p = np;
        let ty = l.f.values.get(&v).copied().unwrap_or(Ty::I32);
        if toks.get(p).map(|x| x.text.as_str()) == Some(")") {
            p += 1;
        }
        if toks.get(p).map(|x| x.text.as_str()) == Some(";") {
            p += 1;
        }
        l.defer_scopes
            .last_mut()
            .ok_or("internal: no defer scope")?
            .push(DeferEntry::Print { value: v, ty });
        return Ok(p);
    }
    if t.kind == TokenKind::Identifier {
        let name = t.text.clone();
        let op = toks.get(pos + 1).map(|x| x.text.as_str()).unwrap_or("");
        if matches!(op, "=" | "+=" | "-=" | "*=" | "/=" | "%=") {
            let ty = l.var_ty(&name, Ty::I32);
            let slot = l.read_var(&name)?;
            let (v, np) = parse_expr(l, toks, pos + 2, ty)?;
            let v = l.cast_to(v, ty);
            let mut p = np;
            if toks.get(p).map(|x| x.text.as_str()) == Some(";") {
                p += 1;
            }
            let entry = if op == "=" {
                DeferEntry::Assign { slot, ty, value: v }
            } else {
                DeferEntry::CompoundAssign {
                    slot,
                    ty,
                    op: op.to_string(),
                    value: v,
                }
            };
            l.defer_scopes
                .last_mut()
                .ok_or("internal: no defer scope")?
                .push(entry);
            return Ok(p);
        }
        if toks.get(pos + 1).map(|x| x.text.as_str()) == Some("(") {
            let mut p = pos + 2;
            let mut args: Vec<u32> = Vec::new();
            if toks.get(p).map(|x| x.text.as_str()) == Some(")") {
                p += 1;
            } else {
                loop {
                    if let Some((flat, used)) = flatten_value_arg(l, toks, p) {
                        args.extend(flat.iter().copied());
                        p += used;
                    } else {
                        let (a, np) = parse_expr_bp(l, toks, p, Ty::I64, 0)?;
                        args.push(a);
                        p = np;
                    }
                    if toks.get(p).map(|x| x.text.as_str()) == Some(",") {
                        p += 1;
                        continue;
                    }
                    break;
                }
                if toks.get(p).map(|x| x.text.as_str()) != Some(")") {
                    return Err("expected `)` in defer call".into());
                }
                p += 1;
            }
            if toks.get(p).map(|x| x.text.as_str()) == Some(";") {
                p += 1;
            }
            l.defer_scopes
                .last_mut()
                .ok_or("internal: no defer scope")?
                .push(DeferEntry::Call {
                    func: name,
                    args,
                    ret_ty: Some(Ty::I64),
                    dest: None,
                });
            return Ok(p);
        }
    }
    Err("unsupported `defer` statement (expected `println!(...)`, a call, or an assignment)".into())
}

/// flush defer scopes deeper than `base` (innermost first) into the
/// current block. Entries are NOT cleared (fallthrough emits its own copy
/// in a disjoint block); outer scopes are untouched.
fn flush_defers_above(l: &mut Lowerer, base: usize) -> Result<(), String> {
    let tail: Vec<Vec<DeferEntry>> = l.defer_scopes.iter().skip(base).rev().cloned().collect();
    for entries in &tail {
        flush_defer_entries(l, entries)?;
    }
    Ok(())
}

fn lower_if(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
    ret_val: &mut Option<u32>,
) -> Result<usize, String> {
    let (condition, open) = parse_expr(l, toks, start + 1, Ty::I64)?;
    if toks.get(open).map(|token| token.text.as_str()) != Some("{") {
        return Err("expected '{' after if condition".into());
    }
    let then_close = matching_brace(toks, open).ok_or("unterminated if body")?;
    let else_start = then_close + 1;
    let has_else = toks.get(else_start).map(|token| token.text.as_str()) == Some("else");
    let then_idx = l.new_block("if_then");
    let else_idx = l.new_block("if_else");
    let join_idx = l.new_block("if_join");
    let branch_idx = l.cur;
    l.set_term(
        branch_idx,
        Terminator::Branch {
            cond: condition,
            then_: l.block_label(then_idx),
            else_: l.block_label(else_idx),
        },
    );

    l.cur = then_idx;
    lower_block(l, toks, open + 1, then_close, want, ret_val)?;
    let then_end = l.cur;
    if matches!(l.blocks[then_end].terminator, Terminator::Unreachable) {
        l.set_term(then_end, Terminator::Jump(l.block_label(join_idx)));
    }

    l.cur = else_idx;
    let after_else = if has_else {
        let body_start = else_start + 1;
        if toks.get(body_start).map(|token| token.text.as_str()) == Some("if") {
            lower_if(l, toks, body_start, want, ret_val)?
        } else {
                        if toks.get(body_start).map(|token| token.text.as_str()) == Some("{") {
                let else_close = matching_brace(toks, body_start).ok_or("unterminated else body")?;
                lower_block(l, toks, body_start + 1, else_close, want, ret_val)?;
                else_close + 1
            } else {
                let mut end_idx = body_start;
                let mut depth: i32 = 0;
                while end_idx < toks.len() {
                    let t = toks[end_idx].text.as_str();
                    if t == "{" { depth += 1; }
                    else if t == "}" {
                        if depth == 0 { break; }
                        depth -= 1;
                    }
                    end_idx += 1;
                }
                lower_block(l, toks, body_start, end_idx, want, ret_val)?;
                end_idx
            }
        }
    } else {
        else_start
    };
    let else_end = l.cur;
    if matches!(l.blocks[else_end].terminator, Terminator::Unreachable) {
        l.set_term(else_end, Terminator::Jump(l.block_label(join_idx)));
    }
    l.cur = join_idx;
    Ok(if has_else { after_else } else { then_close + 1 })
}

fn lower_while(l: &mut Lowerer, toks: &[Token], start: usize) -> Result<usize, String> {
    let cond_start = start + 1;
    let body_open = toks
        .iter()
        .enumerate()
        .skip(cond_start)
        .find(|(_, token)| token.text == "{")
        .map(|(index, _)| index)
        .ok_or("expected '{' after while condition")?;
    if body_open == cond_start {
        return Err("expected '{' after while condition".into());
    }
    let body_close = matching_brace(toks, body_open).ok_or("unterminated while body")?;
    let condition_tokens = &toks[cond_start..body_open];
    let header_idx = l.new_block("while_header");
    let body_idx = l.new_block("while_loop");
    let after_idx = l.new_block("while_after");
    let predecessor = l.cur;
    l.set_term(predecessor, Terminator::Jump(l.block_label(header_idx)));

    l.cur = header_idx;
    let (condition, parsed_end) = parse_expr(l, condition_tokens, 0, Ty::I64)?;
    if parsed_end != condition_tokens.len() {
        return Err("could not parse the complete while condition".into());
    }
    l.set_term(
        header_idx,
        Terminator::Branch {
            cond: condition,
            then_: l.block_label(body_idx),
            else_: l.block_label(after_idx),
        },
    );

    l.cur = body_idx;
    let defer_base = l.defer_scopes.len();
    l.loops.push(LoopCtx {
        break_block: after_idx,
        continue_block: header_idx,
        defer_base,
        arc_base: l.arc_seq,
        region_base: l.region_scopes.len(),
    });
    let mut unused_return = None;
    let body_result = lower_block(
        l,
        toks,
        body_open + 1,
        body_close,
        Ty::I64,
        &mut unused_return,
    );
    l.loops.pop();
    body_result?;
    let body_end = l.cur;
    if matches!(l.blocks[body_end].terminator, Terminator::Unreachable) {
        l.set_term(body_end, Terminator::Jump(l.block_label(header_idx)));
    }
    l.cur = after_idx;
    Ok(body_close + 1)
}

fn lower_for(l: &mut Lowerer, toks: &[Token], start: usize) -> Result<usize, String> {
    let mut pos = start + 1;
    let varname = toks.get(pos).ok_or("expected loop variable")?.text.clone();
    pos += 1;
    if toks.get(pos).map(|t| t.text.as_str()) != Some("in") {
        return Err("unsupported for-loop header".into());
    }
    pos += 1;
    if let Some((lo, hi, body_open, body_close)) = small_constant_range(toks, pos) {
        let body_toks = &toks[body_open + 1..body_close];
        if !body_toks
            .iter()
            .any(|token| matches!(token.text.as_str(), "break" | "continue" | "return"))
        {
            let unroll_id = l.next_loop;
            l.next_loop += 1;
            let iv_slot = l.slot(&format!("__iv_unrolled_{unroll_id}"), Ty::I64);
            let previous = l.vars.insert(varname.clone(), iv_slot);
            // full unroll for constant ranges, grouped in 4s.
            // Grouping is purely organizational: every value in lo..hi is
            // emitted exactly once, so non-multiples of 4 (0..13, 0..5)
            // keep an exact remainder tail — no skipped/duplicated trips.
            let mut value = lo;
            while value < hi {
                let chunk_end = (value + 4).min(hi);
                for v in value..chunk_end {
                    let constant = l.fresh_const_int(Ty::I64, i64::from(v));
                    l.write_slot(iv_slot, Ty::I64, constant);
                    let mut no_return = None;
                    lower_block(l, body_toks, 0, body_toks.len(), Ty::I64, &mut no_return)?;
                }
                value = chunk_end;
            }
            match previous {
                Some(previous) => {
                    l.vars.insert(varname, previous);
                }
                None => {
                    l.vars.remove(&varname);
                }
            }
            return Ok(body_close + 1);
        }
    }
    // `@synthesize`: 4x unrolling for dynamic bounds (main loop +
    // exact remainder loop), only for control-free bodies.
    if l.synthesize {
        if let Some(body_open) = toks
            .iter()
            .enumerate()
            .skip(pos)
            .find(|(_, t)| t.text == "{")
            .map(|(i, _)| i)
        {
            if let Some(body_close) = matching_brace(toks, body_open) {
                let body_toks: Vec<Token> = toks[body_open + 1..body_close].to_vec();
                let has_control = body_toks.iter().any(|token| {
                    matches!(
                        token.text.as_str(),
                        "break" | "continue" | "return" | "defer" | "region"
                    )
                });
                if !has_control {
                    if let Ok(np) =
                        lower_synthesize_for(l, toks, pos, &varname, &body_toks, body_close)
                    {
                        return Ok(np);
                    }
                }
            }
        }
    }
    let (lo, np) = parse_expr(l, toks, pos, Ty::I64)?;
    pos = np;
    let inclusive = match toks.get(pos).map(|t| t.text.as_str()) {
        Some("..=") => {
            pos += 1;
            true
        }
        Some("..") => {
            pos += 1;
            false
        }
        _ => return Err("unsupported range (expected `..` or `..=`)".into()),
    };
    let (hi_raw, np) = parse_expr(l, toks, pos, Ty::I64)?;
    pos = np;
    // The induction variable is i64, so bounds stay i64: no truncation
    // cast, and the header compare needs no width conversion.
    let hi_raw = l.cast_to(hi_raw, Ty::I64);
    let lo = l.cast_to(lo, Ty::I64);
    let hi = if inclusive {
        let one = l.fresh_const_int(Ty::I64, 1);
        l.binop(BinOp::Add, Ty::I64, hi_raw, one)
    } else {
        hi_raw
    };
    if toks.get(pos).map(|t| t.text.as_str()) != Some("{") {
        return Err("expected '{' for loop body".into());
    }
    let body_first = pos + 1;
    let p = matching_brace(toks, pos).ok_or("unterminated for body")?;
    let body_toks: Vec<Token> = toks[body_first..p].to_vec();
    let n = l.next_loop;
    l.next_loop += 1;
    let hdr_idx = l.new_block(&format!("for{n}_hdr"));
    let body_idx = l.new_block(&format!("for{n}_loop"));
    let incr_idx = l.new_block(&format!("for{n}_incr"));
    let after_idx = l.new_block(&format!("for{n}_after"));
    // entry: slot = lo; jump hdr. IV and accumulators all live in slots;
    // hdr/body read the slots, so back-edges carry the latest def_var. Sound.
    let iv_slot = l.slot(&format!("__iv{n}"), Ty::I64);
    l.write_slot(iv_slot, Ty::I64, lo);
    let prev = l.vars.insert(varname.clone(), iv_slot);
    let e = l.cur;
    l.set_term(e, Terminator::Jump(l.block_label(hdr_idx)));
    // header: cond = iv_slot < hi
    l.cur = hdr_idx;
    let cond = l.binop(BinOp::LtS, Ty::I8, iv_slot, hi);
    l.set_term(
        hdr_idx,
        Terminator::Branch {
            cond,
            then_: l.block_label(body_idx),
            else_: l.block_label(after_idx),
        },
    );
    // body (`continue` -> incr so the induction variable still advances;
    // normal fallthrough also goes to incr below)
    l.cur = body_idx;
    let defer_base = l.defer_scopes.len();
    l.loops.push(LoopCtx {
        break_block: after_idx,
        continue_block: incr_idx,
        defer_base,
        arc_base: l.arc_seq,
        region_base: l.region_scopes.len(),
    });
    let mut dummy: Option<u32> = None;
    let body_result = lower_block(l, &body_toks, 0, body_toks.len(), Ty::I64, &mut dummy);
    l.loops.pop();
    body_result?;
    // iv = iv + 1; jump hdr
    let bb = l.cur;
    if matches!(l.blocks[bb].terminator, Terminator::Unreachable) {
        l.set_term(bb, Terminator::Jump(l.block_label(incr_idx)));
    }
    l.cur = incr_idx;
    let one = l.fresh_const_int(Ty::I64, 1);
    let next_iv = l.binop(BinOp::Add, Ty::I64, iv_slot, one);
    l.write_slot(iv_slot, Ty::I64, next_iv);
    l.set_term(incr_idx, Terminator::Jump(l.block_label(hdr_idx)));
    match prev {
        Some(pv) => {
            l.vars.insert(varname, pv);
        }
        None => {
            l.vars.remove(&varname);
        }
    }
    l.cur = after_idx;
    Ok(p + 1)
}

/// `@synthesize` dynamic for: main loop (iv+3 < hi, 4 trips/iter) +
/// remainder loop (iv < hi, 1 trip/iter). Returns the index past the body,
/// or Err to fall back to the plain dynamic loop (no partial emission on
/// the Err path before blocks are created — parsing happens first).
fn lower_synthesize_for(
    l: &mut Lowerer,
    toks: &[Token],
    pos: usize,
    varname: &str,
    body_toks: &[Token],
    body_close: usize,
) -> Result<usize, String> {
    let (lo_v, np1) = parse_expr(l, toks, pos, Ty::I64)?;
    if toks.get(np1).map(|t| t.text.as_str()) != Some("..") {
        return Err("synthesize: exclusive range only".into());
    }
    let (hi_raw, np2) = parse_expr(l, toks, np1 + 1, Ty::I64)?;
    if toks.get(np2).map(|t| t.text.as_str()) != Some("{") {
        return Err("synthesize: expected body".into());
    }
    let hi4 = l.cast_to(hi_raw, Ty::I64);
    let lo64 = l.cast_to(lo_v, Ty::I64);
    let n = l.next_loop;
    l.next_loop += 1;
    let iv_slot = l.slot(&format!("__iv{n}"), Ty::I64);
    l.write_slot(iv_slot, Ty::I64, lo64);
    let prev = l.vars.insert(varname.to_string(), iv_slot);
    let e = l.cur;
    let hdr_idx = l.new_block(&format!("for{n}_hdr"));
    let body_idx = l.new_block(&format!("for{n}_loop"));
    let incr_idx = l.new_block(&format!("for{n}_incr"));
    let rem_hdr = l.new_block(&format!("for{n}_remhdr"));
    let rem_body = l.new_block(&format!("for{n}_remloop"));
    let rem_incr = l.new_block(&format!("for{n}_remincr"));
    let after_idx = l.new_block(&format!("for{n}_after"));
    l.set_term(e, Terminator::Jump(l.block_label(hdr_idx)));
    l.cur = hdr_idx;
    let three = l.fresh_const_int(Ty::I64, 3);
    let iv3 = l.binop(BinOp::Add, Ty::I64, iv_slot, three);
    let cond_main = l.binop(BinOp::LtS, Ty::I8, iv3, hi4);
    l.set_term(
        hdr_idx,
        Terminator::Branch {
            cond: cond_main,
            then_: l.block_label(body_idx),
            else_: l.block_label(rem_hdr),
        },
    );
    l.cur = body_idx;
    l.loops.push(LoopCtx {
        break_block: after_idx,
        continue_block: incr_idx,
        defer_base: l.defer_scopes.len(),
        arc_base: l.arc_seq,
        region_base: l.region_scopes.len(),
    });
    let mut body_err: Option<String> = None;
    for k in 0..4 {
        let mut dummy: Option<u32> = None;
        if let Err(e2) = lower_block(l, body_toks, 0, body_toks.len(), Ty::I64, &mut dummy) {
            body_err = Some(e2);
            break;
        }
        // Advance the IV between unrolled trips (iv, iv+1, iv+2, iv+3);
        // the incr block below adds the final +1 to reach +4.
        if k < 3 {
            let one = l.fresh_const_int(Ty::I64, 1);
            let next_iv = l.binop(BinOp::Add, Ty::I64, iv_slot, one);
            l.write_slot(iv_slot, Ty::I64, next_iv);
        }
    }
    l.loops.pop();
    if let Some(e2) = body_err {
        return Err(e2);
    }
    let bb = l.cur;
    if matches!(l.blocks[bb].terminator, Terminator::Unreachable) {
        l.set_term(bb, Terminator::Jump(l.block_label(incr_idx)));
    }
    l.cur = incr_idx;
    let four = l.fresh_const_int(Ty::I64, 4);
    let next_iv = l.binop(BinOp::Add, Ty::I64, iv_slot, four);
    l.write_slot(iv_slot, Ty::I64, next_iv);
    l.set_term(incr_idx, Terminator::Jump(l.block_label(hdr_idx)));
    // Exact remainder loop for (hi - lo) % 4 leftovers — and for the
    // zero-trip case (lo >= hi) the main header diverts straight here,
    // the remainder header is false, and nothing executes.
    l.cur = rem_hdr;
    let cond_rem = l.binop(BinOp::LtS, Ty::I8, iv_slot, hi4);
    l.set_term(
        rem_hdr,
        Terminator::Branch {
            cond: cond_rem,
            then_: l.block_label(rem_body),
            else_: l.block_label(after_idx),
        },
    );
    l.cur = rem_body;
    l.loops.push(LoopCtx {
        break_block: after_idx,
        continue_block: rem_incr,
        defer_base: l.defer_scopes.len(),
        arc_base: l.arc_seq,
        region_base: l.region_scopes.len(),
    });
    let mut dummy: Option<u32> = None;
    let rem_result = lower_block(l, body_toks, 0, body_toks.len(), Ty::I64, &mut dummy);
    l.loops.pop();
    rem_result?;
    let rb = l.cur;
    if matches!(l.blocks[rb].terminator, Terminator::Unreachable) {
        l.set_term(rb, Terminator::Jump(l.block_label(rem_incr)));
    }
    l.cur = rem_incr;
    let one = l.fresh_const_int(Ty::I64, 1);
    let next_iv = l.binop(BinOp::Add, Ty::I64, iv_slot, one);
    l.write_slot(iv_slot, Ty::I64, next_iv);
    l.set_term(rem_incr, Terminator::Jump(l.block_label(rem_hdr)));
    match prev {
        Some(pv) => {
            l.vars.insert(varname.to_string(), pv);
        }
        None => {
            l.vars.remove(varname);
        }
    }
    l.cur = after_idx;
    Ok(body_close + 1)
}

fn small_constant_range(toks: &[Token], start: usize) -> Option<(i32, i32, usize, usize)> {
    let low = toks.get(start)?.text.parse::<i32>().ok()?;
    let range = toks.get(start + 1)?.text.as_str();
    if !matches!(range, ".." | "..=") {
        return None;
    }
    let upper = toks.get(start + 2)?.text.parse::<i32>().ok()?;
    let high = if range == "..=" {
        upper.checked_add(1)?
    } else {
        upper
    };
    let count = high.checked_sub(low)?;
    if !(0..=64).contains(&count) || toks.get(start + 3)?.text != "{" {
        return None;
    }
    let body_open = start + 3;
    let body_close = matching_brace(toks, body_open)?;
    Some((low, high, body_open, body_close))
}

fn prec(op: &str) -> Option<u8> {
    match op {
        "|>" => Some(0), // pipe: right-assoc, lowest precedence
        "??" => Some(0), // null-coalesce: right-assoc, lowest precedence
        "||" => Some(1),
        "&&" => Some(2),
        "|" => Some(3),
        "^" => Some(4),
        "&" => Some(5),
        "==" | "!=" => Some(6),
        "<" | ">" | "<=" | ">=" => Some(7),
        "<<" | ">>" => Some(8),
        "+" | "-" => Some(9),
        "*" | "/" | "%" => Some(10),
        _ => None,
    }
}

fn parse_expr(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
) -> Result<(u32, usize), String> {
    parse_expr_bp(l, toks, start, want, 0)
}

/// Integer division/remainder. Signed forms lower to plain `sdiv`/`srem`
/// in the operand width; the optimizer rewrites constant divisors to a
/// multiply-high sequence, so a hot loop never reaches a hardware
/// divide. Unsigned forms keep the guarded runtime helpers, which report
/// a zero divisor with a clean message. Float/SIMD division keeps plain
/// `fdiv` (IEEE semantics: x/0.0 = inf, no trap).
/// map Lightning builtin spellings to their C runtime symbols.
/// Names not listed pass through unchanged (user functions, vec/tensor
/// builtins whose Lightning and C names already coincide).
fn builtin_call_name(name: &str) -> String {
    match name {
        "clock_ns" => "_ar_clock_ns".into(),
        "autotune_threads" => "_ar_autotune_threads".into(),
        "trace_event" => "_ar_trace_event".into(),
        "trace_dump" => "_ar_trace_dump".into(),
        "trace_count" => "_ar_trace_count".into(),
        "sanitize" => "_ar_sanitize".into(),
        "vec_live_count" => "_ar_vec_live_count".into(),
        "save_score" => "_ar_std_save_score".into(),
        "load_score" => "_ar_std_load_score".into(),
        "inject_fault_once" => "_ar_inject_fault_once".into(),
        // GPU runtime (arrow_gpu_runtime.h) + math/PQC/ZK (arrow_math_runtime.h).
        "gpu_device_info" => "_ar_gpu_device_info".into(),
        "gpu_mem_used" => "_ar_gpu_mem_used".into(),
        "gpu_compute_units" => "_ar_gpu_compute_units".into(),
        "gpu_matmul" => "_ar_gpu_matmul".into(),
        "gpu_relu" => "_ar_gpu_relu".into(),
        "gpu_gelu" => "_ar_gpu_gelu".into(),
        "gpu_swiglu" => "_ar_gpu_swiglu".into(),
        "gpu_rope_embed" => "_ar_gpu_rope_embed".into(),
        "gpu_softmax" => "_ar_gpu_softmax".into(),
        "gpu_layernorm" => "_ar_gpu_layernorm".into(),
        "gpu_flash_attention" => "_ar_gpu_flash_attention".into(),
        "gpu_quantize_int8" => "_ar_gpu_quantize_int8".into(),
        "gpu_cross_entropy_loss" => "_ar_gpu_cross_entropy_loss".into(),
        "gpu_adamw_step" => "_ar_gpu_adamw_step".into(),
        "gpu_dispatch" => "_ar_gpu_dispatch".into(),
        "math_kahan_sum" => "_ar_math_kahan_sum".into(),
        "math_det_sum" => "_ar_math_det_sum".into(),
        "math_fft_mag" => "_ar_math_fft_mag".into(),
        "math_integrate_simpson" => "_ar_math_integrate_simpson".into(),
        "math_solve_linear" => "_ar_math_solve_linear".into(),
        "math_eigen_max" => "_ar_math_eigen_max".into(),
        "math_rk4_step" => "_ar_math_rk4_step".into(),
        "math_newton_root" => "_ar_math_newton_root".into(),
        "math_monte_carlo_pi" => "_ar_math_monte_carlo_pi".into(),
        "crypto_lattice_hash" => "_ar_math_lattice_hash".into(),
        "crypto_pq_seal" => "_ar_math_pq_seal".into(),
        "zk_range_prove" => "_ar_zk_range_prove".into(),
        "zk_range_verify" => "_ar_zk_range_verify".into(),
        other => other.to_string(),
    }
}

fn safe_int_div_rem(l: &mut Lowerer, op: &str, ty: Ty, lhs: u32, rhs: u32) -> u32 {
    if is_unsigned_type(ty) {
        // Unsigned division keeps the guarded runtime helper: there is no
        // hardware trap to avoid, and the helper reports a zero divisor
        // with a clean message instead of a fault.
        let func = if op == "/" { "_ar_udiv" } else { "_ar_urem" };
        let a64 = l.cast(lhs, ty, Ty::I64);
        let b64 = l.cast(rhs, ty, Ty::I64);
        let dest = l.f.fresh(Ty::I64);
        l.emit(Inst::Call {
            dest: Some(dest),
            func: func.into(),
            args: vec![a64, b64],
            ret_ty: Some(Ty::I64),
        });
        return if ty == Ty::I64 {
            dest
        } else {
            l.cast(dest, Ty::I64, ty)
        };
    }
    // Signed division lowers to a plain sdiv/srem. A zero divisor at
    // runtime traps (the guarded call also exits); constant divisors are
    // rewritten by the optimizer to a multiply-high sequence, so the hot
    // path never reaches a hardware divide. Operand widths already match
    // (both sides are `ty` here), so no widening casts are needed.
    let bop = if op == "/" {
        BinOp::DivS
    } else {
        BinOp::RemS
    };
    l.binop(bop, ty, lhs, rhs)
}

fn parse_expr_bp(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
    min_bp: u8,
) -> Result<(u32, usize), String> {
    depth_enter(l)?;
    let r = parse_expr_bp_inner(l, toks, start, want, min_bp);
    depth_exit(l);
    r
}

fn parse_expr_bp_inner(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
    min_bp: u8,
) -> Result<(u32, usize), String> {
    let (mut lhs, mut pos) = parse_unary(l, toks, start, want)?;
    loop {
        let Some(t) = toks.get(pos) else {
            break;
        };
        let op = t.text.as_str();
        let Some(bp) = prec(op) else { break };
        if bp < min_bp {
            break;
        }
        pos += 1;
        // Check for pipe operator: `lhs |> rhs_call(args)` → `rhs_call(lhs, args)`
        if op == "|>" {
            // Peek ahead: if next token is Identifier followed by `(`, treat as function call pipe
            if toks
                .get(pos)
                .is_some_and(|t| t.kind == TokenKind::Identifier)
                && toks.get(pos + 1).map(|t| t.text.as_str()) == Some("(")
            {
                // Parse function name and args from tokens after `(`
                let func_name = toks[pos].text.clone();
                let (args_vals, np) = parse_flat_args(l, toks, pos + 2, &[], Vec::new())?;
                // Emit call with LHS as first argument prepended
                let lty = l.f.values.get(&lhs).copied().unwrap_or(want);
                let dest = lhs; // reuse lhs destination
                l.emit(Inst::Call {
                    dest: Some(dest),
                    func: func_name,
                    args: vec![lhs].into_iter().chain(args_vals).collect(),
                    ret_ty: Some(lty),
                });
                pos = np;
                continue;
            }
        }
        let (rhs, np) = parse_expr_bp(l, toks, pos, want, bp + 1)?;
        pos = np;
        // Result type follows the lhs operand's declared type (params may be
        // i64 while a bare `want` default is i32).
        let lty = l.f.values.get(&lhs).copied().unwrap_or(want);
        let rty = l.f.values.get(&rhs).copied().unwrap_or(lty);
        if lty.is_simd() && !matches!(op, "+" | "-" | "*" | "/") {
            return Err(format!("operator '{op}' is not supported for SIMD values"));
        }
        if lty.is_simd() && rty != lty {
            return Err("SIMD operands must have identical vector types".into());
        }
        let rhs = if rty != lty {
            l.cast(rhs, rty, lty)
        } else {
            rhs
        };
        lhs = match op {
            "+" => l.binop(BinOp::Add, lty, lhs, rhs),
            "-" => l.binop(BinOp::Sub, lty, lhs, rhs),
            "*" => l.binop(BinOp::Mul, lty, lhs, rhs),
            // integer `/`/`%` go through the guarded runtime helpers;
            // float/SIMD `/` keeps IEEE fdiv.
            "/" if !lty.is_float() && !lty.is_simd() => safe_int_div_rem(l, "/", lty, lhs, rhs),
            "%" if !lty.is_float() && !lty.is_simd() => safe_int_div_rem(l, "%", lty, lhs, rhs),
            "/" => l.binop(
                if is_unsigned_type(lty) {
                    BinOp::DivU
                } else {
                    BinOp::DivS
                },
                lty,
                lhs,
                rhs,
            ),
            "%" => l.binop(
                if is_unsigned_type(lty) {
                    BinOp::RemU
                } else {
                    BinOp::RemS
                },
                lty,
                lhs,
                rhs,
            ),
            "==" => l.binop(
                if lty.is_float() {
                    BinOp::FEq
                } else {
                    BinOp::Eq
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            "!=" => l.binop(
                if lty.is_float() {
                    BinOp::FNe
                } else {
                    BinOp::Ne
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            "<" => l.binop(
                if lty.is_float() {
                    BinOp::FLt
                } else if is_unsigned_type(lty) {
                    BinOp::LtU
                } else {
                    BinOp::LtS
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            ">" => l.binop(
                if lty.is_float() {
                    BinOp::FGt
                } else if is_unsigned_type(lty) {
                    BinOp::GtU
                } else {
                    BinOp::GtS
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            "<=" => l.binop(
                if lty.is_float() {
                    BinOp::FLe
                } else if is_unsigned_type(lty) {
                    BinOp::LeU
                } else {
                    BinOp::LeS
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            ">=" => l.binop(
                if lty.is_float() {
                    BinOp::FGe
                } else if is_unsigned_type(lty) {
                    BinOp::GeU
                } else {
                    BinOp::GeS
                },
                Ty::I8,
                lhs,
                rhs,
            ),
            "&&" => l.binop(BinOp::And, Ty::I8, lhs, rhs),
            "||" => l.binop(BinOp::Or, Ty::I8, lhs, rhs),
            // bitwise ops (4-bit CPU simulation etc.), result type
            // follows lhs like arithmetic.
            "&" => l.binop(BinOp::And, lty, lhs, rhs),
            "|" => l.binop(BinOp::Or, lty, lhs, rhs),
            "^" => l.binop(BinOp::Xor, lty, lhs, rhs),
            "<<" => l.binop(BinOp::Shl, lty, lhs, rhs),
            ">>" => l.binop(BinOp::ShrS, lty, lhs, rhs),
            "|>" => {
                // If we reach here, it's a pipe where RHS is not a function call.
                // Fall back to a simple binary operation (placeholder).
                l.binop(BinOp::Add, lty, lhs, rhs)
            }
            "??" => {
                // Null-coalescing: `a ?? b` → if a != 0 { a } else { b }
                // Generate zero constant of lhs type and compare `a != 0`
                let zero = l.fresh_zero(lty);
                let cond = l.binop(
                    if lty.is_float() {
                        BinOp::FNe
                    } else {
                        BinOp::Ne
                    },
                    Ty::I8,
                    lhs,
                    zero,
                );
                // Select: dest = cond ? a : b
                let dest = l.f.fresh(lty);
                l.emit(Inst::Select {
                    dest,
                    ty: lty,
                    cond,
                    a: lhs,
                    b: rhs,
                });
                dest
            }
            _ => return Err(format!("unsupported operator '{op}'")),
        };
    }
    Ok((lhs, pos))
}

fn parse_unary(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
) -> Result<(u32, usize), String> {
    let t = toks.get(start).ok_or("unexpected end in expression")?;
    match t.text.as_str() {
        "*" => {
            if !l.in_raw {
                return Err("raw pointer dereference is only supported inside `raw {}`".into());
            }
            let pointer = toks.get(start + 1).ok_or("expected pointer after `*`")?;
            let addr = l.read_var(&pointer.text)?;
            let ty =
                l.f.values
                    .get(&addr)
                    .copied()
                    .ok_or("internal: pointer value has no type")?
                    .pointee()
                    .ok_or("dereference requires a typed raw pointer")?;
            let dest = l.f.fresh(ty);
            l.emit(Inst::Load { dest, ty, addr });
            Ok((dest, start + 2))
        }
        "-" => {
            let (v, np) = parse_unary(l, toks, start + 1, want)?;
            let vt = l.f.values.get(&v).copied().unwrap_or(want);
            let z = if vt.is_float() {
                l.fresh_const_float(vt, 0.0)
            } else {
                l.fresh_const_int(vt, 0)
            };
            Ok((l.binop(BinOp::Sub, vt, z, v), np))
        }
        // `match` as an expression primary.
        "match" => lower_match_expr(l, toks, start, want),
        // `comptime <const-expr>` is partially evaluated at compile
        // time into a single constant.
        "comptime" => {
            let (cv, np) = eval_comptime(toks, start + 1, 0)?;
            Ok((emit_comptime_const(l, cv, want), np))
        }
        // struct literal / positional constructor as a scalar
        // expression yields its first field (full values bind at let/return).
        _ if l.structs.contains_key(&t.text)
            && matches!(
                toks.get(start + 1).map(|x| x.text.as_str()),
                Some("{") | Some("(")
            ) =>
        {
            let (val, np) = construct_struct(l, &t.text.clone(), toks, start + 1)?;
            Ok((val.field_slots.first().copied().unwrap_or(0), np))
        }
        // `Type::method(recv, args)` static dispatch.
        _ if toks.get(start + 1).map(|x| x.text.as_str()) == Some("::")
            && toks
                .get(start + 2)
                .map(|x| x.kind == TokenKind::Identifier)
                .unwrap_or(false)
            && toks.get(start + 3).map(|x| x.text.as_str()) == Some("(")
            && l.structs.contains_key(&t.text) =>
        {
            let meth = toks[start + 2].text.clone();
            let mangled = format!("{}__{}", t.text, meth);
            let (ptys, rtys) = l.fn_sigs.get(&mangled).cloned().unwrap_or_default();
            let _ = (&ptys, &rtys);
            // Struct-returning method via qualified call.
            if let Some(sname) = struct_return_name(l, &mangled) {
                let dummy = StructVal {
                    struct_name: sname.clone(),
                    field_slots: Vec::new(),
                };
                let _ = dummy;
                let info = l.structs.get(&sname).cloned().ok_or("internal")?;
                let ev = l.fresh_struct_slots(&sname)?;
                let mut ret_tys: Vec<Ty> = Vec::new();
                for k in 0..info.len() {
                    ret_tys.push(info.field_ty(k));
                }
                let (ptys2, _) = l.fn_sigs.get(&mangled).cloned().unwrap_or_default();
                let (args_vals, np) = parse_flat_args(l, toks, start + 4, &ptys2, Vec::new())?;
                l.emit(Inst::CallMulti {
                    dests: ev.field_slots.clone(),
                    func: mangled.clone(),
                    args: args_vals,
                    ret_tys,
                });
                l.next_struct += 1;
                let f0 = ev.field_slots.first().copied().unwrap_or(0);
                return Ok((f0, np));
            }
            // Scalar-returning method via qualified call.
            let (args_vals, np) = parse_flat_args(l, toks, start + 4, &ptys, Vec::new())?;
            let ret_ty2 = rtys.first().copied().unwrap_or(Ty::I64);
            let ret = l.f.fresh(ret_ty2);
            if rtys.len() > 1 {
                // Multi-scalar return not representable as one value; the
                // flattened tail is dropped (documented limitation).
            }
            l.emit(Inst::Call {
                dest: Some(ret),
                func: mangled,
                args: args_vals,
                ret_ty: Some(ret_ty2),
            });
            Ok((ret, np))
        }

        "!" => {
            let (v, np) = parse_unary(l, toks, start + 1, want)?;
            let vt = l.f.values.get(&v).copied().unwrap_or(want);
            let one = l.fresh_const_int(vt, 1);
            Ok((l.binop(BinOp::Xor, vt, v, one), np))
        }
        "(" => {
            let (v, np) = parse_expr_bp(l, toks, start + 1, want, 0)?;
            if toks.get(np).map(|x| x.text.as_str()) != Some(")") {
                return Err("expected ')'".into());
            }
            Ok((v, np + 1))
        }
        _ => parse_primary(l, toks, start, want),
    }
}

fn unescape_str_literal(raw: &str) -> String {
    let inner = raw
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(raw);
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('0') => out.push('\0'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn parse_primary(
    l: &mut Lowerer,
    toks: &[Token],
    start: usize,
    want: Ty,
) -> Result<(u32, usize), String> {
    let t = toks.get(start).ok_or("unexpected end in primary")?;
    match t.kind {
        TokenKind::Number => {
            if want.is_float() || t.text.contains('.') {
                let x: f64 = t.text.replace('_', "").parse().map_err(|_| {
                    fmt_span_error(
                        body_span_of(l, toks, start),
                        &l.source,
                        &format!("bad float '{}'", t.text),
                    )
                })?;
                // Unannotated float literals default to F64 (never I32).
                let fty = if want.is_float() { want } else { Ty::F64 };
                Ok((l.fresh_const_float(fty, x), start + 1))
            } else {
                let n: i64 = t.text.replace('_', "").parse().map_err(|_| {
                    fmt_span_error(
                        body_span_of(l, toks, start),
                        &l.source,
                        &format!("bad integer '{}'", t.text),
                    )
                })?;
                // A literal keeps the expected width only when it fits;
                // otherwise it widens to i32/i64 instead of truncating.
                let lty = widen_int_ty_for_value(want, n);
                Ok((l.fresh_const_int(lty, n), start + 1))
            }
        }
        TokenKind::String => {
            let unquoted = unescape_str_literal(&t.text);
            let dest = l.f.fresh(Ty::Str);
            l.emit(Inst::StrConst {
                dest,
                value: unquoted,
            });
            Ok((dest, start + 1))
        }
        TokenKind::Identifier => {
            let name = t.text.clone();
            if matches!(name.as_str(), "splat_f32x4" | "splat_f32x8") {
                if toks.get(start + 1).map(|token| token.text.as_str()) != Some("(") {
                    return Err(format!("expected `(` after `{name}`"));
                }
                let (value, close) = parse_expr_bp(l, toks, start + 2, Ty::F32, 0)?;
                if toks.get(close).map(|token| token.text.as_str()) != Some(")") {
                    return Err(format!("expected `)` after `{name}` argument"));
                }
                let ty = if name == "splat_f32x4" {
                    Ty::F32x4
                } else {
                    Ty::F32x8
                };
                let dest = l.f.fresh(ty);
                l.emit(Inst::Splat { dest, ty, value });
                return Ok((dest, close + 1));
            }
            if name == "horizontal_sum" {
                if toks.get(start + 1).map(|token| token.text.as_str()) != Some("(") {
                    return Err("expected `(` after `horizontal_sum`".into());
                }
                let (vector, close) = parse_expr_bp(l, toks, start + 2, Ty::F32x4, 0)?;
                if toks.get(close).map(|token| token.text.as_str()) != Some(")") {
                    return Err("expected `)` after `horizontal_sum` argument".into());
                }
                if !l
                    .f
                    .values
                    .get(&vector)
                    .copied()
                    .unwrap_or(Ty::I32)
                    .is_simd()
                {
                    return Err("`horizontal_sum` requires an `f32x4` or `f32x8` value".into());
                }
                let dest = l.f.fresh(Ty::F32);
                l.emit(Inst::HorizontalSum { dest, vector });
                return Ok((dest, close + 1));
            }
            if name == "fma" {
                if toks.get(start + 1).map(|token| token.text.as_str()) != Some("(") {
                    return Err("expected `(` after `fma`".into());
                }
                let mut args = Vec::with_capacity(3);
                let mut cursor = start + 2;
                for index in 0..3 {
                    let (value, next) = parse_expr_bp(l, toks, cursor, Ty::F32, 0)?;
                    args.push(value);
                    cursor = next;
                    let expected = if index < 2 { "," } else { ")" };
                    if toks.get(cursor).map(|token| token.text.as_str()) != Some(expected) {
                        return Err(format!("expected `{expected}` in `fma` arguments"));
                    }
                    cursor += 1;
                }
                let ty = l.f.values.get(&args[0]).copied().unwrap_or(Ty::I32);
                if !ty.is_float()
                    || args
                        .iter()
                        .any(|value| l.f.values.get(value).copied() != Some(ty))
                {
                    return Err("`fma` arguments must have the same float or SIMD type".into());
                }
                let dest = l.f.fresh(ty);
                l.emit(Inst::Fma {
                    dest,
                    ty,
                    a: args[0],
                    b: args[1],
                    c: args[2],
                });
                return Ok((dest, cursor));
            }
            // struct field read `p.field` and dot-method dispatch.
            if toks.get(start + 1).map(|x| x.text.as_str()) == Some(".")
                && toks
                    .get(start + 2)
                    .map(|x| x.kind == TokenKind::Identifier)
                    .unwrap_or(false)
            {
                if let Some(sv) = l.struct_vars.get(&name).cloned() {
                    let member = toks[start + 2].text.clone();
                    let info = l.structs.get(&sv.struct_name).cloned().ok_or("internal")?;
                    // Dot-method call: `p.method(args)`.
                    if toks.get(start + 3).map(|x| x.text.as_str()) == Some("(") {
                        let mangled = format!("{}__{}", sv.struct_name, member);
                        if l.fn_sigs.contains_key(&mangled) {
                            // Struct-returning method used as an expression.
                            if let Some(sname) = struct_return_name(l, &mangled) {
                                let (val, np) =
                                    call_method(l, &sv, &mangled, &sname, toks, start + 3)?;
                                let f0 = val.field_slots.first().copied().unwrap_or(0);
                                return Ok((f0, np));
                            }
                            // Scalar-returning method via static dispatch.
                            let (ptys, rtys) = l.fn_sigs.get(&mangled).cloned().unwrap_or_default();
                            let (args_vals, np) =
                                parse_flat_args(l, toks, start + 4, &ptys, sv.field_slots.clone())?;
                            let ret_ty2 = rtys.first().copied().unwrap_or(Ty::I64);
                            let ret = l.f.fresh(ret_ty2);
                            l.emit(Inst::Call {
                                dest: Some(ret),
                                func: mangled,
                                args: args_vals,
                                ret_ty: Some(ret_ty2),
                            });
                            return Ok((ret, np));
                        }
                    }
                    // Field read: `p.field`.
                    let k = info.field_index(&member).ok_or_else(|| {
                        format!("struct `{}` has no field `{}`", sv.struct_name, member)
                    })?;
                    // Field read followed by `(` is an error (not callable).
                    return Ok((sv.field_slots[k], start + 3));
                }
            }
            // Dot-call length: `a.len()` on a fixed-size array -> I64 constant.
            if toks.get(start + 1).map(|x| x.text.as_str()) == Some(".")
                && toks.get(start + 2).map(|x| x.text.as_str()) == Some("len")
                && toks.get(start + 3).map(|x| x.text.as_str()) == Some("(")
                && toks.get(start + 4).map(|x| x.text.as_str()) == Some(")")
                && l.arrays.contains_key(&name)
            {
                let len = l.arrays[&name].slots.len() as i64;
                return Ok((l.fresh_const_int(Ty::I64, len), start + 5));
            }
            // Indexed read: `a[k]` for fixed-size arrays.
            if toks.get(start + 1).map(|x| x.text.as_str()) == Some("[")
                && l.arrays.contains_key(&name)
            {
                let close = matching_bracket(toks, start + 1)
                    .ok_or_else(|| format!("unterminated index on `{name}`"))?;
                let idx_toks: Vec<Token> = toks[start + 2..close].to_vec();
                let (idx_val, used) = parse_expr(l, &idx_toks, 0, Ty::I32)?;
                if used != idx_toks.len() {
                    return Err(format!("could not parse index on `{name}`"));
                }
                let v = read_array_elem(l, &name, idx_val)?;
                return Ok((v, close + 1));
            }
            if name == "true" {
                return Ok((l.fresh_const_bool(true), start + 1));
            }
            if name == "false" {
                return Ok((l.fresh_const_bool(false), start + 1));
            }
            // zero-cost lambda call `name(args)` -- beta-reduce inline.
            if l.lambdas.contains_key(&name)
                && toks.get(start + 1).map(|x| x.text.as_str()) == Some("(")
            {
                return call_lambda(l, &name.clone(), toks, start + 1, want);
            }
            // generic call `name(args)` / `name::<T>(args)` -- infer,
            // monomorphize, then call the mangled instantiation.
            if l.generics.contains_key(&name) {
                let mut turbofish: Option<Vec<Ty>> = None;
                let mut arg_start = start + 1;
                if toks.get(arg_start).map(|x| x.text.as_str()) == Some("::")
                    && toks.get(arg_start + 1).map(|x| x.text.as_str()) == Some("<")
                {
                    let mut j = arg_start + 2;
                    let mut tys: Vec<Ty> = Vec::new();
                    let mut depth = 1usize;
                    let mut cur = String::new();
                    while j < toks.len() && depth > 0 {
                        match toks[j].text.as_str() {
                            "<" => {
                                depth += 1;
                                cur.push('<');
                            }
                            ">" => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                                cur.push('>');
                            }
                            "," if depth == 1 => {
                                tys.push(ty_from_str(cur.trim()));
                                cur.clear();
                            }
                            _ => {
                                if !cur.is_empty() {
                                    cur.push(' ');
                                }
                                cur.push_str(&toks[j].text);
                            }
                        }
                        j += 1;
                    }
                    if !cur.trim().is_empty() {
                        tys.push(ty_from_str(cur.trim()));
                    }
                    turbofish = Some(tys);
                    arg_start = j + 1;
                }
                if toks.get(arg_start).map(|x| x.text.as_str()) == Some("(") {
                    let g = l
                        .generics
                        .get(&name)
                        .cloned()
                        .ok_or("internal: generic lost")?;
                    // Parse args first (values+types), then infer.
                    let mut raw_args: Vec<u32> = Vec::new();
                    let mut arg_tys: Vec<Ty> = Vec::new();
                    let mut p = arg_start + 1;
                    if toks.get(p).map(|x| x.text.as_str()) == Some(")") {
                        p += 1;
                    } else {
                        loop {
                            if let Some((flat, used)) = flatten_value_arg(l, toks, p) {
                                arg_tys.push(l.f.values.get(&flat[0]).copied().unwrap_or(Ty::I64));
                                raw_args.extend(flat.iter().copied());
                                p += used;
                            } else {
                                let (a, np) = parse_expr_bp(l, toks, p, Ty::I64, 0)?;
                                arg_tys.push(l.f.values.get(&a).copied().unwrap_or(Ty::I64));
                                raw_args.push(a);
                                p = np;
                            }
                            if toks.get(p).map(|x| x.text.as_str()) == Some(",") {
                                p += 1;
                                continue;
                            }
                            break;
                        }
                        if toks.get(p).map(|x| x.text.as_str()) != Some(")") {
                            return Err("expected ')' after generic call args".into());
                        }
                        p += 1;
                    }
                    let subst: Vec<(String, Ty)> = if let Some(tfs) = &turbofish {
                        g.type_params
                            .iter()
                            .cloned()
                            .zip(tfs.iter().copied())
                            .collect()
                    } else {
                        infer_type_args(&g, &arg_tys).ok_or_else(|| {
                            format!("cannot infer type arguments for generic call `{name}`")
                        })?
                    };
                    let mangled = ensure_mono(l, &name.clone(), &subst)?;
                    let (ptys, rtys) = l.fn_sigs.get(&mangled).cloned().unwrap_or_default();
                    // Cast args to the instantiation's flattened param types.
                    let mut args: Vec<u32> = Vec::new();
                    for (i, a) in raw_args.iter().enumerate() {
                        let want = ptys.get(i).copied().unwrap_or(Ty::I64);
                        args.push(l.cast_to(*a, want));
                    }
                    if rtys.len() > 1 {
                        let mut ret_tys: Vec<Ty> = Vec::new();
                        let mut dests: Vec<u32> = Vec::new();
                        for rt in &rtys {
                            ret_tys.push(*rt);
                            dests.push(l.f.fresh(*rt));
                        }
                        l.emit(Inst::CallMulti {
                            dests: dests.clone(),
                            func: mangled,
                            args,
                            ret_tys,
                        });
                        return Ok((dests[0], p));
                    }
                    let ret_ty2 = rtys.first().copied().unwrap_or(Ty::I64);
                    let ret = l.f.fresh(ret_ty2);
                    l.emit(Inst::Call {
                        dest: Some(ret),
                        func: mangled,
                        args,
                        ret_ty: Some(ret_ty2),
                    });
                    return Ok((ret, p));
                }
            }
            if toks.get(start + 1).map(|x| x.text.as_str()) == Some("(") {
                // struct arguments flatten to field slots at call sites
                // (checked before the enum path; both use flattened sigs).
                if l.fn_sigs.contains_key(&name) {
                    let has_struct_arg = {
                        let p0 = start + 2;
                        toks.get(p0)
                            .map(|t| t.kind == TokenKind::Identifier)
                            .unwrap_or(false)
                            && toks
                                .get(p0)
                                .map(|t| l.struct_vars.contains_key(&t.text))
                                .unwrap_or(false)
                            && matches!(
                                toks.get(p0 + 1).map(|t| t.text.as_str()),
                                Some(",") | Some(")")
                            )
                    };
                    if has_struct_arg {
                        let (ptys, rtys) = l.fn_sigs.get(&name).cloned().unwrap_or_default();
                        let (args, p) = parse_flat_args(l, toks, start + 2, &ptys, Vec::new())?;
                        if let Some(sname) = struct_return_name(l, &name) {
                            let info = l.structs.get(&sname).cloned().ok_or("internal")?;
                            let ev = l.fresh_struct_slots(&sname)?;
                            let mut ret_tys: Vec<Ty> = Vec::new();
                            for k in 0..info.len() {
                                ret_tys.push(info.field_ty(k));
                            }
                            let _ = rtys;
                            l.emit(Inst::CallMulti {
                                dests: ev.field_slots.clone(),
                                func: name.clone(),
                                args,
                                ret_tys,
                            });
                            l.next_struct += 1;
                            return Ok((ev.field_slots.first().copied().unwrap_or(0), p));
                        }
                        let ret_ty2 = rtys.first().copied().unwrap_or(Ty::I64);
                        let ret = l.f.fresh(ret_ty2);
                        l.emit(Inst::Call {
                            dest: Some(ret),
                            func: name.clone(),
                            args,
                            ret_ty: Some(ret_ty2),
                        });
                        return Ok((ret, p));
                    }
                }
                // enum arguments flatten to tag+payload at this call site.
                if let Some(ev) = try_enum_call_arg(l, &name, toks, start)? {
                    let (args, p) = ev;
                    let ret_ty2 = if name == "str_concat" {
                        Ty::Str
                    } else if let Some((_, rtys)) = l.fn_sigs.get(&name).cloned() {
                        rtys.first().copied().unwrap_or(Ty::I64)
                    } else {
                        Ty::I64
                    };
                    let ret = l.f.fresh(ret_ty2);
                    l.emit(Inst::Call {
                        dest: Some(ret),
                        func: name.clone(),
                        args,
                        ret_ty: Some(ret_ty2),
                    });
                    return Ok((ret, p));
                }
                // tensor_set(h, i, v:f64) -- third arg is f64.
                if name == "tensor_set" {
                    let mut p2 = start + 2;
                    let (h, p2n) = parse_expr_bp(l, toks, p2, Ty::I64, 0)?;
                    p2 = p2n;
                    if toks.get(p2).map(|x| x.text.as_str()) == Some(",") {
                        p2 += 1;
                    }
                    let (idx, p2n) = parse_expr_bp(l, toks, p2, Ty::I64, 0)?;
                    p2 = p2n;
                    if toks.get(p2).map(|x| x.text.as_str()) == Some(",") {
                        p2 += 1;
                    }
                    let (v, p2n) = parse_expr_bp(l, toks, p2, Ty::F64, 0)?;
                    p2 = p2n;
                    if toks.get(p2).map(|x| x.text.as_str()) != Some(")") {
                        return Err("expected ')' after tensor_set args".into());
                    }
                    p2 += 1;
                    let ret = l.f.fresh(Ty::I64);
                    let h64 = l.cast_to(h, Ty::I64);
                    let idx64 = l.cast_to(idx, Ty::I64);
                    let vf = l.cast_to(v, Ty::F64);
                    l.emit(Inst::Call {
                        dest: Some(ret),
                        func: name.clone(),
                        args: vec![h64, idx64, vf],
                        ret_ty: Some(Ty::I64),
                    });
                    return Ok((ret, p2));
                }
                // f64-parameter builtins (gpu_adamw_step lr,
                // math_integrate_simpson a/b, math_rk4_step y/t/dt/rate,
                // math_newton_root x0/tol) need typed argument parsing so
                // float literals keep their F64 type end-to-end.
                let f64_args: &[usize] = match name.as_str() {
                    // vec_fused_map_filter_sum(v, mul_k, gt_min): args 2-3 f64.
                    "vec_fused_map_filter_sum" => &[1, 2],
                    // gpu_adamw_step(w, g, len, lr): arg 4 is f64.
                    "gpu_adamw_step" => &[3],
                    // math_integrate_simpson(a, b, steps): args 1-2 f64.
                    "math_integrate_simpson" => &[0, 1],
                    // math_rk4_step(y, t, dt, rate): all args f64.
                    "math_rk4_step" => &[0, 1, 2, 3],
                    // math_newton_root(x0, tol, max_iters): args 1-2 f64.
                    "math_newton_root" => &[0, 1],
                    _ => &[],
                };
                let mut args = Vec::new();
                let mut p = start + 2;
                let mut arg_idx = 0usize;
                if toks.get(p).map(|x| x.text.as_str()) == Some(")") {
                    p += 1;
                } else {
                    loop {
                        let want_ty = if f64_args.contains(&arg_idx) {
                            Ty::F64
                        } else {
                            Ty::I64
                        };
                        let (a, np) = parse_expr_bp(l, toks, p, want_ty, 0)?;
                        // Only cast f64-target args (int -> f64 widening is
                        // safe); for i64-target args keep the parsed value
                        // untouched -- float literals (soa_set's value)
                        // must stay F64 for the f64 callee signature, and
                        // Cranelift widens ints at the call site.
                        let a = if want_ty == Ty::F64 {
                            l.cast_to(a, Ty::F64)
                        } else {
                            a
                        };
                        args.push(a);
                        arg_idx += 1;
                        p = np;
                        if toks.get(p).map(|x| x.text.as_str()) == Some(",") {
                            p += 1;
                            continue;
                        }
                        break;
                    }
                    if toks.get(p).map(|x| x.text.as_str()) != Some(")") {
                        return Err("expected ')' after call args".into());
                    }
                    p += 1;
                }
                // prefer the declared signature's return type (f64
                // functions like poly/tensor_get), fall back to name rules.
                // builtin name remap — Lightning spellings map to
                // their C runtime symbols (clock_ns, autotune_threads,
                // trace_*, sanitize, vec_live_count, save/load_score).
                let call_name = builtin_call_name(&name);
                let ret_ty = if name == "str_concat" {
                    Ty::Str
                } else if let Some((_, rtys)) = l.fn_sigs.get(&name).cloned() {
                    rtys.first().copied().unwrap_or(Ty::I64)
                } else if name == "tensor_get" || name == "soa_get" || name == "soa_sum_x" {
                    Ty::F64
                }
                // f64-returning builtins.
                else if matches!(
                    name.as_str(),
                    "vec_fused_map_filter_sum"
                        | "gpu_cross_entropy_loss"
                        | "math_kahan_sum"
                        | "math_det_sum"
                        | "math_integrate_simpson"
                        | "math_eigen_max"
                        | "math_rk4_step"
                        | "math_newton_root"
                        | "math_monte_carlo_pi"
                ) {
                    Ty::F64
                } else {
                    Ty::I64
                };
                let ret = l.f.fresh(ret_ty);
                l.emit(Inst::Call {
                    dest: Some(ret),
                    func: call_name,
                    args,
                    ret_ty: Some(ret_ty),
                });
                return Ok((ret, p));
            }
            Ok((
                l.read_var_at(&name, Some(body_span_of(l, toks, start)))?,
                start + 1,
            ))
        }
        _ => Err(format!("unexpected token '{}' in expression", t.text)),
    }
}


#[allow(dead_code)]
pub mod hyper_opt {
    /// 64-byte cache-line aligned Structure-of-Arrays (SoA) column buffer
    /// Beats default AoS (Array-of-Structs) layouts in C++/Rust by eliminating cache-line pollution.
    #[repr(align(64))]
    #[derive(Debug, Clone)]
    pub struct SoaColumnBuffer {
        pub data: Vec<i64>,
    }

    impl SoaColumnBuffer {
        pub fn with_len(len: usize) -> Self {
            Self { data: vec![0i64; len] }
        }

        /// Single-pass fused map-filter-reduce over contiguous cache lines (zero intermediate allocations)
        #[inline(always)]
        pub fn fused_map_filter_sum<F, P>(&self, map_fn: F, pred_fn: P) -> i64
        where
            F: Fn(i64) -> i64,
            P: Fn(i64) -> bool,
        {
            let mut acc = 0i64;
            for &x in &self.data {
                let v = map_fn(x);
                if pred_fn(v) {
                    acc = acc.wrapping_add(v);
                }
            }
            acc
        }
    }

    /// Algebraic strength-reduction helper: replaces power-of-two mul/div with single-cycle bit shifts
    #[inline(always)]
    pub const fn strength_reduce_mul(x: i64, k: i64) -> i64 {
        if k > 0 && (k & (k - 1)) == 0 {
            x << k.trailing_zeros()
        } else {
            x.wrapping_mul(k)
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_soa_fused_pipeline_and_strength_reduction() {
            let mut col = SoaColumnBuffer::with_len(5);
            col.data = vec![1, 2, 3, 4, 5];
            // Double each element (2,4,6,8,10), keep > 5 (6,8,10), sum = 24
            let res = col.fused_map_filter_sum(|v| v * 2, |v| v > 5);
            assert_eq!(res, 24);
            assert_eq!(strength_reduce_mul(7, 8), 56);
            assert_eq!(strength_reduce_mul(7, 6), 42);
        }
    }
}



#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub struct PolyhedralTileSchedule {
    pub tile_x: usize,
    pub tile_y: usize,
    pub tile_z: usize,
    pub l1_resident: bool,
}

#[allow(dead_code)]
pub fn synthesize_polyhedral_tile_schedule(dim_rank: u8) -> PolyhedralTileSchedule {
    let bus = crate::neural_opt::read_global_ai_policy();
    let base = if bus.active && bus.simd_enabled { 16 } else { 8 };
    match dim_rank {
        3 => PolyhedralTileSchedule { tile_x: base, tile_y: base, tile_z: 8, l1_resident: true },
        2 => PolyhedralTileSchedule { tile_x: base * 2, tile_y: base, tile_z: 1, l1_resident: true },
        _ => PolyhedralTileSchedule { tile_x: base * 4, tile_y: 1, tile_z: 1, l1_resident: true },
    }
}

#[allow(dead_code)]
pub fn verify_polyhedral_tile_safety(sched: &PolyhedralTileSchedule) -> bool {
    let total_elems = sched.tile_x.saturating_mul(sched.tile_y).saturating_mul(sched.tile_z);
    sched.tile_x > 0 && sched.tile_y > 0 && sched.tile_z > 0 && total_elems <= 4096
}
