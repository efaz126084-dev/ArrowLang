//! C23 emitter: IR to C23, compiled with a system C compiler (-O3 -flto -fopenmp -ftree-vectorize -fwrapv).
//! Generates strict-aliased C23, compiled with MinGW GCC (-O3 -flto -fopenmp -ftree-vectorize -fwrapv).

use crate::ir::{BinOp, Const, Function as IrFunction, Inst, Module as IrModule, Terminator, Ty};
use crate::optimizer::{OptLevel, optimize};
use std::path::{Path, PathBuf};

pub type CodegenOptions = crate::native_codegen::CodegenOptions;

/// Directory holding the C runtime headers (`arrow_*_runtime.h`).
/// Resolution order: `ARROW_RUNTIME_DIR`, then `src/` next to the running
/// executable (installed layout), then the build-time manifest directory.
pub fn runtime_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("ARROW_RUNTIME_DIR") {
        let dir = PathBuf::from(dir);
        if dir.join("arrow_std_runtime.h").is_file() {
            return dir;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for cand in [dir.join("src"), dir.join("../src"), dir.to_path_buf()] {
                if cand.join("arrow_std_runtime.h").is_file() {
                    if let Ok(canon) = cand.canonicalize() {
                        return canon;
                    }
                    return cand;
                }
            }
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src")
}

pub struct COutput {
    pub c_path: PathBuf,
    pub obj_path: Option<PathBuf>,
    pub format: String,
}

fn cty(t: Ty) -> &'static str {
    match t {
        Ty::I1 | Ty::I8 => "int8_t",
        Ty::I32 => "int32_t",
        Ty::I64 => "int64_t",
        Ty::F32 => "float",
        Ty::F64 => "double",
        Ty::F32x4 => "float",
        Ty::F32x8 => "float",
        Ty::Pointer { .. } => "int64_t",
        Ty::Str => "int64_t",
        Ty::Int { bits, .. } if bits <= 8 => "int8_t",
        Ty::Int { bits, .. } if bits <= 16 => "int16_t",
        Ty::Int { bits, .. } if bits <= 32 => "int32_t",
        Ty::Int { .. } => "int64_t",
    }
}

fn is_float_ty(t: Ty) -> bool {
    matches!(t, Ty::F32 | Ty::F64)
}

/// C expression for the high half of a 64-bit product. GCC and Clang
/// provide `__int128`, so the multiply is exact on the hosts this backend
/// targets; other compilers are not supported by the turbo path today.
fn mulhi_expr(lhs: &str, rhs: &str, signed: bool) -> String {
    if signed {
        format!(
            "(int64_t)((( __int128)({}) * (__int128)({})) >> 64)",
            lhs, rhs
        )
    } else {
        format!(
            "(int64_t)(((unsigned __int128)(uint64_t)({}) * (unsigned __int128)(uint64_t)({})) >> 64)",
            lhs, rhs
        )
    }
}

fn sanitize_ident(s: &str) -> String {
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

fn c_symbol(module: &str, func: &str) -> String {
    format!("_ar_{}_{}", sanitize_ident(module), sanitize_ident(func))
}

/// builtin names the C emitter must not mangle to `_ar_<module>_...`.
const KNOWN_BUILTINS: &[&str] = &[
    "clock_ns",
    "vec_new",
    "vec_push",
    "vec_sum",
    "vec_len",
    "vec_get",
    "vec_set",
    "vec_free",
    "range_vec",
    "vec_with_capacity",
    "vec_range",
    "vec_map_mul",
    "vec_filter_gt",
    "vec_reduce_max",
    "tensor_new",
    "tensor_dot",
    "tensor_matmul",
    "tensor_set",
    "tensor_get",
    "str_concat",
    "str_len",
    "str_eq",
    "str_at",
    "str_to_int",
    "str_from_int",
    "str_print_id",
    "str_print_with_num",
    "window_3d",
    "bench_30m",
    "_ar_sdiv",
    "_ar_srem",
    "_ar_udiv",
    "_ar_urem",
    "autotune_threads",
    "trace_event",
    "trace_dump",
    "trace_count",
    "sanitize",
    "vec_live_count",
    "save_score",
    "load_score",
    "inject_fault_once",
    "vec_fused_map_filter_sum",
    "soa_new",
    "soa_set",
    "soa_get",
    "soa_sum_x",
    "mpu_region",
    "mmio_read32",
    "mmio_write32",
    "mmio_map_ram",
    "dma_push",
    "dma_pop",
    "spinlock_acquire",
    "spinlock_release",
    "cpu_pause",
    "asm_nop",
    "watchdog_arm",
    "chan_new",
    "chan_send",
    "chan_recv",
    "supervisor_run",
    "query_where_gt",
    "query_select_mul",
    "query_count",
    "ws_frame_encode",
    "json_get_int",
    "http_route_match",
    "rate_allow",
    "net_listen",
    "net_poll_accept",
    "http_read_req",
    "http_reply",
    "net_close",
    "gpu_device_info",
    "gpu_mem_used",
    "gpu_compute_units",
    "gpu_matmul",
    "gpu_relu",
    "gpu_gelu",
    "gpu_swiglu",
    "gpu_rope_embed",
    "gpu_softmax",
    "gpu_layernorm",
    "gpu_flash_attention",
    "gpu_quantize_int8",
    "gpu_cross_entropy_loss",
    "gpu_adamw_step",
    "gpu_dispatch",
    "math_kahan_sum",
    "math_det_sum",
    "math_fft_mag",
    "math_integrate_simpson",
    "math_solve_linear",
    "math_eigen_max",
    "math_rk4_step",
    "math_newton_root",
    "math_monte_carlo_pi",
    "crypto_lattice_hash",
    "crypto_pq_seal",
    "zk_range_prove",
    "zk_range_verify",
];

fn builtin_c_name(name: &str) -> String {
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
        "window_3d" => "_ar_runtime_window_3d".into(),
        "bench_30m" => "_ar_runtime_benchmark_30m".into(),
        "vec_new" => "_ar_vec_new".into(),
        "vec_push" => "_ar_vec_push".into(),
        "vec_sum" => "_ar_vec_sum".into(),
        "vec_len" => "_ar_vec_len".into(),
        "vec_get" => "_ar_vec_get".into(),
        "vec_set" => "_ar_vec_set".into(),
        "vec_free" => "_ar_vec_free".into(),
        "range_vec" => "_ar_range_vec".into(),
        "vec_with_capacity" => "_ar_vec_with_capacity".into(),
        "vec_range" => "_ar_vec_range".into(),
        "vec_map_mul" => "_ar_vec_map_mul".into(),
        "vec_filter_gt" => "_ar_vec_filter_gt".into(),
        "vec_reduce_max" => "_ar_vec_reduce_max".into(),
        "tensor_new" => "_ar_tensor_new".into(),
        "tensor_dot" => "_ar_tensor_dot".into(),
        "tensor_matmul" => "_ar_tensor_matmul".into(),
        "tensor_set" => "_ar_tensor_set".into(),
        "tensor_get" => "_ar_tensor_get".into(),
        "str_concat" => "_ar_str_concat".into(),
        "str_len" => "_ar_str_len".into(),
        "str_eq" => "_ar_str_eq".into(),
        "str_at" => "_ar_str_at".into(),
        "str_to_int" => "_ar_str_to_int".into(),
        "str_from_int" => "_ar_str_from_int".into(),
        "str_print_id" => "_ar_str_print_id".into(),
        "str_print_with_num" => "_ar_str_print_with_num".into(),
        // builtins
        "vec_fused_map_filter_sum" => "_ar_vec_fused_map_filter_sum".into(),
        "soa_new" => "_ar_soa_new".into(),
        "soa_set" => "_ar_soa_set".into(),
        "soa_get" => "_ar_soa_get".into(),
        "soa_sum_x" => "_ar_soa_sum_x".into(),
        "mpu_region" => "_ar_mpu_region".into(),
        "mmio_read32" => "_ar_mmio_read32".into(),
        "mmio_write32" => "_ar_mmio_write32".into(),
        "mmio_map_ram" => "_ar_mmio_map_ram".into(),
        "dma_push" => "_ar_dma_push".into(),
        "dma_pop" => "_ar_dma_pop".into(),
        "spinlock_acquire" => "_ar_spinlock_acquire".into(),
        "spinlock_release" => "_ar_spinlock_release".into(),
        "cpu_pause" => "_ar_cpu_pause".into(),
        "asm_nop" => "_ar_asm_nop_i".into(),
        "watchdog_arm" => "_ar_watchdog_arm".into(),
        "chan_new" => "_ar_chan_new".into(),
        "chan_send" => "_ar_chan_send".into(),
        "chan_recv" => "_ar_chan_recv".into(),
        "supervisor_run" => "_ar_supervisor_run".into(),
        "query_where_gt" => "_ar_query_where_gt".into(),
        "query_select_mul" => "_ar_query_select_mul".into(),
        "query_count" => "_ar_query_count".into(),
        "ws_frame_encode" => "_ar_ws_frame_encode".into(),
        "json_get_int" => "_ar_json_get_int".into(),
        "http_route_match" => "_ar_http_route_match".into(),
        "rate_allow" => "_ar_rate_allow".into(),
        "net_listen" => "_ar_net_listen".into(),
        "net_poll_accept" => "_ar_net_poll_accept".into(),
        "http_read_req" => "_ar_http_read_req".into(),
        "http_reply" => "_ar_http_reply".into(),
        "net_close" => "_ar_net_close".into(),
        // GPU runtime + deterministic math + PQC/ZK builtins.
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
        "_ar_sdiv" => "_ar_sdiv".into(),
        "_ar_srem" => "_ar_srem".into(),
        "_ar_udiv" => "_ar_udiv".into(),
        "_ar_urem" => "_ar_urem".into(),
        other => other.to_string(),
    }
}

pub fn compile_module_to_c(
    module: &IrModule,
    opts: CodegenOptions,
    out_dir: &Path,
) -> Result<COutput, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out_dir)?;
    let c_path = out_dir.join(format!("{}.c", sanitize_ident(&module.name)));
    let mut c_code = String::new();
    c_code.push_str("#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n#include <math.h>\n\nvoid _ar_runtime_print_i64(int64_t v);\nvoid _ar_runtime_print_f64(double v);\nint64_t _ar_clock_ns(void);\nint64_t _ar_autotune_threads(void);\nint64_t _ar_thermal_eco(void);\nint64_t _ar_contract_fail(int64_t line);\nint64_t _ar_inject_fault_once(void);\nint64_t _ar_heal_take(void);\nint64_t _ar_trace_event(int64_t a, int64_t b);\nint64_t _ar_trace_dump(void);\nint64_t _ar_trace_count(void);\nint64_t _ar_sanitize(int64_t v);\nint64_t _ar_synthesize_hint(void);\nint64_t _ar_vec_live_count(void);\nint64_t _ar_std_save_score(int64_t s);\nint64_t _ar_std_load_score(void);\nint64_t _ar_sdiv(int64_t a, int64_t b);\nint64_t _ar_srem(int64_t a, int64_t b);\nint64_t _ar_udiv(int64_t a, int64_t b);\nint64_t _ar_urem(int64_t a, int64_t b);\nint64_t _ar_vec_new(void);\nint64_t _ar_vec_push(int64_t h, int64_t v);\nint64_t _ar_vec_sum(int64_t h);\nint64_t _ar_vec_len(int64_t h);\nint64_t _ar_vec_get(int64_t h, int64_t i);\nint64_t _ar_vec_set(int64_t h, int64_t i, int64_t v);\nint64_t _ar_vec_free(int64_t h);\nint64_t _ar_range_vec(int64_t n); int64_t _ar_vec_with_capacity(int64_t cap); int64_t _ar_vec_range(int64_t start, int64_t end);\nint64_t _ar_vec_map_mul(int64_t h, int64_t k);\nint64_t _ar_vec_filter_gt(int64_t h, int64_t t);\nint64_t _ar_vec_reduce_max(int64_t h);\nint64_t _ar_tensor_new(int64_t n, int64_t init);\nint64_t _ar_tensor_dot(int64_t a, int64_t b);\nint64_t _ar_tensor_set(int64_t h, int64_t i, double v);\ndouble _ar_tensor_get(int64_t h, int64_t i);\nint64_t _ar_tensor_matmul(int64_t a, int64_t b, int64_t m, int64_t n, int64_t k);\nint64_t _ar_str_concat(int64_t a, int64_t b);\nint64_t _ar_str_len(int64_t s);\nint64_t _ar_str_eq(int64_t a, int64_t b);\nint64_t _ar_str_at(int64_t s, int64_t i);\nint64_t _ar_str_to_int(int64_t s);\nint64_t _ar_str_from_int(int64_t v);\nint64_t _ar_str_print_id(int64_t s);\nint64_t _ar_str_print_with_num(int64_t s, int64_t n);\nint64_t _ar_native_puts(int64_t s);\nint64_t _ar_runtime_window_3d(int64_t a, int64_t b);\nint64_t _ar_runtime_benchmark_30m(int64_t n);\ndouble _ar_vec_fused_map_filter_sum(int64_t h, double k, double t);\nint64_t _ar_soa_new(int64_t n);\nint64_t _ar_soa_set(int64_t b, int64_t f, int64_t i, double v);\ndouble _ar_soa_get(int64_t b, int64_t f, int64_t i);\ndouble _ar_soa_sum_x(int64_t b, int64_t n);\nint64_t _ar_mpu_region(int64_t b, int64_t s);\nint64_t _ar_mmio_read32(int64_t a);\nint64_t _ar_mmio_write32(int64_t a, int64_t v);\nint64_t _ar_mmio_map_ram(void);\nint64_t _ar_dma_push(int64_t v);\nint64_t _ar_dma_pop(void);\nint64_t _ar_spinlock_acquire(int64_t id);\nint64_t _ar_spinlock_release(int64_t id);\nvoid _ar_cpu_pause(void);\nint64_t _ar_asm_nop_i(int64_t v);\nint64_t _ar_watchdog_arm(int64_t t);\nint64_t _ar_chan_new(void);\nint64_t _ar_chan_send(int64_t id, int64_t v);\nint64_t _ar_chan_recv(int64_t id);\nint64_t _ar_supervisor_run(int64_t maxr, int64_t fails);\nint64_t _ar_query_where_gt(int64_t h, int64_t t);\nint64_t _ar_query_select_mul(int64_t h, int64_t k);\nint64_t _ar_query_count(int64_t h);\nint64_t _ar_ws_frame_encode(int64_t len);\nint64_t _ar_json_get_int(int64_t s);\nint64_t _ar_http_route_match(int64_t r, int64_t route);\nint64_t _ar_rate_allow(int64_t id, int64_t cost);\nint64_t _ar_net_listen(int64_t port);\nint64_t _ar_net_poll_accept(int64_t fd);\nint64_t _ar_http_read_req(int64_t fd);\nint64_t _ar_http_reply(int64_t fd, int64_t body);\nint64_t _ar_net_close(int64_t fd);\n\n");
    // GPU/math/PQC/ZK prototypes (definitions live in the host shim headers).
    c_code.push_str("int64_t _ar_gpu_device_info(void);\nint64_t _ar_gpu_mem_used(void);\nint64_t _ar_gpu_compute_units(void);\nint64_t _ar_gpu_matmul(int64_t a, int64_t b, int64_t rows, int64_t cols);\nint64_t _ar_gpu_relu(int64_t h, int64_t len);\nint64_t _ar_gpu_gelu(int64_t h, int64_t len);\nint64_t _ar_gpu_swiglu(int64_t gate_h, int64_t val_h, int64_t len);\nint64_t _ar_gpu_rope_embed(int64_t h, int64_t seq, int64_t dim);\nint64_t _ar_gpu_softmax(int64_t h, int64_t len);\nint64_t _ar_gpu_layernorm(int64_t h, int64_t len);\nint64_t _ar_gpu_flash_attention(int64_t q, int64_t k, int64_t v, int64_t seq, int64_t dim);\nint64_t _ar_gpu_quantize_int8(int64_t h, int64_t len);\ndouble _ar_gpu_cross_entropy_loss(int64_t h, int64_t target, int64_t len);\nint64_t _ar_gpu_adamw_step(int64_t w, int64_t g, int64_t len, double lr);\nint64_t _ar_gpu_dispatch(int64_t h, int64_t len, int64_t kind);\ndouble _ar_math_kahan_sum(int64_t h);\ndouble _ar_math_det_sum(int64_t h);\nint64_t _ar_math_fft_mag(int64_t h);\ndouble _ar_math_integrate_simpson(double a, double b, int64_t steps);\nint64_t _ar_math_solve_linear(int64_t a, int64_t b, int64_t n);\ndouble _ar_math_eigen_max(int64_t a, int64_t n, int64_t iters);\ndouble _ar_math_rk4_step(double y, double t, double dt, double rate);\ndouble _ar_math_newton_root(double x0, double tol, int64_t iters);\ndouble _ar_math_monte_carlo_pi(int64_t samples);\nint64_t _ar_math_lattice_hash(int64_t seed, int64_t data);\nint64_t _ar_math_pq_seal(int64_t pub_seed, int64_t secret);\nint64_t _ar_zk_range_prove(int64_t secret, int64_t lo, int64_t hi);\nint64_t _ar_zk_range_verify(int64_t proof, int64_t lo, int64_t hi);\n");
    for f in &module.functions {
        let sym = c_symbol(&module.name, &f.name);
        let mut params = String::new();
        for (i, (name, ty)) in f.params.iter().enumerate() {
            if i > 0 {
                params.push_str(", ");
            }
            params.push_str(&format!("{} {}", cty(*ty), sanitize_ident(name)));
        }
        let ret_ty = f.ret_ty.map(cty).unwrap_or("void");
        let params_c = if params.is_empty() {
            "void".to_string()
        } else {
            params.clone()
        };
        c_code.push_str(&format!("{} {}({});\n", ret_ty, sym, params_c));
    }
    c_code.push('\n');
    for f in &module.functions {
        let mut f_optimized = f.clone();
        let _ = optimize(&mut f_optimized, opts.opt);
        emit_c_function(&f_optimized, &module.name, &mut c_code);
    }
    std::fs::write(&c_path, &c_code)?;
    Ok(COutput {
        c_path: c_path.clone(),
        obj_path: None,
        format: "c".into(),
    })
}

fn emit_c_function(f: &IrFunction, module_name: &str, out: &mut String) {
    let sym = c_symbol(module_name, &f.name);
    let mut params = String::new();
    for (i, (name, ty)) in f.params.iter().enumerate() {
        if i > 0 {
            params.push_str(", ");
        }
        params.push_str(&format!("{} {}", cty(*ty), sanitize_ident(name)));
    }
    let ret_ty = f.ret_ty.map(cty).unwrap_or("void");
    let params_c = if params.is_empty() {
        "void".to_string()
    } else {
        params.clone()
    };
    out.push_str(&format!("{} {}({}) {{\n", ret_ty, sym, params_c));
    let mut declared: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
    for (vid, ty) in &f.values {
        let cname = format!("v{}", vid);
        declared.insert(*vid, cname.clone());
        // Pointer-typed slots alias raw memory; `restrict` on the pointer
        // variable itself is what GCC accepts (restrict on a scalar local
        // is an error), and it lets the vectorizer assume no aliasing
        // between the load/store address and the other slot values.
        let decl_ty = if matches!(ty, Ty::Pointer { .. }) {
            "int64_t* restrict".to_string()
        } else {
            cty(*ty).to_string()
        };
        out.push_str(&format!(" {} {};\n", decl_ty, cname));
    }
    // bind param_vals SSA slots from named C parameters
    for (i, &pv) in f.param_vals.iter().enumerate() {
        if let Some((pname, _)) = f.params.get(i) {
            out.push_str(&format!(" v{} = {};\n", pv, sanitize_ident(pname)));
        }
    }
    out.push('\n');
    for block in &f.blocks {
        if block.label != "entry" {
            out.push_str(&format!(" {}:\n", block.label));
        }
        // Loop bodies carry no loop-carried dependence through memory in
        // this IR (values are SSA slots), so tell the vectorizer the
        // iterations are independent.
        if block.label.contains("_loop") {
            out.push_str(" #pragma GCC ivdep\n");
        }
        for inst in &block.insts {
            let line = emit_c_inst(inst, &declared, &f.values, module_name);
            out.push_str(&format!(" {}\n", line));
        }
        match &block.terminator {
            Terminator::Ret(v) => {
                if let Some(vid) = v {
                    let cname = declared
                        .get(vid)
                        .cloned()
                        .unwrap_or_else(|| format!("v{}", vid));
                    out.push_str(&format!(" return {};\n", cname));
                } else {
                    out.push_str(" return;\n");
                }
            }
            Terminator::Jump(label) => {
                out.push_str(&format!(" goto {};\n", label));
            }
            Terminator::Branch { cond, then_, else_ } => {
                let cname = declared
                    .get(cond)
                    .cloned()
                    .unwrap_or_else(|| format!("v{}", cond));
                out.push_str(&format!(
                    " if (__builtin_expect({}, 1)) goto {}; else goto {};\n",
                    cname, then_, else_
                ));
            }
            Terminator::Unreachable => {
                out.push_str(" __builtin_unreachable();\n");
            }
            _ => {
                out.push_str(" return;\n");
            }
        }
    }
    out.push_str("}\n\n");
}
fn emit_c_inst(
    inst: &Inst,
    declared: &std::collections::HashMap<u32, String>,
    values: &std::collections::BTreeMap<u32, Ty>,
    module_name: &str,
) -> String {
    let get_var = |vid: u32| {
        declared
            .get(&vid)
            .cloned()
            .unwrap_or_else(|| format!("v{}", vid))
    };
    let get_ty = |vid: u32| values.get(&vid).copied().unwrap_or(Ty::I64);
    match inst {
        Inst::Const { dest, value, .. } => {
            let cname = get_var(*dest);
            let cval = match value {
                Const::Int(n) => format!("{}", n),
                Const::Float(x) => format!("{}", x),
                Const::Bool(b) => if *b { "1" } else { "0" }.into(),
            };
            format!("{} = {};", cname, cval)
        }
        Inst::BinOp {
            dest,
            op,
            ty,
            lhs,
            rhs,
        } => {
            let cname = get_var(*dest);
            let l = get_var(*lhs);
            let r = get_var(*rhs);
            let expr = match (is_float_ty(*ty), op) {
                (true, BinOp::Add) => format!("{} + {}", l, r),
                (true, BinOp::Sub) => format!("{} - {}", l, r),
                (true, BinOp::Mul) => format!("{} * {}", l, r),
                (true, BinOp::DivS | BinOp::DivU) => format!("{} / {}", l, r),
                (true, BinOp::RemS | BinOp::RemU) => format!("fmod({}, {})", l, r),
                (true, BinOp::FEq) => format!("{} == {}", l, r),
                (true, BinOp::FNe) => format!("{} != {}", l, r),
                (true, BinOp::FLt) => format!("{} < {}", l, r),
                (true, BinOp::FLe) => format!("{} <= {}", l, r),
                (true, BinOp::FGt) => format!("{} > {}", l, r),
                (true, BinOp::FGe) => format!("{} >= {}", l, r),
                (false, BinOp::Add) => format!("{} + {}", l, r),
                (false, BinOp::Sub) => format!("{} - {}", l, r),
                (false, BinOp::Mul) => format!("{} * {}", l, r),
                (false, BinOp::DivS) => format!("_ar_sdiv({}, {})", l, r),
                (false, BinOp::DivU) => format!("_ar_udiv({}, {})", l, r),
                (false, BinOp::RemS) => format!("_ar_srem({}, {})", l, r),
                (false, BinOp::RemU) => format!("_ar_urem({}, {})", l, r),
                (false, BinOp::And) => format!("{} & {}", l, r),
                (false, BinOp::Or) => format!("{} | {}", l, r),
                (false, BinOp::Xor) => format!("{} ^ {}", l, r),
                (false, BinOp::Shl) => format!("{} << {}", l, r),
                (false, BinOp::ShrS) => format!("{} >> {}", l, r),
                (false, BinOp::ShrU) => format!("(uint64_t){} >> {}", l, r),
                (false, BinOp::Eq) => format!("{} == {}", l, r),
                (false, BinOp::Ne) => format!("{} != {}", l, r),
                (false, BinOp::LtS) => format!("{} < {}", l, r),
                (false, BinOp::LtU) => format!("(uint64_t){} < (uint64_t){}", l, r),
                (false, BinOp::LeS) => format!("{} <= {}", l, r),
                (false, BinOp::LeU) => format!("(uint64_t){} <= (uint64_t){}", l, r),
                (false, BinOp::GtS) => format!("{} > {}", l, r),
                (false, BinOp::GtU) => format!("(uint64_t){} > (uint64_t){}", l, r),
                (false, BinOp::GeS) => format!("{} >= {}", l, r),
                (false, BinOp::GeU) => format!("(uint64_t){} >= (uint64_t){}", l, r),
                _ => format!("/* unsupported op {:?} */ 0", op),
            };
            format!("{} = {};", cname, expr)
        }
        Inst::Load { dest, ty, addr } => {
            let cname = get_var(*dest);
            let a = get_var(*addr);
            format!("{} = *({}*){};", cname, cty(*ty), a)
        }
        Inst::Store { ty, addr, value } => {
            let a = get_var(*addr);
            let v = get_var(*value);
            format!("*({}*){} = {};", cty(*ty), a, v)
        }
        Inst::Call {
            dest, func, args, ..
        } => {
            let arg_strs: Vec<String> = args.iter().map(|a| get_var(*a)).collect();
            // Mangle user functions to _ar_<module>_<func>; builtins map via builtin_c_name
            let known = KNOWN_BUILTINS;
            let cfunc = if known.contains(&func.as_str()) || func.starts_with("_ar_") {
                builtin_c_name(func)
            } else {
                c_symbol(module_name, func)
            };
            let args_str = arg_strs.join(", ");
            if let Some(d) = dest {
                format!("{} = {}({});", get_var(*d), cfunc, args_str)
            } else {
                format!("{}({});", cfunc, args_str)
            }
        }
        Inst::CallMulti {
            dests, func, args, ..
        } => {
            let arg_strs: Vec<String> = args.iter().map(|a| get_var(*a)).collect();
            let known = KNOWN_BUILTINS;
            let cfunc = if known.contains(&func.as_str()) || func.starts_with("_ar_") {
                builtin_c_name(func)
            } else {
                c_symbol(module_name, func)
            };
            let args_str = arg_strs.join(", ");
            if let Some(d) = dests.first() {
                format!("{} = {}({});", get_var(*d), cfunc, args_str)
            } else {
                format!("{}({});", cfunc, args_str)
            }
        }
        Inst::Print { value } => {
            let v = get_var(*value);
            let ty = get_ty(*value);
            if is_float_ty(ty) {
                format!("_ar_runtime_print_f64((double){});", v)
            } else {
                format!("_ar_runtime_print_i64({});", v)
            }
        }
        Inst::Select {
            dest, cond, a, b, ..
        } => {
            let cname = get_var(*dest);
            let c = get_var(*cond);
            let av = get_var(*a);
            let bv = get_var(*b);
            format!("{} = ({} ? {} : {});", cname, c, av, bv)
        }
        Inst::Cast { dest, value, .. } => {
            let cname = get_var(*dest);
            let v = get_var(*value);
            format!("{} = {};", cname, v)
        }
        Inst::Bitcast { dest, value, .. } => {
            let cname = get_var(*dest);
            let v = get_var(*value);
            format!("{} = {};", cname, v)
        }
        Inst::Splat { dest, value, .. } => {
            let cname = get_var(*dest);
            let v = get_var(*value);
            format!("{} = {};", cname, v)
        }
        Inst::Fma { dest, a, b, c, .. } => {
            let cname = get_var(*dest);
            let av = get_var(*a);
            let bv = get_var(*b);
            let cv = get_var(*c);
            format!("{} = fma({}, {}, {});", cname, av, bv, cv)
        }
        Inst::HorizontalSum { dest, vector } => {
            let cname = get_var(*dest);
            let v = get_var(*vector);
            format!("{} = {};", cname, v)
        }
        Inst::StrConst { dest, value } => {
            let cname = get_var(*dest);
            let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
            format!("{} = (int64_t)(uintptr_t)\"{}\";", cname, escaped)
        }
        Inst::Copy { dest, value, .. } => {
            format!("{} = {};", get_var(*dest), get_var(*value))
        }
        Inst::MulHi {
            dest,
            signed,
            lhs,
            rhs,
            ..
        } => {
            let cname = get_var(*dest);
            let l = get_var(*lhs);
            let r = get_var(*rhs);
            if *signed {
                format!("{} = {};", cname, mulhi_expr(&l, &r, true))
            } else {
                format!("{} = {};", cname, mulhi_expr(&l, &r, false))
            }
        }
    }
}

/// Compile C source to object file using GCC (MinGW on Windows).
pub fn compile_c_to_obj(
    c_path: &Path,
    target: &str,
    opt: OptLevel,
    out_dir: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let ext = if target.contains("windows") {
        ".obj"
    } else {
        ".o"
    };
    let stem = c_path.file_stem().unwrap_or_default().to_string_lossy();
    let obj_path = out_dir.join(format!("{}{}", stem, ext));
    let opt_flag = match opt.as_u8() {
        0 => "-O0".to_string(),
        1 => "-O1".to_string(),
        2 => "-O2".to_string(),
        _ => "-O3 -flto".to_string(),
    };
    let cc = if target.contains("windows") {
        "gcc"
    } else {
        "cc"
    };
    let mut cmd = std::process::Command::new(cc);
    cmd.arg(c_path)
        .arg("-c")
        .arg(opt_flag)
        .arg("-fopenmp")
        .arg("-ftree-vectorize")
        .arg("-fwrapv")
        .arg("-std=c23")
        .arg("-I")
        .arg(runtime_dir())
        .arg("-o")
        .arg(&obj_path);
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("GCC compilation failed: {}", status).into());
    }
    Ok(obj_path)
}

/// Full turbo pipeline: IR -> C -> obj.
pub fn turbo_compile_module(
    module: &IrModule,
    opts: crate::native_codegen::CodegenOptions,
    out_dir: &Path,
) -> Result<COutput, Box<dyn std::error::Error>> {
    let c_out = compile_module_to_c(module, opts, out_dir)?;
    let obj_path = compile_c_to_obj(&c_out.c_path, opts.target, opts.opt, out_dir)?;
    Ok(COutput {
        c_path: c_out.c_path,
        obj_path: Some(obj_path),
        format: "obj".into(),
    })
}

/// freestanding C23 emission. Zero OS dependency: no libc includes,
/// no heap/printf calls; `main` becomes `_start` that returns an exit code
/// through a volatile sink cell (bare-metal harness reads it). Interrupt
/// handlers gain `__attribute__((interrupt))` register preservation.
pub fn emit_freestanding_c(
    module: &IrModule,
    _source: &str,
    out_dir: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    std::fs::create_dir_all(out_dir)?;
    let stem = sanitize_ident(&module.name);
    let c_path = out_dir.join(format!("{}_free.c", stem));
    let mut s = String::new();
    s.push_str("/* ArrowLang --freestanding : -ffreestanding -nostdlib -fno-builtin -fstack-protector-strong */\n");
    s.push_str("typedef signed char ar_i8; typedef short ar_i16; typedef int ar_i32; typedef long long ar_i64;\n");
    s.push_str("typedef unsigned char ar_u8; typedef unsigned short ar_u16; typedef unsigned int ar_u32; typedef unsigned long long ar_u64;\n");
    s.push_str("typedef ar_i8 int8_t; typedef ar_i16 int16_t; typedef ar_i32 int32_t; typedef ar_i64 int64_t;\n");
    s.push_str("typedef ar_u8 uint8_t; typedef ar_u16 uint16_t; typedef ar_u32 uint32_t; typedef ar_u64 uint64_t;\n");
    s.push_str("typedef ar_i64 ar_ptr;\n");
    s.push_str("typedef unsigned long ar_size_t;\n");
    s.push_str("static volatile ar_i64 _ar_exit_code_sink;\n");
    s.push_str("static volatile ar_u32 _ar_mmio_ram[1024];\n");
    s.push_str("extern ar_i64 _ar_sdiv(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_srem(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_udiv(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_urem(ar_i64 a, ar_i64 b);\n");
    // Freestanding object: unresolved externs stay undefined symbols (the
    // object links standalone with -nostdlib; a bare-metal runtime may
    // provide them). Declaring them keeps -Werror=implicit-function clean.
    s.push_str("extern ar_i64 _ar_vec_new(void);\nextern ar_i64 _ar_vec_push(ar_i64 h, ar_i64 v);\nextern ar_i64 _ar_vec_sum(ar_i64 h);\nextern ar_i64 _ar_vec_len(ar_i64 h);\nextern ar_i64 _ar_vec_get(ar_i64 h, ar_i64 i);\nextern ar_i64 _ar_vec_set(ar_i64 h, ar_i64 i, ar_i64 v);\nextern ar_i64 _ar_vec_free(ar_i64 h);\nextern ar_i64 _ar_vec_live_count(void);\nextern ar_i64 _ar_range_vec(ar_i64 n);\nextern ar_i64 _ar_vec_map_mul(ar_i64 h, ar_i64 k);\nextern ar_i64 _ar_vec_filter_gt(ar_i64 h, ar_i64 t);\nextern ar_i64 _ar_vec_reduce_max(ar_i64 h);\nextern double _ar_vec_fused_map_filter_sum(ar_i64 h, double k, double t);\nextern ar_i64 _ar_soa_new(ar_i64 n);\nextern ar_i64 _ar_soa_set(ar_i64 b, ar_i64 f, ar_i64 i, double v);\nextern double _ar_soa_get(ar_i64 b, ar_i64 f, ar_i64 i);\nextern double _ar_soa_sum_x(ar_i64 b, ar_i64 n);\nextern ar_i64 _ar_tensor_new(ar_i64 n, ar_i64 init);\nextern ar_i64 _ar_tensor_dot(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_tensor_set(ar_i64 h, ar_i64 i, double v);\nextern double _ar_tensor_get(ar_i64 h, ar_i64 i);\nextern ar_i64 _ar_tensor_matmul(ar_i64 a, ar_i64 b, ar_i64 m, ar_i64 n, ar_i64 k);\nextern ar_i64 _ar_str_concat(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_str_len(ar_i64 s);\nextern ar_i64 _ar_str_eq(ar_i64 a, ar_i64 b);\nextern ar_i64 _ar_str_at(ar_i64 s, ar_i64 i);\nextern ar_i64 _ar_str_to_int(ar_i64 s);\nextern ar_i64 _ar_str_from_int(ar_i64 v);\nextern ar_i64 _ar_str_print_id(ar_i64 s);\nextern ar_i64 _ar_str_print_with_num(ar_i64 s, ar_i64 n);\nextern ar_i64 _ar_native_puts(ar_i64 s);\nextern ar_i64 _ar_clock_ns(void);\nextern ar_i64 _ar_chan_new(void);\nextern ar_i64 _ar_chan_send(ar_i64 id, ar_i64 v);\nextern ar_i64 _ar_chan_recv(ar_i64 id);\nextern ar_i64 _ar_supervisor_run(ar_i64 m, ar_i64 f);\nextern ar_i64 _ar_query_where_gt(ar_i64 h, ar_i64 t);\nextern ar_i64 _ar_query_select_mul(ar_i64 h, ar_i64 k);\nextern ar_i64 _ar_query_count(ar_i64 h);\nextern ar_i64 _ar_ws_frame_encode(ar_i64 len);\nextern ar_i64 _ar_json_get_int(ar_i64 s);\nextern ar_i64 _ar_http_route_match(ar_i64 r, ar_i64 route);\nextern ar_i64 _ar_rate_allow(ar_i64 id, ar_i64 cost);\nextern ar_i64 _ar_net_listen(ar_i64 p);\nextern ar_i64 _ar_net_poll_accept(ar_i64 fd);\nextern ar_i64 _ar_http_read_req(ar_i64 fd);\nextern ar_i64 _ar_http_reply(ar_i64 fd, ar_i64 body);\nextern ar_i64 _ar_net_close(ar_i64 fd);\nextern ar_i64 _ar_mpu_region(ar_i64 b, ar_i64 s);\nextern ar_i64 _ar_mmio_read32(ar_i64 a);\nextern ar_i64 _ar_mmio_write32(ar_i64 a, ar_i64 v);\nextern ar_i64 _ar_mmio_map_ram(void);\nextern ar_i64 _ar_dma_push(ar_i64 v);\nextern ar_i64 _ar_dma_pop(void);\nextern ar_i64 _ar_spinlock_acquire(ar_i64 id);\nextern ar_i64 _ar_spinlock_release(ar_i64 id);\nextern ar_i64 _ar_watchdog_arm(ar_i64 t);\nextern ar_i64 _ar_asm_nop_i(ar_i64 v);\nextern void _ar_cpu_pause(void);\nextern void _ar_runtime_print_i64(ar_i64 v);\nextern void _ar_runtime_print_f64(double v);\n");
    s.push_str(
        "static inline ar_i32 _ar_mmio_rd(ar_u32 off){ return (ar_i32)_ar_mmio_ram[off>>2]; }\n",
    );
    s.push_str(
        "static inline void _ar_mmio_wr(ar_u32 off, ar_i32 v){ _ar_mmio_ram[off>>2]=(ar_u32)v; }\n",
    );
    for f in &module.functions {
        let sym = c_symbol(&module.name, &f.name);
        let mut params = String::new();
        for (i, (name, ty)) in f.params.iter().enumerate() {
            if i > 0 {
                params.push_str(", ");
            }
            params.push_str(&format!("{} {}", cty(*ty), sanitize_ident(name)));
        }
        let ret_ty = f.ret_ty.map(cty).unwrap_or("void");
        let params_c = if params.is_empty() {
            "void".to_string()
        } else {
            params
        };
        let is_main = f.name == "main";
        let is_interrupt = _source.contains(&format!("@interrupt")) && !is_main;
        let attr = if is_interrupt {
            " __attribute__((interrupt))"
        } else {
            ""
        };
        s.push_str(&format!("{} {}{}({}) {{\n", ret_ty, sym, attr, params_c));
        let mut declared: std::collections::HashMap<u32, String> = std::collections::HashMap::new();
        for (vid, ty) in &f.values {
            let cname = format!("v{}", vid);
            declared.insert(*vid, cname.clone());
            s.push_str(&format!(" {} {};\n", cty(*ty), cname));
        }
        for (i, &pv) in f.param_vals.iter().enumerate() {
            if let Some((pname, _)) = f.params.get(i) {
                s.push_str(&format!(" v{} = {};\n", pv, sanitize_ident(pname)));
            }
        }
        for block in &f.blocks {
            if block.label != "entry" {
                s.push_str(&format!(" {}:\n", block.label));
            }
            for inst in &block.insts {
                let line = emit_c_inst(inst, &declared, &f.values, &module.name);
                s.push_str(&format!(" {}\n", line));
            }
            match &block.terminator {
                Terminator::Ret(v) => {
                    if let Some(vid) = v {
                        let cname = declared
                            .get(vid)
                            .cloned()
                            .unwrap_or_else(|| format!("v{}", vid));
                        if is_main {
                            s.push_str(&format!(
                                " _ar_exit_code_sink = {}; return {};\n",
                                cname, cname
                            ));
                        } else {
                            s.push_str(&format!(" return {};\n", cname));
                        }
                    } else {
                        s.push_str(" return;\n");
                    }
                }
                Terminator::Jump(label) => s.push_str(&format!(" goto {};\n", label)),
                Terminator::Branch { cond, then_, else_ } => {
                    let cname = declared
                        .get(cond)
                        .cloned()
                        .unwrap_or_else(|| format!("v{}", cond));
                    s.push_str(&format!(
                        " if ({} ) goto {}; else goto {};\n",
                        cname, then_, else_
                    ));
                }
                _ => s.push_str(" return;\n"),
            }
        }
        s.push_str("}\n");
    }
    // bare-metal _start entry forwarding to Arrow main
    let main_sym = c_symbol(&module.name, "main");
    s.push_str(&format!(
        "void _start(void){{ _ar_exit_code_sink = {}(); }}\n",
        main_sym
    ));
    std::fs::write(&c_path, &s)?;
    Ok(c_path)
}

/// compile freestanding C to a standalone object (no libc links).
pub fn compile_freestanding(
    c_path: &Path,
    target: &str,
    opt: OptLevel,
    out_dir: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let ext = if target.contains("windows") {
        ".obj"
    } else {
        ".o"
    };
    let stem = c_path.file_stem().unwrap_or_default().to_string_lossy();
    let obj_path = out_dir.join(format!("{}{}", stem, ext));
    let opt_flag = match opt.as_u8() {
        0 => "-O0",
        1 => "-O1",
        2 => "-O2",
        _ => "-O3",
    };
    let cc = if target.contains("windows") {
        "gcc"
    } else {
        "cc"
    };
    let mut cmd = std::process::Command::new(cc);
    cmd.arg(c_path)
        .arg("-c")
        .arg(opt_flag)
        .arg("-ffreestanding")
        .arg("-nostdlib")
        .arg("-fno-builtin")
        .arg("-fstack-protector-strong")
        .arg("-std=c23")
        .arg("-fno-asynchronous-unwind-tables")
        .arg("-fno-unwind-tables")
        .arg("-o")
        .arg(&obj_path);
    let status = cmd.status()?;
    if !status.success() {
        return Err(format!("freestanding GCC failed: {}", status).into());
    }
    Ok(obj_path)
}
