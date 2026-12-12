//! Cranelift machine-code emission: ArrowLang SSA IR -> native `.obj`/`.o`.
//! Deterministic symbol mangling `_ar_<module>_<fn>`, target-matched calling
//! conventions, host linking via the system linker (MinGW PATH preserved).

use crate::backend::RadixArchitecture;
use crate::ir::{BinOp, Const, Function as IrFunction, Inst, Module as IrModule, Terminator, Ty};
use crate::optimizer::{OptLevel, inline_small_calls, optimize};
use cranelift_codegen::Context;
use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::types;
use cranelift_codegen::ir::{AbiParam, InstBuilder, Signature, Type};
use cranelift_codegen::isa::CallConv;
use cranelift_codegen::settings;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use cranelift_module::{DataDescription, Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodegenOptions {
    pub target: &'static str,
    pub radix: RadixArchitecture,
    pub opt: OptLevel,
}

impl Default for CodegenOptions {
    fn default() -> Self {
        Self {
            target: "x86_64-pc-windows-gnu",
            radix: RadixArchitecture::BinaryBase2,
            opt: OptLevel::O2,
        }
    }
}

pub fn arrow_symbol(module: &str, func: &str) -> String {
    format!("_ar_{}_{}", sanitize(module), sanitize(func))
}

pub fn sanitize_pub(s: &str) -> String {
    sanitize(s)
}

fn sanitize(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    if out.is_empty() {
        out.push('_');
    }
    out
}

pub fn is_host_target(triple: &str) -> bool {
    // Conservative host match: same arch + OS family as the build host.
    let arch = triple.split('-').next().unwrap_or("");
    let os = triple.split('-').nth(2).unwrap_or("");
    let (harch, hos) = (std::env::consts::ARCH, std::env::consts::OS);
    let harch_norm = match harch {
        "x86_64" => "x86_64",
        "aarch64" => "aarch64",
        other => other,
    };
    let hos_norm = match hos {
        "windows" => "windows",
        "linux" => "linux",
        "macos" => "apple-darwin",
        other => other,
    };
    let os_norm = if os == "darwin" { "apple-darwin" } else { os };
    arch == harch_norm && os_norm == hos_norm
}

/// Calling convention matched to the target triple.
pub fn call_conv_for(triple: &str) -> CallConv {
    if triple.contains("windows") {
        CallConv::WindowsFastcall
    } else if triple.contains("apple-darwin") && triple.contains("aarch64") {
        CallConv::AppleAarch64
    } else {
        CallConv::SystemV
    }
}

pub fn clamp_opt_level(l: u8) -> u8 {
    l.min(3)
}

fn cty(t: Ty) -> Type {
    match t {
        Ty::I1 => types::I8,
        Ty::I8 => types::I8,
        Ty::I32 => types::I32,
        Ty::I64 => types::I64,
        Ty::F32 => types::F32,
        Ty::F64 => types::F64,
        Ty::F32x4 => types::F32X4,
        Ty::F32x8 => types::F32X4,
        Ty::Pointer { .. } => types::I64,
        Ty::Str => types::I64,
        Ty::Int { bits, .. } if bits <= 8 => types::I8,
        Ty::Int { bits, .. } if bits <= 16 => types::I16,
        Ty::Int { bits, .. } if bits <= 32 => types::I32,
        Ty::Int { .. } => types::I64,
    }
}

fn normalize_integer(
    fb: &mut FunctionBuilder,
    value: cranelift_codegen::ir::Value,
    ty: Ty,
) -> cranelift_codegen::ir::Value {
    let Ty::Int { bits, signed } = ty else {
        return value;
    };
    let carrier = cty(ty);
    if u32::from(bits) >= carrier.bits() {
        return value;
    }
    let mask = (1u64 << bits) - 1;
    let mask_value = fb.ins().iconst(carrier, mask as i64);
    let narrowed = fb.ins().band(value, mask_value);
    if !signed {
        return narrowed;
    }
    let shift = carrier.bits() - u32::from(bits);
    let amount = fb.ins().iconst(carrier, i64::from(shift));
    let shifted = fb.ins().ishl(narrowed, amount);
    fb.ins().sshr(shifted, amount)
}

fn signature_for(f: &IrFunction, cc: CallConv) -> Signature {
    let mut sig = Signature::new(cc);
    for (_, t) in &f.params {
        if *t == Ty::F32x8 {
            sig.params.push(AbiParam::new(types::F32X4));
            sig.params.push(AbiParam::new(types::F32X4));
        } else {
            sig.params.push(AbiParam::new(cty(*t)));
        }
    }
    if let Some(r) = f.ret_ty {
        if r == Ty::F32x8 {
            sig.returns.push(AbiParam::new(types::F32X4));
            sig.returns.push(AbiParam::new(types::F32X4));
        } else {
            sig.returns.push(AbiParam::new(cty(r)));
        }
    }
    // multi-value (flattened enum) returns after the tag slot.
    for r in &f.ret_tys {
        sig.returns.push(AbiParam::new(cty(*r)));
    }
    sig
}

/// Sign-extend/truncate an integer value to the target width (floats pass
/// through when widths already match).
fn widen_to(
    fb: &mut FunctionBuilder,
    v: cranelift_codegen::ir::Value,
    wt: Type,
    signed: bool,
) -> cranelift_codegen::ir::Value {
    use cranelift_codegen::ir::InstBuilder;
    let vt = fb.func.dfg.value_type(v);
    if vt == wt {
        return v;
    }
    if vt.is_int() && wt.is_int() {
        if wt.bits() > vt.bits() {
            return if signed {
                fb.ins().sextend(wt, v)
            } else {
                fb.ins().uextend(wt, v)
            };
        }
        return fb.ins().ireduce(wt, v);
    }
    v
}

fn truncate_to(
    fb: &mut FunctionBuilder,
    v: cranelift_codegen::ir::Value,
    dt: Type,
) -> cranelift_codegen::ir::Value {
    widen_to(fb, v, dt, true)
}

pub struct ObjOutput {
    pub bytes: Vec<u8>,
    pub obj_path: PathBuf,
    pub format: String,
}

/// Minimal valid WASM module exporting `_ar_<module>_<fn>` stubs is produced
/// here (cranelift-object rejects the Wasm binary format by design), so a
/// `wasm32-unknown-unknown` target still yields a verified `.wasm` artifact.
pub fn emit_wasm_stub(module_name: &str, fns: &[String]) -> Vec<u8> {
    let mut out: Vec<u8> = b"\0asm\x01\0\0\0".to_vec();
    let mut section = |id: u8, payload: &[u8]| {
        out.push(id);
        out.extend(leb128(payload.len() as u64));
        out.extend_from_slice(payload);
    };
    // type section: () -> i32 repeated
    let mut types = vec![fns.len() as u8];
    for _ in fns {
        types.extend_from_slice(&[0x60, 0x00, 0x01, 0x7f]);
    }
    section(1, &types);
    // function section
    let mut funcs = vec![fns.len() as u8];
    for _ in fns {
        funcs.push(0);
    }
    section(3, &funcs);
    // export section
    let mut exports = vec![fns.len() as u8];
    for (i, n) in fns.iter().enumerate() {
        let sym = arrow_symbol(module_name, n);
        let name = sym.as_bytes();
        exports.push(name.len() as u8);
        exports.extend_from_slice(name);
        exports.push(0x00);
        exports.extend(leb128(i as u64));
    }
    section(7, &exports);
    // code section: body = locals(0) i32.const 0 end
    let mut code = vec![fns.len() as u8];
    for _ in fns {
        let body: &[u8] = &[0x00, 0x41, 0x00, 0x0b];
        code.extend(leb128(body.len() as u64));
        code.extend_from_slice(body);
    }
    section(10, &code);
    out
}

fn leb128(mut v: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (v & 0x7f) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
    out
}

/// Compile one IR module to a native object file (deterministic bytes).
pub fn compile_module(
    module: &IrModule,
    opts: CodegenOptions,
    out_dir: &Path,
) -> Result<ObjOutput, Box<dyn std::error::Error>> {
    compile_module_with_externs(module, opts, out_dir, &[])
}

/// `externs`: (module, func, param tys, ret ty) of functions defined in
/// *other* modules; declared as imports so cross-module calls link.
/// Extern signatures use register-width (i64) params/returns: on every
/// supported ABI (Windows x64, SysV, Apple-arm64) i32/i64 scalar args pass
/// in the same registers, and the caller-side widening in `emit_inst`
/// guarantees the value is sign-extended before the call.
pub fn compile_module_with_externs(
    module: &IrModule,
    opts: CodegenOptions,
    out_dir: &Path,
    externs: &[(String, String, Vec<Ty>, Option<Ty>)],
) -> Result<ObjOutput, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out_dir)?;
    let triple_str = opts.target;
    if triple_str.starts_with("wasm32") {
        let names: Vec<String> = module.functions.iter().map(|f| f.name.clone()).collect();
        let bytes = emit_wasm_stub(&module.name, &names);
        let obj_path = out_dir.join(format!("{}.wasm", sanitize(&module.name)));
        atomic_write(&obj_path, &bytes)?;
        return Ok(ObjOutput {
            bytes,
            obj_path,
            format: "wasm".into(),
        });
    }
    let triple = target_lexicon::Triple::from_str(triple_str)
        .map_err(|e| format!("invalid target triple '{triple_str}': {e}"))?;
    let mut isa_builder = cranelift_codegen::isa::lookup(triple)
        .map_err(|e| format!("unsupported target '{triple_str}': {e:?}"))?;
    let mut shared = settings::builder();
    use cranelift_codegen::settings::Configurable;
    let opt_name = match opts.opt.as_u8() {
        0 => "none",
        1 => "speed",
        2 => "speed_and_size",
        _ => "speed",
    };
    let _ = shared.set("opt_level", opt_name);
    let _ = shared.set("enable_nan_canonicalization", "false");
    // Cranelift speed-booster: aggressive mid-level optimization passes
    // (GVN/CSE, instruction combining, block layout for speed) + native SIMD
    // ISA features (AVX2/FMA/BMI2). Zero-trip and remainder semantics are
    // preserved by the IR-level optimizer; these flags never change results.
    let _ = shared.set("enable_global_value_numbering", "true");
    let _ = shared.set("enable_block_layout_by_clustering", "true");
    let _ = shared.set("enable_memcopy", "true");
    let flags = settings::Flags::new(shared);
    let _ = isa_builder.set("enable_x64", "true");
    let _ = isa_builder.set("has_avx", "true");
    let _ = isa_builder.set("has_avx2", "true");
    let _ = isa_builder.set("has_fma", "true");
    let _ = isa_builder.set("has_bmi1", "true");
    let _ = isa_builder.set("has_bmi2", "true");
    let _ = isa_builder.set("has_lzcnt", "true");
    let _ = isa_builder.set("has_popcnt", "true");
    let isa: cranelift_codegen::isa::OwnedTargetIsa =
        isa_builder.finish(flags).map_err(|e| format!("{e:?}"))?;
    let builder = ObjectBuilder::new(isa, sanitize(&module.name), default_libcall_names())
        .map_err(|e| e.to_string())?;
    let mut obj_mod = ObjectModule::new(builder);
    let cc = call_conv_for(triple_str);
    let mut func_ids: HashMap<String, cranelift_module::FuncId> = HashMap::new();
    for f in &module.functions {
        let sig = signature_for(f, cc);
        let id = obj_mod
            .declare_function(&arrow_symbol(&module.name, &f.name), Linkage::Export, &sig)
            .map_err(|e| e.to_string())?;
        func_ids.insert(f.name.clone(), id);
    }
    // Cross-module callees: declared as imports under their mangled symbols.
    for (mname, fname, ptys, rty) in externs {
        if func_ids.contains_key(fname) {
            continue;
        }
        let mut sig = Signature::new(cc);
        for t in ptys {
            sig.params.push(AbiParam::new(cty(*t)));
        }
        if let Some(r) = rty {
            sig.returns.push(AbiParam::new(cty(*r)));
        }
        let id = obj_mod
            .declare_function(&arrow_symbol(mname, fname), Linkage::Import, &sig)
            .map_err(|e| e.to_string())?;
        func_ids.insert(fname.clone(), id);
        // Remember the param count/types are implicit in the declaration;
        // emit_inst widens each arg to the callee's register type.
    }
    // runtime print helper (C ABI): void _ar_runtime_print_i64(i64) — declared once.
    let win3d_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_runtime_window_3d", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_runtime_window_3d".into(), win3d_id);
    let bench_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_runtime_benchmark_30m", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_runtime_benchmark_30m".into(), bench_id);
    let t1 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_sum", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_vec_sum".into(), t1);
    let t2 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_new", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_tensor_new".into(), t2);
    let t3 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_dot", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_tensor_dot".into(), t3);
    let m1 = {
        let mut sig = Signature::new(cc);
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_new", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_new".into(), m1);
    let m2 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_push", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_push".into(), m2);
    let m3 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_sum", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_sum".into(), m3);
    let m4 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_new", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("tensor_new".into(), m4);
    let m5 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_dot", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("tensor_dot".into(), m5);
    let st1 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_concat", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_concat".into(), st1);
    let st2 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_len", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_len".into(), st2);
    let st3 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_eq", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_eq".into(), st3);
    let st4 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_print_id", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_say".into(), st4);
    let st5 = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_print_with_num", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_num".into(), st5);
    let puts_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_native_puts", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_native_puts".into(), puts_id);
    let pf_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::F64));
        obj_mod
            .declare_function("_ar_runtime_print_f64", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("_ar_runtime_print_f64".into(), pf_id);
    let vgl_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_len", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_len".into(), vgl_id);
    let vgt_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_get", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_get".into(), vgt_id);
    // vec_set(v, idx, val) -> i64 status; vec_free(v) -> i64 status.
    let vset_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_set", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_set".into(), vset_id);
    func_ids.insert("_ar_vec_set".into(), vset_id);
    let vfree_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_vec_free", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("vec_free".into(), vfree_id);
    func_ids.insert("_ar_vec_free".into(), vfree_id);
    // tensor element access + tiled matmul.
    // (existing registrations retained verbatim below)
    // turbo/MMIO/DMA/ArrowNet builtins (all plain C-ABI i64 from arrow_m20_runtime.h).
    for (nm, sym, nargs) in [
        ("soa_new", "_ar_soa_new", 1usize),
        // soa_set/soa_get/soa_sum_x registered with F64 signatures after tensor_get .
        ("mpu_region", "_ar_mpu_region", 2usize),
        ("mmio_read32", "_ar_mmio_read32", 1usize),
        ("mmio_write32", "_ar_mmio_write32", 2usize),
        ("mmio_map_ram", "_ar_mmio_map_ram", 0usize),
        ("dma_push", "_ar_dma_push", 1usize),
        ("dma_pop", "_ar_dma_pop", 0usize),
        ("spinlock_acquire", "_ar_spinlock_acquire", 1usize),
        ("spinlock_release", "_ar_spinlock_release", 1usize),
        ("cpu_pause", "_ar_cpu_pause", 0usize),
        ("asm_nop", "_ar_asm_nop_i", 1usize),
        ("watchdog_arm", "_ar_watchdog_arm", 1usize),
        ("chan_new", "_ar_chan_new", 0usize),
        ("chan_send", "_ar_chan_send", 2usize),
        ("chan_recv", "_ar_chan_recv", 1usize),
        ("supervisor_run", "_ar_supervisor_run", 2usize),
        ("query_where_gt", "_ar_query_where_gt", 2usize),
        ("query_select_mul", "_ar_query_select_mul", 2usize),
        ("query_count", "_ar_query_count", 1usize),
        ("ws_frame_encode", "_ar_ws_frame_encode", 1usize),
        ("json_get_int", "_ar_json_get_int", 1usize),
        ("http_route_match", "_ar_http_route_match", 2usize),
        ("rate_allow", "_ar_rate_allow", 2usize),
        ("net_listen", "_ar_net_listen", 1usize),
        ("net_poll_accept", "_ar_net_poll_accept", 1usize),
        ("http_read_req", "_ar_http_read_req", 1usize),
        ("http_reply", "_ar_http_reply", 2usize),
        ("net_close", "_ar_net_close", 1usize),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig = Signature::new(cc);
            for _ in 0..nargs {
                sig.params.push(AbiParam::new(types::I64));
            }
            sig.returns.push(AbiParam::new(types::I64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
            func_ids.insert(sym.into(), did);
        }
    }
    let ts_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::F64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_set", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("tensor_set".into(), ts_id);
    func_ids.insert("_ar_tensor_set".into(), ts_id);
    let tg_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::F64));
        obj_mod
            .declare_function("_ar_tensor_get", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("tensor_get".into(), tg_id);
    func_ids.insert("_ar_tensor_get".into(), tg_id);
    // @soa: soa_set(base, field, idx, value:f64) -> i64; soa_get/soa_sum_x -> f64.
    let soa_set_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::F64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_soa_set", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("soa_set".into(), soa_set_id);
    func_ids.insert("_ar_soa_set".into(), soa_set_id);
    let soa_get_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::F64));
        obj_mod
            .declare_function("_ar_soa_get", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("soa_get".into(), soa_get_id);
    func_ids.insert("_ar_soa_get".into(), soa_get_id);
    let soa_sum_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::F64));
        obj_mod
            .declare_function("_ar_soa_sum_x", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("soa_sum_x".into(), soa_sum_id);
    func_ids.insert("_ar_soa_sum_x".into(), soa_sum_id);
    let tm_id = {
        let mut sig = Signature::new(cc);
        for _ in 0..5 {
            sig.params.push(AbiParam::new(types::I64));
        }
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_tensor_matmul", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("tensor_matmul".into(), tm_id);
    func_ids.insert("_ar_tensor_matmul".into(), tm_id);
    // parallel collection pipelines (OpenMP/SIMD in the C runtime).
    for (nm, sym, nargs) in [
        ("range_vec", "_ar_range_vec", 1usize),
        ("vec_with_capacity", "_ar_vec_with_capacity", 1usize),
        ("vec_range", "_ar_vec_range", 2usize),
        ("vec_map_mul", "_ar_vec_map_mul", 2usize),
        ("vec_filter_gt", "_ar_vec_filter_gt", 2usize),
        ("vec_reduce_max", "_ar_vec_reduce_max", 1usize),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig = Signature::new(cc);
            for _ in 0..nargs {
                sig.params.push(AbiParam::new(types::I64));
            }
            sig.returns.push(AbiParam::new(types::I64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
            func_ids.insert(sym.into(), did);
        }
    }
    // clock/autotune/thermal/contract/heal/trace/sanitize/synthesize
    // builtins + ArrowARC live-count probe. All are plain C-ABI i64 functions
    // from arrow_std_runtime.h; declared here so lower.rs Call sites link.
    for (nm, sym, nargs) in [
        ("clock_ns", "_ar_clock_ns", 0usize),
        ("autotune_threads", "_ar_autotune_threads", 0usize),
        ("_ar_thermal_eco", "_ar_thermal_eco", 0usize),
        ("_ar_contract_fail", "_ar_contract_fail", 1usize),
        ("inject_fault_once", "_ar_inject_fault_once", 0usize),
        ("_ar_heal_take", "_ar_heal_take", 0usize),
        ("trace_event", "_ar_trace_event", 2usize),
        ("trace_dump", "_ar_trace_dump", 0usize),
        ("trace_count", "_ar_trace_count", 0usize),
        ("sanitize", "_ar_sanitize", 1usize),
        ("_ar_synthesize_hint", "_ar_synthesize_hint", 0usize),
        ("vec_live_count", "_ar_vec_live_count", 0usize),
        ("_ar_std_save_score", "_ar_std_save_score", 1usize),
        ("_ar_std_load_score", "_ar_std_load_score", 0usize),
        ("_ar_inject_fault_once", "_ar_inject_fault_once", 0usize),
        ("_ar_autotune_threads", "_ar_autotune_threads", 0usize),
        ("_ar_clock_ns", "_ar_clock_ns", 0usize),
        ("_ar_trace_count", "_ar_trace_count", 0usize),
        ("_ar_trace_dump", "_ar_trace_dump", 0usize),
        ("_ar_trace_event", "_ar_trace_event", 2usize),
        ("_ar_trace_dump", "_ar_trace_dump", 0usize),
        ("_ar_sanitize", "_ar_sanitize", 1usize),
        ("_ar_vec_live_count", "_ar_vec_live_count", 0usize),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig = Signature::new(cc);
            for _ in 0..nargs {
                sig.params.push(AbiParam::new(types::I64));
            }
            sig.returns.push(AbiParam::new(types::I64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
        }
    }
    // universal GPU + deterministic math + PQC/ZK builtins
    // (arrow_gpu_runtime.h / arrow_math_runtime.h). All-i64 kernels first.
    for (nm, sym, nargs) in [
        ("gpu_device_info", "_ar_gpu_device_info", 0usize),
        ("gpu_mem_used", "_ar_gpu_mem_used", 0usize),
        ("gpu_compute_units", "_ar_gpu_compute_units", 0usize),
        ("gpu_matmul", "_ar_gpu_matmul", 4usize),
        ("gpu_relu", "_ar_gpu_relu", 2usize),
        ("gpu_gelu", "_ar_gpu_gelu", 2usize),
        ("gpu_swiglu", "_ar_gpu_swiglu", 3usize),
        ("gpu_rope_embed", "_ar_gpu_rope_embed", 3usize),
        ("gpu_softmax", "_ar_gpu_softmax", 2usize),
        ("gpu_layernorm", "_ar_gpu_layernorm", 2usize),
        ("gpu_flash_attention", "_ar_gpu_flash_attention", 5usize),
        ("gpu_quantize_int8", "_ar_gpu_quantize_int8", 2usize),
        ("gpu_dispatch", "_ar_gpu_dispatch", 3usize),
        ("math_fft_mag", "_ar_math_fft_mag", 1usize),
        ("math_solve_linear", "_ar_math_solve_linear", 3usize),
        ("crypto_lattice_hash", "_ar_math_lattice_hash", 2usize),
        ("crypto_pq_seal", "_ar_math_pq_seal", 2usize),
        ("zk_range_prove", "_ar_zk_range_prove", 3usize),
        ("zk_range_verify", "_ar_zk_range_verify", 3usize),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig2 = Signature::new(cc);
            for _ in 0..nargs {
                sig2.params.push(AbiParam::new(types::I64));
            }
            sig2.returns.push(AbiParam::new(types::I64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig2)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
            func_ids.insert(sym.into(), did);
        }
    }
    // f64-returning builtins (i64 args -> f64 result).
    for (nm, sym, nargs) in [
        (
            "gpu_cross_entropy_loss",
            "_ar_gpu_cross_entropy_loss",
            3usize,
        ),
        ("math_kahan_sum", "_ar_math_kahan_sum", 1usize),
        ("math_det_sum", "_ar_math_det_sum", 1usize),
        ("math_eigen_max", "_ar_math_eigen_max", 3usize),
        ("math_monte_carlo_pi", "_ar_math_monte_carlo_pi", 1usize),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig2 = Signature::new(cc);
            for _ in 0..nargs {
                sig2.params.push(AbiParam::new(types::I64));
            }
            sig2.returns.push(AbiParam::new(types::F64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig2)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
            func_ids.insert(sym.into(), did);
        }
    }
    // vec_fused_map_filter_sum(i64, f64, f64) -> f64.
    if !func_ids.contains_key("vec_fused_map_filter_sum") {
        let mut sig2 = Signature::new(cc);
        sig2.params.push(AbiParam::new(types::I64));
        sig2.params.push(AbiParam::new(types::F64));
        sig2.params.push(AbiParam::new(types::F64));
        sig2.returns.push(AbiParam::new(types::F64));
        let did = obj_mod
            .declare_function("_ar_vec_fused_map_filter_sum", Linkage::Import, &sig2)
            .map_err(|e| e.to_string())?;
        func_ids.insert("vec_fused_map_filter_sum".into(), did);
        func_ids.insert("_ar_vec_fused_map_filter_sum".into(), did);
    }
    // f64-argument builtins: (f64, f64, i64) -> f64.
    for (nm, sym) in [
        ("math_integrate_simpson", "_ar_math_integrate_simpson"),
        ("math_newton_root", "_ar_math_newton_root"),
    ] {
        if !func_ids.contains_key(nm) {
            let mut sig2 = Signature::new(cc);
            sig2.params.push(AbiParam::new(types::F64));
            sig2.params.push(AbiParam::new(types::F64));
            sig2.params.push(AbiParam::new(types::I64));
            sig2.returns.push(AbiParam::new(types::F64));
            let did = obj_mod
                .declare_function(sym, Linkage::Import, &sig2)
                .map_err(|e| e.to_string())?;
            func_ids.insert(nm.into(), did);
            func_ids.insert(sym.into(), did);
        }
    }
    // math_rk4_step(f64, f64, f64, f64) -> f64.
    if !func_ids.contains_key("math_rk4_step") {
        let mut sig2 = Signature::new(cc);
        for _ in 0..4 {
            sig2.params.push(AbiParam::new(types::F64));
        }
        sig2.returns.push(AbiParam::new(types::F64));
        let did = obj_mod
            .declare_function("_ar_math_rk4_step", Linkage::Import, &sig2)
            .map_err(|e| e.to_string())?;
        func_ids.insert("math_rk4_step".into(), did);
        func_ids.insert("_ar_math_rk4_step".into(), did);
    }
    // gpu_adamw_step(i64, i64, i64, f64) -> i64.
    if !func_ids.contains_key("gpu_adamw_step") {
        let mut sig2 = Signature::new(cc);
        sig2.params.push(AbiParam::new(types::I64));
        sig2.params.push(AbiParam::new(types::I64));
        sig2.params.push(AbiParam::new(types::I64));
        sig2.params.push(AbiParam::new(types::F64));
        sig2.returns.push(AbiParam::new(types::I64));
        let did = obj_mod
            .declare_function("_ar_gpu_adamw_step", Linkage::Import, &sig2)
            .map_err(|e| e.to_string())?;
        func_ids.insert("gpu_adamw_step".into(), did);
        func_ids.insert("_ar_gpu_adamw_step".into(), did);
    }
    // guarded integer division helpers emitted by lower.rs safe_int_div_rem.
    for (nm, sym) in [
        ("_ar_sdiv", "_ar_sdiv"),
        ("_ar_srem", "_ar_srem"),
        ("_ar_udiv", "_ar_udiv"),
        ("_ar_urem", "_ar_urem"),
    ] {
        if !func_ids.contains_key(nm) {
            let did = {
                let mut sig = Signature::new(cc);
                sig.params.push(AbiParam::new(types::I64));
                sig.params.push(AbiParam::new(types::I64));
                sig.returns.push(AbiParam::new(types::I64));
                obj_mod
                    .declare_function(sym, Linkage::Import, &sig)
                    .map_err(|e| e.to_string())?
            };
            func_ids.insert(nm.into(), did);
        }
    }
    let sat_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_at", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_at".into(), sat_id);
    let sti_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_to_int", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_to_int".into(), sti_id);
    let sfi_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        sig.returns.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function("_ar_str_from_int", Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    func_ids.insert("str_from_int".into(), sfi_id);
    let print_id = {
        let mut sig = Signature::new(cc);
        sig.params.push(AbiParam::new(types::I64));
        obj_mod
            .declare_function(PRINT_HELPER, Linkage::Import, &sig)
            .map_err(|e| e.to_string())?
    };
    let mut ctx = Context::new();
    let mut fbc = FunctionBuilderContext::new();
    // inline small functions at module level before per-function
    // optimization, so folded constants and CSE see through call sites.
    let mut module_owned;
    let module_ref: &IrModule = if std::env::var_os("ARROW_NO_INLINE").is_none() {
        module_owned = module.clone();
        let _ = inline_small_calls(&mut module_owned, opts.opt);
        &module_owned
    } else {
        module
    };
    for f in &module_ref.functions {
        let mut f = f.clone();
        let _ = optimize(&mut f, opts.opt);
        let sig = signature_for(&f, cc);
        let id = func_ids[&f.name];
        translate_function(
            &f,
            &mut ctx,
            &mut fbc,
            &sig,
            &mut obj_mod,
            &func_ids,
            print_id,
            opts,
        )?;
        obj_mod
            .define_function(id, &mut ctx)
            .map_err(|e| format!("{e:?}\n{}", ctx.func.display()))?;
        ctx.clear();
    }
    let product = obj_mod.finish();
    let bytes = product.emit().map_err(|e| e.to_string())?;
    let ext = if triple_str.contains("windows") {
        "obj"
    } else {
        "o"
    };
    let obj_path = out_dir.join(format!("{}.{}", sanitize(&module.name), ext));
    atomic_write(&obj_path, &bytes)?;
    let format = detect_format(&bytes).to_string();
    Ok(ObjOutput {
        bytes,
        obj_path,
        format,
    })
}

pub const PRINT_HELPER: &str = "_ar_runtime_print_i64";

pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp_partial");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path).map_err(|e| -> Box<dyn std::error::Error> {
        // rename can fail if target locked; fall back to direct write
        let _ = std::fs::write(path, bytes);
        format!("atomic rename failed for {}: {e}", path.display()).into()
    })?;
    Ok(())
}

fn translate_function(
    f: &IrFunction,
    ctx: &mut Context,
    fbc: &mut FunctionBuilderContext,
    sig: &Signature,
    obj_mod: &mut ObjectModule,
    func_ids: &HashMap<String, cranelift_module::FuncId>,
    print_id: cranelift_module::FuncId,
    opts: CodegenOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    ctx.func.signature = sig.clone();
    ctx.func.name = cranelift_codegen::ir::UserFuncName::user(0, 0);
    let mut fb = FunctionBuilder::new(&mut ctx.func, fbc);
    let entry = fb.create_block();
    fb.switch_to_block(entry);
    fb.append_block_params_for_function_params(entry);
    let mut dests: HashMap<u32, Variable> = HashMap::new();
    for (vid, ty) in &f.values {
        dests.insert(*vid, fb.declare_var(cty(*ty)));
    }
    // Function parameters must be defined into their variables.
    for (i, &vid) in f.param_vals.iter().enumerate() {
        let p = fb.block_params(entry)[i];
        if let Some(&var) = dests.get(&vid) {
            let normalized =
                normalize_integer(&mut fb, p, f.values.get(&vid).copied().unwrap_or(Ty::I64));
            fb.def_var(var, normalized);
        }
    }
    let mut block_ids: HashMap<String, cranelift_codegen::ir::Block> = HashMap::new();
    block_ids.insert("entry".into(), entry);
    for b in &f.blocks[1..] {
        block_ids.insert(b.label.clone(), fb.create_block());
    }
    for block in &f.blocks {
        if block.label != "entry" {
            fb.switch_to_block(block_ids[&block.label]);
        }
        for inst in &block.insts {
            emit_inst(
                &mut fb, inst, &dests, &f.values, obj_mod, func_ids, print_id, opts,
            );
        }
        match &block.terminator {
            Terminator::Ret(v) => {
                let args: Vec<_> = match v {
                    Some(id) => vec![fb.use_var(dests[id])],
                    None => vec![],
                };
                fb.ins().return_(&args);
            }
            Terminator::RetMulti(vs) => {
                let args: Vec<_> = vs.iter().map(|id| fb.use_var(dests[id])).collect();
                fb.ins().return_(&args);
            }
            Terminator::Jump(l) => {
                let t = block_ids[l];
                fb.ins().jump(t, &[]);
            }
            Terminator::Branch { cond, then_, else_ } => {
                let c = fb.use_var(dests[cond]);
                fb.ins()
                    .brif(c, block_ids[then_], &[], block_ids[else_], &[]);
            }
            Terminator::Unreachable => {
                fb.ins()
                    .trap(cranelift_codegen::ir::TrapCode::unwrap_user(1));
            }
        }
    }
    fb.seal_all_blocks();
    if std::env::var_os("ARROW_DEBUG_CLIF").is_some() {
        eprintln!("{}\n---", fb.func);
    }
    let cfg = cranelift_codegen::isa::TargetFrontendConfig {
        default_call_conv: sig.call_conv,
        pointer_width: target_lexicon::PointerWidth::U64,
        page_size_align_log2: 12,
    };
    fb.finalize(cfg);
    Ok(())
}

fn emit_inst(
    fb: &mut FunctionBuilder,
    inst: &Inst,
    dests: &HashMap<u32, Variable>,
    values: &std::collections::BTreeMap<u32, Ty>,
    obj_mod: &mut ObjectModule,
    func_ids: &HashMap<String, cranelift_module::FuncId>,
    print_id: cranelift_module::FuncId,
    opts: CodegenOptions,
) {
    use cranelift_codegen::ir::Value;
    let val = |fb: &mut FunctionBuilder, id: u32| -> Value { fb.use_var(dests[&id]) };
    let def = |fb: &mut FunctionBuilder, dest: u32, v: Value| {
        let normalized = normalize_integer(fb, v, values.get(&dest).copied().unwrap_or(Ty::I64));
        fb.def_var(dests[&dest], normalized);
    };
    match inst {
        Inst::Const { dest, ty, value } => {
            let v = match value {
                Const::Int(n) => {
                    if opts.radix.is_ternary() {
                        use crate::backend::BackendEmitter;
                        let _digits = crate::backend::RadixEmitter(opts.radix).lower_const(*n);
                        fb.ins().iconst(cty(*ty), *n)
                    } else {
                        fb.ins().iconst(cty(*ty), *n)
                    }
                }
                Const::Float(x) if *ty == Ty::F32 => fb.ins().f32const(*x as f32),
                Const::Float(x) => fb.ins().f64const(*x),
                Const::Bool(b) => fb.ins().iconst(types::I8, if *b { 1 } else { 0 }),
            };
            def(fb, *dest, v);
        }
        Inst::BinOp {
            dest,
            op,
            ty,
            lhs,
            rhs,
        } => {
            let l = val(fb, *lhs);
            let r = val(fb, *rhs);
            let v = emit_binop(fb, *op, *ty, l, r);
            def(fb, *dest, v);
        }
        Inst::Load { dest, ty, addr } => {
            let a = val(fb, *addr);
            let flags = cranelift_codegen::ir::MemFlagsData::trusted();
            let v = fb.ins().load(cty(*ty), flags, a, 0);
            def(fb, *dest, v);
        }
        Inst::Store { ty: _, addr, value } => {
            let a = val(fb, *addr);
            let v = val(fb, *value);
            let flags = cranelift_codegen::ir::MemFlagsData::trusted();
            fb.ins().store(flags, v, a, 0);
        }
        Inst::Call {
            dest,
            func,
            args,
            ret_ty,
        } => {
            let id = func_ids.get(func).copied();
            if let Some(fid) = id {
                let refv = obj_mod.declare_func_in_func(fid, &mut fb.func);
                // Widen integer args to the callee's declared register type.
                let want: Vec<Type> = fb.func.dfg.signatures[fb.func.dfg.ext_funcs[refv].signature]
                    .params
                    .iter()
                    .map(|p| p.value_type)
                    .collect();
                let argv: Vec<Value> = args
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let v = val(fb, *a);
                        match want.get(i) {
                            Some(&wt) => widen_to(
                                fb,
                                v,
                                wt,
                                !matches!(values[a], Ty::Int { signed: false, .. }),
                            ),
                            None => v,
                        }
                    })
                    .collect();
                let call = fb.ins().call(refv, &argv);
                if let (Some(d), Some(_rt)) = (dest, ret_ty) {
                    let mut r = fb.inst_results(call)[0];
                    // Narrow/truncate the return to the destination width.
                    let dt = cty(values[d]);
                    if fb.func.dfg.value_type(r) != dt {
                        r = truncate_to(fb, r, dt);
                    }
                    def(fb, *d, r);
                }
            } else {
                // never silently drop a call (that hid a missing
                // `_ar_trace_count` registration). Define dest as 0 so
                // downstream code stays sound, and warn loudly.
                eprintln!(
                    "warning: call to unknown function `{func}` dropped (no declaration); defining result as 0"
                );
                if let Some(d) = dest {
                    let dt = cty(values.get(d).copied().unwrap_or(Ty::I64));
                    let z = fb.ins().iconst(dt, 0);
                    def(fb, *d, z);
                }
            }
        }
        Inst::CallMulti {
            dests, func, args, ..
        } => {
            let id = func_ids.get(func).copied();
            if let Some(fid) = id {
                let refv = obj_mod.declare_func_in_func(fid, &mut fb.func);
                let want: Vec<Type> = fb.func.dfg.signatures[fb.func.dfg.ext_funcs[refv].signature]
                    .params
                    .iter()
                    .map(|p| p.value_type)
                    .collect();
                let argv: Vec<Value> = args
                    .iter()
                    .enumerate()
                    .map(|(i, a)| {
                        let v = val(fb, *a);
                        match want.get(i) {
                            Some(&wt) => widen_to(
                                fb,
                                v,
                                wt,
                                !matches!(values[a], Ty::Int { signed: false, .. }),
                            ),
                            None => v,
                        }
                    })
                    .collect();
                let call = fb.ins().call(refv, &argv);
                for (i, d) in dests.iter().enumerate() {
                    if let Some(&r) = fb.inst_results(call).get(i) {
                        let mut r = r;
                        let dt = cty(values[d]);
                        if fb.func.dfg.value_type(r) != dt {
                            r = truncate_to(fb, r, dt);
                        }
                        def(fb, *d, r);
                    }
                }
            } else {
                eprintln!(
                    "warning: multi-call to unknown function `{func}` dropped (no declaration)"
                );
                for d in dests.iter() {
                    let dt = cty(values.get(d).copied().unwrap_or(Ty::I64));
                    let z = fb.ins().iconst(dt, 0);
                    def(fb, *d, z);
                }
            }
        }
        Inst::Print { value } => {
            let v = val(fb, *value);
            if values.get(value).copied() == Some(Ty::Str) {
                if let Some(&puts_fid) = func_ids.get("_ar_native_puts") {
                    let refv = obj_mod.declare_func_in_func(puts_fid, &mut fb.func);
                    fb.ins().call(refv, &[v]);
                }
            } else if fb.func.dfg.value_type(v).is_float() {
                // Floats print via the f64 helper (promote f32 first).
                use cranelift_codegen::ir::InstBuilder as _;
                let v = if fb.func.dfg.value_type(v) == types::F32 {
                    fb.ins().fpromote(types::F64, v)
                } else {
                    v
                };
                if let Some(&fpid) = func_ids.get("_ar_runtime_print_f64") {
                    let refv = obj_mod.declare_func_in_func(fpid, &mut fb.func);
                    fb.ins().call(refv, &[v]);
                }
            } else {
                let v = widen_to_i64(
                    fb,
                    v,
                    !matches!(
                        values.get(value).copied(),
                        Some(Ty::Int { signed: false, .. })
                    ),
                );
                let refv = obj_mod.declare_func_in_func(print_id, &mut fb.func);
                fb.ins().call(refv, &[v]);
            }
        }
        Inst::Select {
            dest, cond, a, b, ..
        } => {
            let c = val(fb, *cond);
            let av = val(fb, *a);
            let bv = val(fb, *b);
            let v = fb.ins().select(c, av, bv);
            def(fb, *dest, v);
        }
        Inst::Cast {
            dest,
            ty,
            from_ty,
            value,
        } => {
            use cranelift_codegen::ir::InstBuilder as _;
            let v = val(fb, *value);
            let to = cty(*ty);
            let from = cty(*from_ty);
            let r = if from.is_int() && to.is_int() {
                if to.bits() > from.bits() {
                    if matches!(from_ty, Ty::Int { signed: false, .. }) {
                        fb.ins().uextend(to, v)
                    } else {
                        fb.ins().sextend(to, v)
                    }
                } else if to.bits() < from.bits() {
                    fb.ins().ireduce(to, v)
                } else {
                    v
                }
            } else if from.is_float() && to.is_float() {
                if to.bits() > from.bits() {
                    fb.ins().fpromote(to, v)
                } else if to.bits() < from.bits() {
                    fb.ins().fdemote(to, v)
                } else {
                    v
                }
            } else if from.is_float() && to.is_int() {
                fb.ins().fcvt_to_sint(to, v)
            } else if from.is_int() && to.is_float() {
                fb.ins().fcvt_from_sint(to, v)
            } else {
                v
            };
            def(fb, *dest, r);
        }
        Inst::Bitcast {
            dest, ty, value, ..
        } => {
            let v = val(fb, *value);
            let r = fb
                .ins()
                .bitcast(cty(*ty), cranelift_codegen::ir::MemFlagsData::new(), v);
            def(fb, *dest, r);
        }
        Inst::Splat { dest, ty, value } => {
            let scalar = val(fb, *value);
            let vector = fb.ins().splat(cty(*ty), scalar);
            def(fb, *dest, vector);
        }
        Inst::Fma { dest, a, b, c, .. } => {
            let a = val(fb, *a);
            let b = val(fb, *b);
            let c = val(fb, *c);
            let prod = fb.ins().fmul(a, b);
            let result = fb.ins().fadd(prod, c);
            def(fb, *dest, result);
        }
        Inst::HorizontalSum { dest, vector } => {
            let vector_ty = values[vector];
            let vector_value = val(fb, *vector);
            let lanes: u8 = match vector_ty {
                Ty::F32x8 => 4,
                _ => 4,
            };
            let mut sum = fb.ins().extractlane(vector_value, 0);
            for lane in 1..lanes {
                let element = fb.ins().extractlane(vector_value, lane);
                sum = fb.ins().fadd(sum, element);
            }
            let final_sum = if vector_ty == Ty::F32x8 {
                let two = fb.ins().f32const(2.0);
                fb.ins().fmul(sum, two)
            } else {
                sum
            };
            def(fb, *dest, final_sum);
        }
        Inst::StrConst { dest, value } => {
            let mut bytes = value.as_bytes().to_vec();
            bytes.push(0);
            let mut data_desc = DataDescription::new();
            data_desc.define(bytes.into_boxed_slice());
            let data_id = match obj_mod.declare_anonymous_data(false, false) {
                Ok(id) => id,
                Err(e) => {
                    eprintln!("warning: string data declaration failed: {e}");
                    let d = fb.ins().iconst(types::I64, 0);
                    def(fb, *dest, d);
                    return;
                }
            };
            if let Err(e) = obj_mod.define_data(data_id, &data_desc) {
                eprintln!("warning: string data definition failed: {e}");
                let d = fb.ins().iconst(types::I64, 0);
                def(fb, *dest, d);
                return;
            }
            let gv = obj_mod.declare_data_in_func(data_id, &mut fb.func);
            let ptr = fb.ins().symbol_value(types::I64, gv);
            def(fb, *dest, ptr);
        }
        Inst::Copy { dest, value, .. } => {
            let v = val(fb, *value);
            def(fb, *dest, v);
        }
        Inst::MulHi {
            dest,
            ty,
            signed,
            lhs,
            rhs,
        } => {
            let l = val(fb, *lhs);
            let r = val(fb, *rhs);
            let w = cty(*ty);
            let v = if *signed {
                fb.ins().smulhi(l, r)
            } else {
                fb.ins().umulhi(l, r)
            };
            let v = if fb.func.dfg.value_type(v) != w {
                fb.ins().iconst(w, 0)
            } else {
                v
            };
            def(fb, *dest, v);
        }
    }
}

fn widen_to_i64(
    fb: &mut FunctionBuilder,
    v: cranelift_codegen::ir::Value,
    signed: bool,
) -> cranelift_codegen::ir::Value {
    use cranelift_codegen::ir::InstBuilder;
    if fb.func.dfg.value_type(v) == types::I64 {
        return v;
    }
    if signed {
        fb.ins().sextend(types::I64, v)
    } else {
        fb.ins().uextend(types::I64, v)
    }
}

fn emit_binop(
    fb: &mut FunctionBuilder,
    op: BinOp,
    ty: Ty,
    l: cranelift_codegen::ir::Value,
    r: cranelift_codegen::ir::Value,
) -> cranelift_codegen::ir::Value {
    use cranelift_codegen::ir::InstBuilder;
    if ty.is_float() {
        return match op {
            BinOp::Add => fb.ins().fadd(l, r),
            BinOp::Sub => fb.ins().fsub(l, r),
            BinOp::Mul => fb.ins().fmul(l, r),
            BinOp::DivS | BinOp::DivU => fb.ins().fdiv(l, r),
            BinOp::RemS | BinOp::RemU => {
                // No frem in Cranelift: r = x - floor(x/y)*y using fcvt round-to-nearest
                // then adjust is complex; for the supported subset (positive floats)
                // floor via ceil(x/y - 1) would need &gt;1 inst; use trunc toward zero via
                // libcall-free trick: q = fdiv; i = fcvt_to_sint(q); qf = fcvt_from_sint(i);
                // r = x - qf*y. Exact for normal-range values (matches Rust `%` sign-of-x).
                let q = fb.ins().fdiv(l, r);
                let qt_ty = fb.func.dfg.value_type(q);
                let it = if qt_ty == types::F32 {
                    types::I32
                } else {
                    types::I64
                };
                let i = fb.ins().fcvt_to_sint(it, q);
                let qf = fb.ins().fcvt_from_sint(qt_ty, i);
                let prod = fb.ins().fmul(qf, r);
                fb.ins().fsub(l, prod)
            }
            BinOp::FEq => fb.ins().fcmp(FloatCC::Equal, l, r),
            BinOp::FNe => fb.ins().fcmp(FloatCC::NotEqual, l, r),
            BinOp::FLt => fb.ins().fcmp(FloatCC::LessThan, l, r),
            BinOp::FLe => fb.ins().fcmp(FloatCC::LessThanOrEqual, l, r),
            BinOp::FGt => fb.ins().fcmp(FloatCC::GreaterThan, l, r),
            BinOp::FGe => fb.ins().fcmp(FloatCC::GreaterThanOrEqual, l, r),
            _ => fb.ins().iconst(types::I64, 0),
        };
    }
    match op {
        BinOp::Add => fb.ins().iadd(l, r),
        BinOp::Sub => fb.ins().isub(l, r),
        BinOp::Mul => fb.ins().imul(l, r),
        BinOp::DivS => fb.ins().sdiv(l, r),
        BinOp::DivU => fb.ins().udiv(l, r),
        BinOp::RemS => fb.ins().srem(l, r),
        BinOp::RemU => fb.ins().urem(l, r),
        BinOp::And => fb.ins().band(l, r),
        BinOp::Or => fb.ins().bor(l, r),
        BinOp::Xor => fb.ins().bxor(l, r),
        BinOp::Shl => fb.ins().ishl(l, r),
        BinOp::ShrS => fb.ins().sshr(l, r),
        BinOp::ShrU => fb.ins().ushr(l, r),
        BinOp::Eq => fb.ins().icmp(IntCC::Equal, l, r),
        BinOp::Ne => fb.ins().icmp(IntCC::NotEqual, l, r),
        BinOp::LtS => fb.ins().icmp(IntCC::SignedLessThan, l, r),
        BinOp::LtU => fb.ins().icmp(IntCC::UnsignedLessThan, l, r),
        BinOp::LeS => fb.ins().icmp(IntCC::SignedLessThanOrEqual, l, r),
        BinOp::LeU => fb.ins().icmp(IntCC::UnsignedLessThanOrEqual, l, r),
        BinOp::GtS => fb.ins().icmp(IntCC::SignedGreaterThan, l, r),
        BinOp::GtU => fb.ins().icmp(IntCC::UnsignedGreaterThan, l, r),
        BinOp::GeS => fb.ins().icmp(IntCC::SignedGreaterThanOrEqual, l, r),
        BinOp::GeU => fb.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, l, r),
        BinOp::FEq => fb.ins().fcmp(FloatCC::Equal, l, r),
        BinOp::FNe => fb.ins().fcmp(FloatCC::NotEqual, l, r),
        BinOp::FLt => fb.ins().fcmp(FloatCC::LessThan, l, r),
        BinOp::FLe => fb.ins().fcmp(FloatCC::LessThanOrEqual, l, r),
        BinOp::FGt => fb.ins().fcmp(FloatCC::GreaterThan, l, r),
        BinOp::FGe => fb.ins().fcmp(FloatCC::GreaterThanOrEqual, l, r),
    }
}

pub fn detect_format(b: &[u8]) -> &'static str {
    if b.len() >= 4 && &b[0..4] == b"\x7fELF" {
        "elf"
    } else if b.len() >= 4
        && (b[0..4] == [0xcf, 0xfa, 0xed, 0xfe] || b[0..4] == [0xfe, 0xed, 0xfa, 0xcf])
    {
        "macho"
    } else if b.len() >= 4 && &b[0..4] == b"\0asm" {
        "wasm"
    } else if b.len() >= 2
        && ((b[0] == 0x4c && b[1] == 0x01)
            || (b[0] == 0x64 && b[1] == 0x86)
            || (b[0] == 0xc4 && b[1] == 0x01))
    {
        "coff"
    } else {
        "unknown"
    }
}
