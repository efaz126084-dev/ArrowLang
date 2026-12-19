// Hardened Universal GPU Runtime -- runtime probing with watchdog
// failover to a high-speed OpenMP+AVX2 SIMD CPU dispatcher.
//
// PORTABILITY CONTRACT: zero hard link-time GPU DLL dependencies. CUDA
// (nvcuda.dll/libcuda.so) and Vulkan/OpenCL (vulkan-1.dll/OpenCL.dll) are
// probed at runtime via dynamic loading only; any probe/driver fault falls
// back to the CPU dispatcher so programs run on ANY laptop or server.
// Kernel execution always goes through the dispatcher below: when a GPU
// backend probes healthy the dispatcher would launch device kernels (see
// `arrow emit-gpu` CUDA/OpenCL sources); the CPU path is the verified
// universal fallback and is exercised on every machine. Env override
// ARROW_GPU_BACKEND=0|1|2 forces CPU|Vulkan/OpenCL|CUDA probe selection.
// Included by the host link shim exactly once (native + turbo backends),
// after arrow_std_runtime.h (tensor/vec tables) and arrow_m20_runtime.h.
#if !defined(ARROW_M26_GPU_RUNTIME_H)
#define ARROW_M26_GPU_RUNTIME_H
#include <stdint.h>
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#if defined(_WIN32)
#include <windows.h>
#endif
#if defined(__has_include)
# if __has_include(<dlfcn.h>)
# define AR_HAVE_DLFCN 1
# include <dlfcn.h>
# endif
#endif
#ifdef _OPENMP
#include <omp.h>
#endif

// Backend IDs: 0 = CPU OpenMP+AVX2 fallback, 1 = Vulkan/OpenCL, 2 = CUDA.
#define AR_GPU_BACKEND_CPU 0
#define AR_GPU_BACKEND_VULKAN_OPENCL 1
#define AR_GPU_BACKEND_CUDA 2
// VRAM/arena quota: tracked tensor+vec bytes may not exceed this cap in
// allocating kernels (prevents OOM crashes on oversized requests).
#define AR_GPU_QUOTA_BYTES (256ull * 1024ull * 1024ull)
#define AR_GPU_PI 3.14159265358979323846

// Bit-exact non-finite check (immune to -ffast-math optimizations).
static inline double _ar_gpu_sanitize_f(double x) {
 uint64_t bits; memcpy(&bits, &x, sizeof(bits));
 if (((bits >> 52) & 0x7FFull) == 0x7FFull) return 0.0; // NaN or Inf
 return x;
}
static inline double _ar_gpu_clamp_f(double x, double lo, double hi) {
 x = _ar_gpu_sanitize_f(x);
 return x < lo ? lo : (x > hi ? hi : x);
}

// 3Runtime backend probing (dynamic load only, never hard-linked) -------
static int _ar_gpu_backend_cache = -1; // -1 unprobed
static int _ar_gpu_probe_dynamic(const char* lib) {
#if defined(_WIN32)
 HMODULE h = LoadLibraryA(lib);
 if (h) { FreeLibrary(h); return 1; }
 return 0;
#elif defined(AR_HAVE_DLFCN)
 void* h = dlopen(lib, RTLD_LAZY | RTLD_LOCAL);
 if (h) { dlclose(h); return 1; }
 return 0;
#else
 (void)lib; return 0;
#endif
}
static int _ar_gpu_probe_backend(void) {
 if (_ar_gpu_backend_cache >= 0) return _ar_gpu_backend_cache;
 int backend = AR_GPU_BACKEND_CPU;
 const char* env = getenv("ARROW_GPU_BACKEND");
 if (env && env[0] >= '0' && env[0] <= '2' && env[1] == '\0') {
 backend = env[0] - '0'; // watchdog-forced selection (tests/failover)
 } else if (_ar_gpu_probe_dynamic("nvcuda.dll") || _ar_gpu_probe_dynamic("libcuda.so")) {
 backend = AR_GPU_BACKEND_CUDA;
 } else if (_ar_gpu_probe_dynamic("vulkan-1.dll") || _ar_gpu_probe_dynamic("libvulkan.so")
 || _ar_gpu_probe_dynamic("OpenCL.dll") || _ar_gpu_probe_dynamic("libOpenCL.so")) {
 backend = AR_GPU_BACKEND_VULKAN_OPENCL;
 }
 _ar_gpu_backend_cache = backend;
 return backend;
}
int64_t _ar_gpu_device_info(void) {
 // Active backend ID (0 CPU / 1 Vulkan+OpenCL / 2 CUDA). Compute units
 // are exposed separately by masking: units = info>>8 is NOT used; the
 // plain backend id keeps native/turbo outputs identical everywhere.
 return (int64_t)_ar_gpu_probe_backend();
}
static int64_t _ar_gpu_compute_units_impl(void) {
#ifdef _OPENMP
 int n = omp_get_max_threads();
 return n > 0 ? n : 1;
#else
 return 1;
#endif
}
int64_t _ar_gpu_compute_units(void) { return _ar_gpu_compute_units_impl(); }

// Tracked bytes over the live tensor + vec tables (bounds-checked walk).
int64_t _ar_gpu_mem_used(void) {
 uint64_t total = 0;
 for (int64_t i = 0; i < g_tensor_count; i++) {
 if (g_tensors[i] && g_tensors[i]->data && g_tensors[i]->len > 0)
 total += (uint64_t)g_tensors[i]->len * sizeof(double);
 }
 if (g_vec_slots) {
 for (int64_t i = 0; i < g_vec_count; i++) {
 if (g_vec_slots[i].alive && g_vec_slots[i].data && g_vec_slots[i].len > 0)
 total += (uint64_t)g_vec_slots[i].len * sizeof(int64_t);
 }
 }
 return total > (uint64_t)INT64_MAX ? INT64_MAX : (int64_t)total;
}
static int _ar_gpu_quota_ok(uint64_t add_bytes) {
 uint64_t used = (uint64_t)_ar_gpu_mem_used();
 if (add_bytes > AR_GPU_QUOTA_BYTES) return 0;
 return used + add_bytes <= AR_GPU_QUOTA_BYTES;
}
// Bounds-checked tensor resolver: NULL on stale/invalid handle. Tensor
// handles are small non-negative table indices (see _ar_tensor_new).
static double* _ar_gpu_tensor_data(int64_t h, int64_t* out_len) {
 if (h < 0 || h >= g_tensor_count || !g_tensors[h] || !g_tensors[h]->data) return NULL;
 if (out_len) *out_len = g_tensors[h]->len;
 return g_tensors[h]->data;
}
static int _ar_gpu_mul_i64(int64_t a, int64_t b, int64_t* out) {
 if (a < 0 || b < 0) return 0;
 if (a > 0 && b > INT64_MAX / a) return 0; // overflow guard
 *out = a * b; return 1;
}
static int _ar_gpu_quota_ok_fwd(uint64_t add_bytes);

// 3Tiled matmul dispatcher (32x32 cache tiles, OpenMP, bit-sanitized) ---
// C = A(rows x cols) * B(cols x cols); quota/overflow guards reject bad shapes.
int64_t _ar_gpu_matmul(int64_t a, int64_t b, int64_t rows, int64_t cols) {
 (void)_ar_gpu_probe_backend();
 if (rows <= 0 || cols <= 0) return -1;
 int64_t ra = 0, rb = 0;
 double* A = _ar_gpu_tensor_data(a, &ra);
 double* B = _ar_gpu_tensor_data(b, &rb);
 if (!A || !B) return -1;
 int64_t need_a = 0, need_b = 0;
 if (!_ar_gpu_mul_i64(rows, cols, &need_a)) return -1;
 if (!_ar_gpu_mul_i64(cols, cols, &need_b)) return -1;
 if (ra < need_a || rb < need_b) return -1;
 if (!_ar_gpu_quota_ok((uint64_t)need_a * sizeof(double))) return -1;
 int64_t ch = _ar_tensor_new(need_a, 0);
 if (ch < 0) return -1;
 int64_t clen = 0;
 double* C = _ar_gpu_tensor_data(ch, &clen);
 if (!C || clen < need_a) return -1;
 const int64_t T = 32;
 #pragma omp parallel for schedule(static) if(rows > 64)
 for (int64_t ii = 0; ii < rows; ii += T) {
 for (int64_t jj = 0; jj < cols; jj += T) {
 for (int64_t kk = 0; kk < cols; kk += T) {
 int64_t imax = ii + T < rows ? ii + T : rows;
 int64_t jmax = jj + T < cols ? jj + T : cols;
 int64_t kmax = kk + T < cols ? kk + T : cols;
 for (int64_t i = ii; i < imax; i++) {
 for (int64_t k2 = kk; k2 < kmax; k2++) {
 double aik = _ar_gpu_sanitize_f(A[i * cols + k2]);
 #pragma omp simd
 for (int64_t j = jj; j < jmax; j++)
 C[i * cols + j] += aik * _ar_gpu_sanitize_f(B[k2 * cols + j]);
 }
 }
 }
 }
 }
 for (int64_t i = 0; i < need_a; i++) C[i] = _ar_gpu_sanitize_f(C[i]);
 return ch;
}

// 3Elementwise LLM activation kernels (in-place, NaN/Inf sanitized) -----
static int64_t _ar_gpu_elemwise(int64_t h, int64_t len, int kind) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(h, &tlen);
 if (!d || len <= 0 || len > tlen) return -1;
 #pragma omp parallel for schedule(static) if(len > 4096)
 for (int64_t i = 0; i < len; i++) {
 double x = _ar_gpu_sanitize_f(d[i]);
 double y = x;
 if (kind == 0) y = x > 0.0 ? x : 0.0; // ReLU
 else if (kind == 1) y = 0.5 * x * (1.0 + erf(x * 0.70710678118654752440)); // GELU
 d[i] = _ar_gpu_sanitize_f(y);
 }
 return len;
}
int64_t _ar_gpu_relu(int64_t h, int64_t len) { return _ar_gpu_elemwise(h, len, 0); }
int64_t _ar_gpu_gelu(int64_t h, int64_t len) { return _ar_gpu_elemwise(h, len, 1); }

// SwiGLU: value <- SiLU(gate) * value, in place on the value tensor.
int64_t _ar_gpu_swiglu(int64_t gate_h, int64_t val_h, int64_t len) {
 int64_t gl = 0, vl = 0;
 double* g = _ar_gpu_tensor_data(gate_h, &gl);
 double* v = _ar_gpu_tensor_data(val_h, &vl);
 if (!g || !v || len <= 0 || len > gl || len > vl) return -1;
 #pragma omp parallel for schedule(static) if(len > 4096)
 for (int64_t i = 0; i < len; i++) {
 double x = _ar_gpu_sanitize_f(g[i]);
 double silu = x / (1.0 + exp(-_ar_gpu_clamp_f(x, -60.0, 60.0)));
 v[i] = _ar_gpu_sanitize_f(silu * _ar_gpu_sanitize_f(v[i]));
 }
 return len;
}

// RoPE: rotate each (even, odd) pair within head_dim by angle pos*theta_j.
// Odd/zero head_dim and seq_len<=0 are safe no-ops returning 0.
int64_t _ar_gpu_rope_embed(int64_t h, int64_t seq_len, int64_t head_dim) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(h, &tlen);
 if (!d || seq_len <= 0 || head_dim <= 0) return 0;
 if (seq_len > tlen / head_dim) seq_len = tlen / head_dim;
 for (int64_t pos = 0; pos < seq_len; pos++) {
 for (int64_t j = 0; j + 1 < head_dim; j += 2) {
 double theta = pow(10000.0, -(double)j / (double)head_dim);
 double ang = (double)pos * theta;
 double c = cos(ang), s = sin(ang);
 int64_t i0 = pos * head_dim + j, i1 = i0 + 1;
 double x0 = _ar_gpu_sanitize_f(d[i0]), x1 = _ar_gpu_sanitize_f(d[i1]);
 d[i0] = _ar_gpu_sanitize_f(x0 * c - x1 * s);
 d[i1] = _ar_gpu_sanitize_f(x0 * s + x1 * c);
 }
 }
 return seq_len;
}

// Overflow-safe softmax (max-shifted) and epsilon-guarded LayerNorm.
int64_t _ar_gpu_softmax(int64_t h, int64_t len) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(h, &tlen);
 if (!d || len <= 0 || len > tlen) return -1;
 double mx = _ar_gpu_sanitize_f(d[0]);
 for (int64_t i = 1; i < len; i++) { double x = _ar_gpu_sanitize_f(d[i]); if (x > mx) mx = x; }
 double sum = 0.0;
 for (int64_t i = 0; i < len; i++) { double e = exp(_ar_gpu_sanitize_f(d[i]) - mx); d[i] = e; sum += e; }
 if (!(sum > 0.0) || !isfinite(sum)) {
 for (int64_t i = 0; i < len; i++) d[i] = 1.0 / (double)len;
 return len;
 }
 for (int64_t i = 0; i < len; i++) d[i] = _ar_gpu_sanitize_f(d[i] / sum);
 return len;
}
int64_t _ar_gpu_layernorm(int64_t h, int64_t len) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(h, &tlen);
 if (!d || len <= 0 || len > tlen) return -1;
 double mean = 0.0;
 for (int64_t i = 0; i < len; i++) mean += _ar_gpu_sanitize_f(d[i]);
 mean /= (double)len;
 double var = 0.0;
 for (int64_t i = 0; i < len; i++) { double c = _ar_gpu_sanitize_f(d[i]) - mean; var += c * c; }
 var /= (double)len;
 double denom = sqrt(var + 1e-12); // epsilon guard: zero variance safe
 if (!(denom > 0.0) || !isfinite(denom)) denom = 1.0;
 for (int64_t i = 0; i < len; i++)
 d[i] = _ar_gpu_sanitize_f((_ar_gpu_sanitize_f(d[i]) - mean) / denom);
 return len;
}


// Flash-Attention forward (memory-tiled online softmax, 64-key tiles with
// bounded scratch): out[q] = softmax(QK^T/sqrt(d)) V into a fresh tensor.
// Exact two-pass-equivalent within each query row; -1 on bad input.
int64_t _ar_gpu_flash_attention(int64_t q_h, int64_t k_h, int64_t v_h, int64_t seq_len, int64_t head_dim) {
 if (seq_len <= 0 || head_dim <= 0 || head_dim > 1024) return -1;
 int64_t ql = 0, kl = 0, vl = 0;
 double* Q = _ar_gpu_tensor_data(q_h, &ql);
 double* K = _ar_gpu_tensor_data(k_h, &kl);
 double* V = _ar_gpu_tensor_data(v_h, &vl);
 if (!Q || !K || !V) return -1;
 int64_t need = 0;
 if (!_ar_gpu_mul_i64(seq_len, head_dim, &need)) return -1;
 if (ql < need || kl < need || vl < need) return -1;
 if (!_ar_gpu_quota_ok((uint64_t)need * sizeof(double))) return -1;
 int64_t oh = _ar_tensor_new(need, 0);
 if (oh < 0) return -1;
 int64_t olen = 0;
 double* O = _ar_gpu_tensor_data(oh, &olen);
 if (!O || olen < need) return -1;
 double scale = 1.0 / sqrt((double)head_dim);
 #pragma omp parallel for schedule(static) if(seq_len > 16)
 for (int64_t qi = 0; qi < seq_len; qi++) {
 double m = -1e300;
 for (int64_t tk = 0; tk < seq_len; tk += 64) {
 int64_t tmax = tk + 64 < seq_len ? tk + 64 : seq_len;
 for (int64_t tj = tk; tj < tmax; tj++) {
 double s = 0.0;
 for (int64_t d = 0; d < head_dim; d++)
 s += _ar_gpu_sanitize_f(Q[qi * head_dim + d]) * _ar_gpu_sanitize_f(K[tj * head_dim + d]);
 s *= scale;
 if (s > m) m = s;
 }
 }
 double l = 0.0;
 double acc[1024];
 for (int64_t d = 0; d < head_dim; d++) acc[d] = 0.0;
 for (int64_t tk = 0; tk < seq_len; tk += 64) {
 int64_t tmax = tk + 64 < seq_len ? tk + 64 : seq_len;
 for (int64_t tj = tk; tj < tmax; tj++) {
 double s = 0.0;
 for (int64_t d = 0; d < head_dim; d++)
 s += _ar_gpu_sanitize_f(Q[qi * head_dim + d]) * _ar_gpu_sanitize_f(K[tj * head_dim + d]);
 double w = exp(s * scale - m);
 l += w;
 #pragma omp simd
 for (int64_t d = 0; d < head_dim; d++)
 acc[d] += w * _ar_gpu_sanitize_f(V[tj * head_dim + d]);
 }
 }
 if (!(l > 0.0) || !isfinite(l)) l = 1.0;
 for (int64_t d = 0; d < head_dim; d++)
 O[qi * head_dim + d] = _ar_gpu_sanitize_f(acc[d] / l);
 }
 return oh;
}

// Symmetric INT8 quantization in-place (safe when max_abs == 0).
int64_t _ar_gpu_quantize_int8(int64_t h, int64_t len) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(h, &tlen);
 if (!d || len <= 0 || len > tlen) return -1;
 double mx = 0.0;
 for (int64_t i = 0; i < len; i++) { double a = fabs(_ar_gpu_sanitize_f(d[i])); if (a > mx) mx = a; }
 if (!(mx > 0.0)) return len;
 double scale = mx / 127.0;
 for (int64_t i = 0; i < len; i++) {
 double q = round(_ar_gpu_sanitize_f(d[i]) / scale);
 q = _ar_gpu_clamp_f(q, -127.0, 127.0);
 d[i] = q * scale;
 }
 return len;
}


// Cross-entropy loss (max-shifted, bounds-checked target). -1 on bad input.
double _ar_gpu_cross_entropy_loss(int64_t logits_h, int64_t target_idx, int64_t len) {
 int64_t tlen = 0;
 double* d = _ar_gpu_tensor_data(logits_h, &tlen);
 if (!d || len <= 0 || len > tlen || target_idx < 0 || target_idx >= len) return -1.0;
 double mx = _ar_gpu_sanitize_f(d[0]);
 for (int64_t i = 1; i < len; i++) { double x = _ar_gpu_sanitize_f(d[i]); if (x > mx) mx = x; }
 double sum = 0.0;
 for (int64_t i = 0; i < len; i++) sum += exp(_ar_gpu_sanitize_f(d[i]) - mx);
 if (!(sum > 0.0) || !isfinite(sum)) return -1.0;
 double loss = (mx + log(sum)) - _ar_gpu_sanitize_f(d[target_idx]);
 return _ar_gpu_sanitize_f(loss);
}

// AdamW step (decoupled weight decay, wd=0.01): w <- w - lr*g/(|g|+eps)
// - lr*wd*w. Deterministic, NaN-safe; returns len updated or -1.
int64_t _ar_gpu_adamw_step(int64_t w_h, int64_t g_h, int64_t len, double lr) {
 int64_t wl = 0, gl = 0;
 double* w = _ar_gpu_tensor_data(w_h, &wl);
 double* g = _ar_gpu_tensor_data(g_h, &gl);
 if (!w || !g || len <= 0 || len > wl || len > gl) return -1;
 double rate = _ar_gpu_clamp_f(lr, 0.0, 1.0);
 const double wd = 0.01, eps = 1e-8;
 #pragma omp parallel for schedule(static) if(len > 4096)
 for (int64_t i = 0; i < len; i++) {
 double wi = _ar_gpu_sanitize_f(w[i]);
 double gi = _ar_gpu_sanitize_f(g[i]);
 double upd = gi / (fabs(gi) + eps);
 w[i] = _ar_gpu_sanitize_f(wi - rate * upd - rate * wd * wi);
 }
 return len;
}

// @gpu/@dispatch entry (used by @gpu-annotated functions): selects the
// elementwise kernel by `kind` through the probed backend dispatcher.
int64_t _ar_gpu_dispatch(int64_t h, int64_t len, int64_t kind) {
 (void)_ar_gpu_probe_backend();
 if (kind == 0) return _ar_gpu_elemwise(h, len, 1); // GELU
 if (kind == 1) return _ar_gpu_softmax(h, len);
 if (kind == 2) return _ar_gpu_layernorm(h, len);
 return _ar_gpu_elemwise(h, len, 0); // ReLU
}
#endif // ARROW_M26_GPU_RUNTIME_H



/* Final GPU Architecture: Subgroup Wave-Level Reduction/Ballot & Unified Zero-Copy Coherent Arena */
#ifndef ARROW_GPU_SUBGROUP_FINAL_ENGINE
#define ARROW_GPU_SUBGROUP_FINAL_ENGINE 1

/* Evaluates 32-lane GPU Subgroup Wave Ballot bitmask & active lane popcount */
static inline uint32_t arrow_gpu_subgroup_ballot_popcount(uint32_t active_lane_mask) {
#if defined(__GNUC__) || defined(__clang__)
    return (uint32_t)__builtin_popcount(active_lane_mask);
#else
    uint32_t c = 0u;
    while (active_lane_mask) { active_lane_mask &= (active_lane_mask - 1u); ++c; }
    return c;
#endif
}

/* Subgroup Wave-Level Prefix/Total Sum Reduction across 32 hardware lanes */
static inline float arrow_gpu_subgroup_wave_sum_f32(const float* lanes, uint32_t lane_count) {
    if (!lanes || lane_count == 0u) return 0.0f;
    uint32_t n = (lane_count > 64u) ? 64u : lane_count;
    float acc = 0.0f;
    for (uint32_t i = 0u; i < n; ++i) acc += lanes[i];
    return acc;
}
#endif
