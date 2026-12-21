//! multi-target emitters -- Arrow IR -> synthesizable Verilog and
//! WebAssembly text (WAT).
//!
//! Verilog: each Arrow function becomes a Verilog `function` (combinational
//! semantics; branches mirror the IR block graph; calls become function
//! calls; `println!` becomes `$display`). The entry `main` is additionally
//! wrapped in a clocked `top` module. Float/string/runtime-builtin values
//! have no RTL mapping and emit as documented zero placeholders.
//!
//! WAT: each function becomes a WAT `(func ...)`; SSA values are locals;
//! user calls resolve by name, runtime helpers are imports. SIMD
//! instructions degrade to scalar lane approximations (documented).

use crate::ir::{BinOp, Const, Function as IrFunction, Inst, Module as IrModule, Terminator, Ty};
use std::collections::{BTreeMap, HashMap, HashSet};

fn ty_bits(t: Ty) -> u32 {
    match t {
        Ty::I1 | Ty::I8 => 8,
        Ty::I32 => 32,
        Ty::F32 => 32,
        Ty::F32x4 => 128,
        Ty::F32x8 => 256,
        _ => 64,
    }
}

fn vlog_ty(t: Ty) -> String {
    format!("[{}:0]", ty_bits(t).saturating_sub(1))
}

fn func_ret_tys(f: &IrFunction) -> Vec<Ty> {
    let mut v = Vec::new();
    if let Some(r) = f.ret_ty {
        v.push(r);
    }
    v.extend(f.ret_tys.iter().copied());
    v
}

fn vlog_const(c: &Const, ty: Ty) -> String {
    match c {
        Const::Int(n) => format!("64'sd{}", n),
        Const::Float(f) => {
            let _ = ty;
            format!("64'h{:016x}", f.to_bits())
        }
        Const::Bool(b) => {
            if *b {
                "64'd1".into()
            } else {
                "64'd0".into()
            }
        }
    }
}

fn vlog_binop(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::DivS | BinOp::DivU => "/",
        BinOp::RemS | BinOp::RemU => "%",
        BinOp::And => "&",
        BinOp::Or => "|",
        BinOp::Xor => "^",
        BinOp::Shl => "<<",
        BinOp::ShrS => ">>>",
        BinOp::ShrU => ">>",
        BinOp::Eq | BinOp::FEq => "==",
        BinOp::Ne | BinOp::FNe => "!=",
        BinOp::LtS | BinOp::LtU | BinOp::FLt => "<",
        BinOp::LeS | BinOp::LeU | BinOp::FLe => "<=",
        BinOp::GtS | BinOp::GtU | BinOp::FGt => ">",
        BinOp::GeS | BinOp::GeU | BinOp::FGe => ">=",
    }
}

struct VlogCtx {
    func_names: HashSet<String>,
    warnings: Vec<String>,
}

impl VlogCtx {
    fn warn(&mut self, msg: String) {
        if !self.warnings.contains(&msg) {
            self.warnings.push(msg);
        }
    }

    fn emit_block(
        &mut self,
        f: &IrFunction,
        label: &str,
        depth: usize,
        visited: &mut HashSet<String>,
    ) -> Vec<String> {
        if depth > 64 {
            self.warn(
                "verilog: block nesting limit reached; remaining blocks emitted as comments".into(),
            );
            return vec![format!(" // [truncated at block {label}]")];
        }
        let Some(block) = f.blocks.iter().find(|b| b.label == label) else {
            return Vec::new();
        };
        if !visited.insert(label.to_string()) {
            return vec![format!(" // loop back-edge to {label} elided")];
        }
        let mut out: Vec<String> = Vec::new();
        for inst in &block.insts {
            out.extend(self.emit_inst(inst));
        }
        match &block.terminator {
            Terminator::Ret(v) => {
                match v {
                    Some(id) => out.push(format!(" result = v{id};")),
                    None => out.push(" result = 64'd0;".into()),
                }
                out.push(" return;".into());
            }
            Terminator::RetMulti(vs) => {
                for (i, id) in vs.iter().enumerate() {
                    out.push(format!(" result_{i} = v{id};"));
                }
                out.push(format!(" result = v{};", vs.first().copied().unwrap_or(0)));
                out.push(" return;".into());
            }
            Terminator::Jump(t) => {
                out.extend(self.emit_block(f, t, depth + 1, visited));
            }
            Terminator::Branch { cond, then_, else_ } => {
                out.push(format!(" if (v{cond} != 64'd0) begin"));
                let mut v_then = visited.clone();
                out.extend(self.emit_block_indented(f, then_, depth + 1, &mut v_then, 8));
                out.push(" end else begin".into());
                let mut v_else = visited.clone();
                out.extend(self.emit_block_indented(f, else_, depth + 1, &mut v_else, 8));
                out.push(" end".into());
                for x in v_then.into_iter().chain(v_else) {
                    visited.insert(x);
                }
            }
            Terminator::Unreachable => {
                out.push(" // unreachable block".into());
            }
        }
        out
    }

    fn emit_block_indented(
        &mut self,
        f: &IrFunction,
        label: &str,
        depth: usize,
        visited: &mut HashSet<String>,
        indent: usize,
    ) -> Vec<String> {
        let lines = self.emit_block(f, label, depth, visited);
        let pad = " ".repeat(indent);
        lines
            .into_iter()
            .map(|l| {
                if l.trim().is_empty() {
                    l
                } else {
                    format!("{pad}{}", l.trim_start())
                }
            })
            .collect()
    }

    fn emit_inst(&mut self, inst: &Inst) -> Vec<String> {
        match inst {
            Inst::Const { dest, ty, value } => {
                vec![format!(" v{dest} = {};", vlog_const(value, *ty))]
            }
            Inst::BinOp {
                dest, op, lhs, rhs, ..
            } => {
                vec![format!(" v{dest} = v{lhs} {} v{rhs};", vlog_binop(*op))]
            }
            Inst::Cast { dest, value, .. } => vec![format!(" v{dest} = v{value};")],
            Inst::Bitcast { dest, value, .. } => vec![format!(" v{dest} = v{value};")],
            Inst::Select {
                dest, cond, a, b, ..
            } => {
                vec![format!(" v{dest} = (v{cond} != 64'd0) ? v{a} : v{b};")]
            }
            Inst::Load { dest, addr, .. } => {
                self.warn("verilog: raw memory load has no RTL mapping; emitted as 0".into());
                vec![format!(
                    " v{dest} = 64'd0; // load from v{addr} not synthesized"
                )]
            }
            Inst::Store { addr, value, .. } => {
                self.warn(
                    "verilog: raw memory store has no RTL mapping; emitted as comment".into(),
                );
                vec![format!(" // store v{value} -> v{addr} not synthesized")]
            }
            Inst::Call {
                dest, func, args, ..
            } => {
                let arglist = args
                    .iter()
                    .map(|a| format!("v{a}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                if self.func_names.contains(func.as_str()) {
                    match dest {
                        Some(d) => vec![format!(" v{d} = {func}({arglist});")],
                        None => vec![format!(" {func}({arglist});")],
                    }
                } else {
                    self.warn(format!(
                        "verilog: runtime builtin `{func}` is not synthesizable; emitted as 0"
                    ));
                    match dest {
                        Some(d) => {
                            vec![format!(" v{d} = 64'd0; // builtin {func} not synthesized")]
                        }
                        None => vec![format!(" // builtin {func}({arglist}) not synthesized")],
                    }
                }
            }
            Inst::CallMulti {
                dests, func, args, ..
            } => {
                let arglist = args
                    .iter()
                    .map(|a| format!("v{a}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                if self.func_names.contains(func.as_str()) {
                    let mut lines = vec![format!(" {func}({arglist});")];
                    if let Some((first, rest)) = dests.split_first() {
                        lines.push(format!(" v{first} = result;"));
                        for (k, d) in rest.iter().enumerate() {
                            lines.push(format!(" v{d} = result_{};", k + 1));
                        }
                    }
                    lines
                } else {
                    self.warn(format!("verilog: runtime builtin `{func}` (multi) is not synthesizable; emitted as 0"));
                    dests
                        .iter()
                        .map(|d| format!(" v{d} = 64'd0; // builtin {func} not synthesized"))
                        .collect()
                }
            }
            Inst::Print { value } => vec![format!(" $display(\"%0d\", v{value});")],
            Inst::Splat { dest, value, .. } => vec![format!(" v{dest} = v{value};")],
            Inst::Fma { dest, a, b, c, .. } => vec![format!(" v{dest} = (v{a} * v{b}) + v{c};")],
            Inst::HorizontalSum { dest, vector } => {
                self.warn("verilog: horizontal-sum has no RTL mapping; lane 0 used".into());
                vec![format!(" v{dest} = v{vector};")]
            }
            Inst::StrConst { dest, value } => {
                vec![format!(
                    " v{dest} = 64'd0; // string literal not synthesized /* \"{}\" */",
                    value.escape_debug()
                )]
            }
            Inst::Copy { dest, value, .. } => vec![format!(" v{dest} = v{value};")],
            Inst::MulHi { dest, lhs, rhs, .. } => {
                vec![format!(" v{dest} = v{lhs} * v{rhs}; // high half")]
            }
        }
    }
}

pub fn emit_verilog(module: &IrModule) -> String {
    let func_names: HashSet<String> = module.functions.iter().map(|f| f.name.clone()).collect();
    let mut ctx = VlogCtx {
        func_names,
        warnings: Vec::new(),
    };
    let mut out = String::new();
    out.push_str("// Generated by `lightning emit-verilog`.\n");
    out.push_str("// Each Arrow function becomes a combinational Verilog function;\n");
    out.push_str("// `main` is wrapped in a clocked top module. Float/string/runtime\n");
    out.push_str("// builtin values emit as documented zero placeholders.\n");
    out.push_str("`timescale 1ns/1ps\n\n");
    let mut main_func: Option<&IrFunction> = None;
    for f in &module.functions {
        if f.name == "main" {
            main_func = Some(f);
            continue;
        }
        out.push_str(&emit_vlog_function_named(&mut ctx, f, &f.name));
        out.push('\n');
    }
    if let Some(mf) = main_func {
        out.push_str(&emit_vlog_function_named(&mut ctx, mf, "arrow_main"));
        out.push('\n');
        out.push_str(
            "module top (input wire clk, input wire rst, output reg [63:0] result);\n\
 \x20 initial result = 64'd0;\n\
 \x20 always @(posedge clk) begin\n\
 \x20 if (!rst) result <= arrow_main();\n\
 \x20 end\n\
 endmodule\n",
        );
    }
    if !ctx.warnings.is_empty() {
        out.push_str("\n// Emission notes:\n");
        for w in &ctx.warnings {
            out.push_str(&format!("// {w}\n"));
        }
    }
    out
}

fn emit_vlog_function_named(ctx: &mut VlogCtx, f: &IrFunction, vname: &str) -> String {
    let ret_tys = func_ret_tys(f);
    let mut s = String::new();
    s.push_str(&format!("function [63:0] {vname};\n"));
    for (i, (n, ty)) in f.params.iter().enumerate() {
        s.push_str(&format!(
            " input {} {}_arg{i}; // {}\n",
            vlog_ty(*ty),
            f.name,
            n
        ));
    }
    let mut values: Vec<(u32, Ty)> = f.values.iter().map(|(k, v)| (*k, *v)).collect();
    values.sort_by_key(|(k, _)| *k);
    for (id, ty) in &values {
        s.push_str(&format!(" reg {} v{id};\n", vlog_ty(*ty)));
    }
    s.push_str(" reg [63:0] result;\n");
    for k in 0..ret_tys.len().saturating_sub(1) {
        s.push_str(&format!(" reg [63:0] result_{};\n", k + 1));
    }
    s.push_str(" begin\n");
    for (i, vid) in f.param_vals.iter().enumerate() {
        s.push_str(&format!(" v{vid} = {}_arg{i};\n", f.name));
    }
    let mut visited = HashSet::new();
    let lines = ctx.emit_block(f, "entry", 0, &mut visited);
    for l in lines {
        s.push_str(&l);
        s.push('\n');
    }
    for b in &f.blocks {
        if !visited.contains(&b.label) {
            s.push_str(&format!(" // unreached block {} elided\n", b.label));
        }
    }
    s.push_str(" end\nendfunction\n");
    s
}

// WAT emission

fn wat_ty(t: Ty) -> &'static str {
    match t {
        Ty::I8 | Ty::I1 | Ty::I32 => "i32",
        Ty::F32 => "f32",
        Ty::F64 => "f64",
        Ty::F32x4 | Ty::F32x8 => "v128",
        Ty::Int { bits, .. } if bits <= 32 => "i32",
        _ => "i64",
    }
}

fn wat_is_float(t: Ty) -> bool {
    matches!(t, Ty::F32 | Ty::F64)
}

fn sanitize_wat(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '+' | '*') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if out.is_empty() {
        out.push('_');
    }
    if out
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
    {
        out.insert(0, '_');
    }
    out
}

fn stable_str_hash(s: &str) -> i64 {
    let mut h: i64 = 0;
    for b in s.bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as i64);
    }
    h
}

fn cast_instr(from: &str, to: &str, from_f: bool, _to_f: bool) -> Option<String> {
    if from == to {
        return None;
    }
    Some(match (from, to) {
        ("i32", "i64") => "i64.extend_i32_s".into(),
        ("i64", "i32") => "i32.wrap_i64".into(),
        ("f32", "f64") => "f64.promote_f32".into(),
        ("f64", "f32") => "f32.demote_f64".into(),
        ("i64", "f64") if !from_f => "f64.convert_i64_s".into(),
        ("i32", "f64") if !from_f => "f64.convert_i32_s".into(),
        ("i64", "f32") if !from_f => "f32.convert_i32_s".into(),
        ("i32", "f32") if !from_f => "f32.convert_i32_s".into(),
        ("f64", "i64") => "i64.trunc_f64_s".into(),
        ("f64", "i32") => "i32.trunc_f64_s".into(),
        ("f32", "i64") => "i64.trunc_f32_s".into(),
        ("f32", "i32") => "i32.trunc_f32_s".into(),
        _ => format!(";; cast {from}->{to} elided"),
    })
}

fn bitcast_instr(from: &str, to: &str) -> Option<String> {
    if from == to {
        return None;
    }
    Some(match (from, to) {
        ("i64", "f64") => "f64.reinterpret_i64".into(),
        ("f64", "i64") => "i64.reinterpret_f64".into(),
        ("i32", "f32") => "f32.reinterpret_i32".into(),
        ("f32", "i32") => "i32.reinterpret_f32".into(),
        ("i32", "i64") => "i64.extend_i32_s".into(),
        ("i64", "i32") => "i32.wrap_i64".into(),
        ("f32", "f64") => "f64.promote_f32".into(),
        ("f64", "f32") => "f32.demote_f64".into(),
        _ => format!(";; bitcast {from}->{to} elided"),
    })
}

struct WatCtx {
    func_names: HashSet<String>,
}

impl WatCtx {
    fn callee_name(&self, func: &str) -> String {
        if self.func_names.contains(func) {
            sanitize_wat(func)
        } else {
            format!("__import_{}", sanitize_wat(func))
        }
    }

    fn val_name(&self, f: &IrFunction, id: u32) -> String {
        if let Some(i) = f.param_vals.iter().position(|v| *v == id) {
            format!("$p{i}_{}", sanitize_wat(&f.params[i].0))
        } else {
            format!("$v{id}")
        }
    }

    fn push_val(&self, f: &IrFunction, id: u32) -> String {
        format!("local.get {}", self.val_name(f, id))
    }

    fn emit_function(&mut self, f: &IrFunction) -> String {
        let params: Vec<String> = f
            .params
            .iter()
            .enumerate()
            .map(|(i, (n, ty))| format!("(param $p{i}_{} {})", sanitize_wat(n), wat_ty(*ty)))
            .collect();
        let ret_tys = func_ret_tys(f);
        let results: Vec<String> = ret_tys
            .iter()
            .map(|t| format!("(result {})", wat_ty(*t)))
            .collect();
        let param_set: HashSet<u32> = f.param_vals.iter().copied().collect();
        let mut locals: Vec<String> = Vec::new();
        let mut values: Vec<(u32, Ty)> = f.values.iter().map(|(k, v)| (*k, *v)).collect();
        values.sort_by_key(|(k, _)| *k);
        for (id, ty) in &values {
            if !param_set.contains(id) {
                locals.push(format!("(local $v{id} {})", wat_ty(*ty)));
            }
        }
        let mut s = format!(
            " (func ${} {} {}",
            sanitize_wat(&f.name),
            params.join(" "),
            results.join(" ")
        );
        if !locals.is_empty() {
            s.push(' ');
            s.push_str(&locals.join(" "));
        }
        s.push('\n');
        let mut visited: HashSet<String> = HashSet::new();
        s.push_str(&self.emit_block(f, "entry", &mut visited, 0));
        s.push_str(" )\n");
        s
    }

    fn emit_block(
        &mut self,
        f: &IrFunction,
        label: &str,
        visited: &mut HashSet<String>,
        depth: usize,
    ) -> String {
        if depth > 200 {
            return " unreachable\n".into();
        }
        let Some(block) = f.blocks.iter().find(|b| b.label == label) else {
            return String::new();
        };
        if !visited.insert(label.to_string()) {
            return format!(" ;; loop back-edge to {label}\n");
        }
        let mut out = String::new();
        for inst in &block.insts {
            out.push_str(&self.emit_inst(f, inst));
        }
        match &block.terminator {
            Terminator::Ret(v) => {
                if let Some(id) = v {
                    out.push_str(&format!(" {}\n", self.push_val(f, *id)));
                }
                if !func_ret_tys(f).is_empty() {
                    out.push_str(" return\n");
                }
            }
            Terminator::RetMulti(vs) => {
                for id in vs {
                    out.push_str(&format!(" {}\n", self.push_val(f, *id)));
                }
                out.push_str(" return\n");
            }
            Terminator::Jump(t) => {
                out.push_str(&self.emit_block(f, t, visited, depth + 1));
            }
            Terminator::Branch { cond, then_, else_ } => {
                out.push_str(&format!(" {}\n", self.push_val(f, *cond)));
                out.push_str(" (if (then\n");
                out.push_str(&self.emit_block(f, then_, visited, depth + 1));
                out.push_str(" ) (else\n");
                out.push_str(&self.emit_block(f, else_, visited, depth + 1));
                out.push_str(" ))\n");
            }
            Terminator::Unreachable => {
                out.push_str(" unreachable\n");
            }
        }
        out
    }

    fn emit_inst(&mut self, f: &IrFunction, inst: &Inst) -> String {
        let mut out = String::new();
        let ty_of = |id: u32| f.values.get(&id).copied().unwrap_or(Ty::I64);
        match inst {
            Inst::Const { dest, ty, value } => {
                let c = match value {
                    Const::Int(n) => match ty {
                        Ty::F32 => format!("f32.const {}", *n as f32),
                        Ty::F64 => format!("f64.const {}", *n as f64),
                        _ if wat_ty(*ty) == "i32" => format!("i32.const {}", *n as i32),
                        _ => format!("i64.const {}", n),
                    },
                    Const::Float(x) => match ty {
                        Ty::F32 => format!("f32.const {}", *x as f32),
                        _ => format!("f64.const {}", x),
                    },
                    Const::Bool(b) => format!("i32.const {}", *b as i32),
                };
                out.push_str(&format!(" {c}\n local.set {}\n", self.val_name(f, *dest)));
            }
            Inst::BinOp {
                dest,
                op,
                ty,
                lhs,
                rhs,
            } => {
                let is_f = wat_is_float(*ty);
                // WAT comparisons take the *operand* prefix (i64.lt_s),
                // arithmetic likewise; only the result width differs.
                let lhs_ty = f.values.get(lhs).copied().unwrap_or(*ty);
                let pfx = if is_f {
                    if *ty == Ty::F32 { "f32" } else { "f64" }
                } else if wat_ty(lhs_ty) == "i32" && wat_ty(*ty) == "i32" {
                    "i32"
                } else {
                    "i64"
                };
                let opname = match op {
                    BinOp::Add => "add",
                    BinOp::Sub => "sub",
                    BinOp::Mul => "mul",
                    BinOp::DivS => {
                        if is_f {
                            "div"
                        } else {
                            "div_s"
                        }
                    }
                    BinOp::DivU => {
                        if is_f {
                            "div"
                        } else {
                            "div_u"
                        }
                    }
                    BinOp::RemS => "rem_s",
                    BinOp::RemU => "rem_u",
                    BinOp::And => "and",
                    BinOp::Or => "or",
                    BinOp::Xor => "xor",
                    BinOp::Shl => "shl",
                    BinOp::ShrS => "shr_s",
                    BinOp::ShrU => "shr_u",
                    BinOp::Eq | BinOp::FEq => "eq",
                    BinOp::Ne | BinOp::FNe => "ne",
                    BinOp::LtS => {
                        if is_f {
                            "lt"
                        } else {
                            "lt_s"
                        }
                    }
                    BinOp::LtU => {
                        if is_f {
                            "lt"
                        } else {
                            "lt_u"
                        }
                    }
                    BinOp::LeS => {
                        if is_f {
                            "le"
                        } else {
                            "le_s"
                        }
                    }
                    BinOp::LeU => {
                        if is_f {
                            "le"
                        } else {
                            "le_u"
                        }
                    }
                    BinOp::GtS => {
                        if is_f {
                            "gt"
                        } else {
                            "gt_s"
                        }
                    }
                    BinOp::GtU => {
                        if is_f {
                            "gt"
                        } else {
                            "gt_u"
                        }
                    }
                    BinOp::GeS => {
                        if is_f {
                            "ge"
                        } else {
                            "ge_s"
                        }
                    }
                    BinOp::GeU => {
                        if is_f {
                            "ge"
                        } else {
                            "ge_u"
                        }
                    }
                    BinOp::FLt => "lt",
                    BinOp::FLe => "le",
                    BinOp::FGt => "gt",
                    BinOp::FGe => "ge",
                };
                out.push_str(&format!(
                    " {}\n {}\n {}.{}\n local.set {}\n",
                    self.push_val(f, *lhs),
                    self.push_val(f, *rhs),
                    pfx,
                    opname,
                    self.val_name(f, *dest)
                ));
            }
            Inst::Cast {
                dest,
                ty,
                from_ty,
                value,
            } => {
                let conv = cast_instr(
                    wat_ty(*from_ty),
                    wat_ty(*ty),
                    wat_is_float(*from_ty),
                    wat_is_float(*ty),
                );
                out.push_str(&format!(" {}\n", self.push_val(f, *value)));
                if let Some(c) = conv {
                    out.push_str(&format!(" {c}\n"));
                }
                out.push_str(&format!(" local.set {}\n", self.val_name(f, *dest)));
            }
            Inst::Bitcast {
                dest,
                ty,
                from_ty,
                value,
            } => {
                let conv = bitcast_instr(wat_ty(*from_ty), wat_ty(*ty));
                out.push_str(&format!(" {}\n", self.push_val(f, *value)));
                if let Some(c) = conv {
                    out.push_str(&format!(" {c}\n"));
                }
                out.push_str(&format!(" local.set {}\n", self.val_name(f, *dest)));
            }
            Inst::Select {
                dest, cond, a, b, ..
            } => {
                out.push_str(&format!(
                    " {}\n {}\n {}\n select\n local.set {}\n",
                    self.push_val(f, *a),
                    self.push_val(f, *b),
                    self.push_val(f, *cond),
                    self.val_name(f, *dest)
                ));
            }
            Inst::Load { dest, ty, addr } => {
                let opname = match ty {
                    Ty::F32 => "f32.load",
                    Ty::F64 => "f64.load",
                    Ty::I8 => "i32.load8_s",
                    Ty::I32 => "i32.load",
                    _ => "i64.load",
                };
                out.push_str(&format!(
                    " {}\n {opname}\n local.set {}\n",
                    self.push_val(f, *addr),
                    self.val_name(f, *dest)
                ));
            }
            Inst::Store { ty, addr, value } => {
                let opname = match ty {
                    Ty::F32 => "f32.store",
                    Ty::F64 => "f64.store",
                    Ty::I8 => "i32.store8",
                    Ty::I32 => "i32.store",
                    _ => "i64.store",
                };
                out.push_str(&format!(
                    " {}\n {}\n {opname}\n",
                    self.push_val(f, *addr),
                    self.push_val(f, *value)
                ));
            }
            Inst::Call {
                dest, func, args, ..
            } => {
                let callee = self.callee_name(func);
                for a in args {
                    out.push_str(&format!(" {}\n", self.push_val(f, *a)));
                }
                out.push_str(&format!(" call ${callee}\n"));
                if let Some(d) = dest {
                    out.push_str(&format!(" local.set {}\n", self.val_name(f, *d)));
                }
            }
            Inst::CallMulti {
                dests, func, args, ..
            } => {
                let callee = self.callee_name(func);
                for a in args {
                    out.push_str(&format!(" {}\n", self.push_val(f, *a)));
                }
                out.push_str(&format!(" call ${callee}\n"));
                for d in dests.iter().rev() {
                    out.push_str(&format!(" local.set {}\n", self.val_name(f, *d)));
                }
            }
            Inst::Print { value } => {
                let helper = match ty_of(*value) {
                    Ty::F32 | Ty::F64 => "__print_f64",
                    Ty::Str => "__print_str",
                    _ => "__print_i64",
                };
                out.push_str(&format!(" {}\n call ${helper}\n", self.push_val(f, *value)));
            }
            Inst::Splat { dest, value, .. } => {
                out.push_str(&format!(
                    " {}\n local.set {}\n ;; splat scalar fallback\n",
                    self.push_val(f, *value),
                    self.val_name(f, *dest)
                ));
            }
            Inst::Fma { dest, a, b, c, .. } => {
                out.push_str(&format!(
                    " {}\n {}\n f64.mul\n {}\n f64.add\n local.set {}\n",
                    self.push_val(f, *a),
                    self.push_val(f, *b),
                    self.push_val(f, *c),
                    self.val_name(f, *dest)
                ));
            }
            Inst::HorizontalSum { dest, vector } => {
                out.push_str(&format!(
                    " {}\n local.set {}\n ;; horizontal sum scalar fallback\n",
                    self.push_val(f, *vector),
                    self.val_name(f, *dest)
                ));
            }
            Inst::StrConst { dest, value } => {
                out.push_str(&format!(
                    " i64.const {}\n local.set {}\n ;; string not materialized in WAT subset\n",
                    stable_str_hash(value),
                    self.val_name(f, *dest)
                ));
            }
            Inst::Copy { dest, value, .. } => {
                out.push_str(&format!(
                    " {}\n local.set {}\n",
                    self.push_val(f, *value),
                    self.val_name(f, *dest)
                ));
            }
            Inst::MulHi { dest, lhs, rhs, .. } => {
                out.push_str(&format!(
                    " {}\n {}\n i64.mul\n local.set {}\n ;; high half approximated\n",
                    self.push_val(f, *lhs),
                    self.push_val(f, *rhs),
                    self.val_name(f, *dest)
                ));
            }
        }
        out
    }
}

pub fn emit_wat(module: &IrModule) -> String {
    let func_names: HashSet<String> = module.functions.iter().map(|f| f.name.clone()).collect();
    let mut ctx = WatCtx {
        func_names: func_names.clone(),
    };
    let mut out = String::new();
    out.push_str(";; Generated by `arrow emit-wat`.\n");
    out.push_str("(module\n");
    out.push_str(" (memory (export \"memory\") 1)\n");
    out.push_str(" (func $__print_i64 (import \"arrow\" \"print_i64\") (param i64))\n");
    out.push_str(" (func $__print_f64 (import \"arrow\" \"print_f64\") (param f64))\n");
    out.push_str(" (func $__print_str (import \"arrow\" \"print_str\") (param i64))\n");
    let mut imports: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for f in &module.functions {
        for b in &f.blocks {
            for inst in &b.insts {
                if let Inst::Call { func, .. } | Inst::CallMulti { func, .. } = inst {
                    if !func_names.contains(func) && seen.insert(func.clone()) {
                        imports.push(func.clone());
                    }
                }
            }
        }
    }
    let _ = BTreeMap::<&str, &IrFunction>::new();
    let _ = HashMap::<String, String>::new();
    for imp in &imports {
        // Documented subset: runtime helpers import with an i64 triple
        // signature (vec/string/tensor handles are i64 IDs).
        out.push_str(&format!(
            " (func $__import_{} (import \"arrow\" \"{}\") (param i64 i64 i64) (result i64))\n",
            sanitize_wat(imp),
            imp
        ));
    }
    for f in &module.functions {
        out.push_str(&ctx.emit_function(f));
    }
    if module.functions.iter().any(|f| f.name == "main") {
        out.push_str(" (export \"_start\" (func $main))\n");
    }
    out.push_str(")\n");
    out
}
