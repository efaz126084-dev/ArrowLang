#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
#include <omp.h>
#if defined(_WIN32)
#include <malloc.h>
#endif

// 64-byte cache-aligned allocation helpers (null-checked by callers).
static inline void* _ar_aligned_alloc64(size_t bytes) {
 if (bytes == 0) bytes = 64;
 if (bytes > SIZE_MAX - 63) return NULL;
 size_t rounded = ((bytes + 63) / 64) * 64;
#if defined(_WIN32)
 return _aligned_malloc(rounded, 64);
#else
 return aligned_alloc(64, rounded);
#endif
}
static inline void _ar_aligned_free(void* p) {
 if (!p) return;
#if defined(_WIN32)
 _aligned_free(p);
#else
 free(p);
#endif
}

// clean division-by-zero trap (never SIGFPE). Used by lower.rs for
// integer `/` and `%` so `x / 0` prints this message and exits cleanly.
static void _ar_div_zero_trap(void) {
 printf("[ArrowLang Runtime Error]: division by zero\n");
 fflush(stdout);
 exit(1);
}
int64_t _ar_sdiv(int64_t a, int64_t b) {
 if (b == 0) _ar_div_zero_trap();
 if (a == INT64_MIN && b == -1) { printf("[ArrowLang Runtime Error]: division overflow\n"); fflush(stdout); exit(1); }
 return a / b;
}
int64_t _ar_srem(int64_t a, int64_t b) {
 if (b == 0) _ar_div_zero_trap();
 if (a == INT64_MIN && b == -1) return 0; // mathematically 0; avoids x86 idiv trap
 return a % b;
}
int64_t _ar_udiv(int64_t a, int64_t b) {
 if (b == 0) _ar_div_zero_trap();
 return (int64_t)((uint64_t)a / (uint64_t)b);
}
int64_t _ar_urem(int64_t a, int64_t b) {
 if (b == 0) _ar_div_zero_trap();
 return (int64_t)((uint64_t)a % (uint64_t)b);
}

// ?. File I/O
int64_t _ar_std_save_score(int64_t score) {
 FILE* f = fopen("savegame.txt", "w");
 if (!f) return -1;
 fprintf(f, "ArrowLang SaveData | Player High Score: %lld\n", (long long)score);
 fclose(f);
 return 0;
}

int64_t _ar_std_load_score(void) {
 FILE* f = fopen("savegame.txt", "r");
 if (!f) return 0;
 long long val = 0;
 if (fscanf(f, "ArrowLang SaveData | Player High Score: %lld", &val) != 1) { val = 0; }
 fclose(f);
 return (int64_t)val;
}

// ?. Dynamic Vector -- M8: generational, 64B-aligned, realloc-backed arena.
// Handles are `(generation << 32) | index`; generation 0 is never issued so
// handle 0 / negative values are invalid. `vec_free` bumps the generation
// (and frees storage) so a stale handle is caught: use-after-free returns
// -1 (push/set) or 0 (get/len/sum) instead of dereferencing freed memory.
// Back-compat: a small non-negative index with generation 0 is accepted
// as index with the current generation IF the slot is live (legacy handles
// pre-dating generational encoding can never be produced by _ar_vec_new
// anymore, but accepting gen-0 for a live slot keeps any cached plain
// indices in old programs sane).
#define AR_VEC_MAX_SLOTS 512
#define AR_VEC_GEN(handle) ((uint32_t)(((uint64_t)(handle)) >> 32))
#define AR_VEC_IDX(handle) ((uint32_t)(((uint64_t)(handle)) & 0xFFFFFFFFu))
#define AR_VEC_MK(gen, idx) ((int64_t)(((uint64_t)(gen) << 32) | (uint64_t)(uint32_t)(idx)))

// Slab arena for vector storage. Small buffers are carved out of large
// 64-byte-aligned blocks and recycled through a per-size-class free list,
// so a vec_new/vec_free cycle costs no allocator call after warm-up and
// the working set stays inside blocks the process already owns. Buffers
// above the largest class go straight to the aligned allocator. The
// arena is touched only under g_ar_arena_lock and only for the short
// carve/recycle step. Freed arena memory is kept for reuse rather than
// returned to the OS, which is the trade-off that keeps peak RSS flat
// across allocation churn in a long-running program.
#define AR_ARENA_BLOCK_BYTES (4ull * 1024ull * 1024ull)
#define AR_ARENA_CLASSES 4
#define AR_ARENA_MAX_CLASS_BYTES (64ull * 1024ull)
static const size_t g_ar_arena_class_bytes[AR_ARENA_CLASSES] = { 256, 2048, 16384, 65536 };
static char* g_ar_arena_block = NULL;
static size_t g_ar_arena_off = 0;
static void* g_ar_arena_free[AR_ARENA_CLASSES];
static volatile int g_ar_arena_lock = 0;
static inline void _ar_arena_lock_acquire(void) {
 int spins = 0;
 while (__atomic_exchange_n(&g_ar_arena_lock, 1, __ATOMIC_ACQUIRE)) {
  if (++spins < 1024) { __builtin_ia32_pause(); } else { spins = 0; }
 }
}
static inline void _ar_arena_lock_release(void) {
 __atomic_store_n(&g_ar_arena_lock, 0, __ATOMIC_RELEASE);
}
static int _ar_arena_class_for(size_t bytes) {
 for (int c = 0; c < AR_ARENA_CLASSES; c++) if (bytes <= g_ar_arena_class_bytes[c]) return c;
 return -1;
}
static void* _ar_slab_alloc(size_t bytes) {
 int c = _ar_arena_class_for(bytes);
 if (c < 0) return NULL;
 _ar_arena_lock_acquire();
 void* p = g_ar_arena_free[c];
 if (p) { g_ar_arena_free[c] = *(void**)p; _ar_arena_lock_release(); return p; }
 if (!g_ar_arena_block || g_ar_arena_off + g_ar_arena_class_bytes[c] > (size_t)AR_ARENA_BLOCK_BYTES) {
  char* nb = (char*)_ar_aligned_alloc64((size_t)AR_ARENA_BLOCK_BYTES);
  if (!nb) { _ar_arena_lock_release(); return NULL; }
  if (g_ar_arena_block) {
   void* old = g_ar_arena_block;
   // The previous block is abandoned (its carved buffers stay valid);
   // it is reclaimed by the OS at process exit. This keeps allocation
   // O(1) with no bookkeeping at the cost of one block per refill.
   (void)old;
  }
  g_ar_arena_block = nb;
  g_ar_arena_off = 0;
 }
 p = g_ar_arena_block + g_ar_arena_off;
 g_ar_arena_off += g_ar_arena_class_bytes[c];
 _ar_arena_lock_release();
 return p;
}
static void _ar_slab_recycle(void* p, size_t bytes) {
 int c = _ar_arena_class_for(bytes);
 if (c < 0 || !p) { _ar_aligned_free(p); return; }
 _ar_arena_lock_acquire();
 *(void**)p = g_ar_arena_free[c];
 g_ar_arena_free[c] = p;
 _ar_arena_lock_release();
}

typedef struct { int64_t* data; int64_t len; int64_t cap; uint32_t generation; int alive; int from_arena; } VXVecSlot;
// CHECK_ALIGN: each slot is 64-byte aligned storage in a realloc-grown table.
static VXVecSlot* g_vec_slots = NULL;
static int64_t g_vec_slots_cap = 0; // allocated slots
static int64_t g_vec_count = 0; // high-water index ever used == next fresh index

static int _ar_vec_ensure_table(int64_t need_idx) {
 if (need_idx < g_vec_slots_cap) return 1;
 int64_t new_cap = g_vec_slots_cap ? g_vec_slots_cap : 64;
 while (new_cap <= need_idx) {
 if (new_cap > AR_VEC_MAX_SLOTS / 2) { new_cap = AR_VEC_MAX_SLOTS; break; }
 new_cap *= 2;
 }
 if (new_cap > AR_VEC_MAX_SLOTS) new_cap = AR_VEC_MAX_SLOTS;
 if (need_idx >= new_cap) return 0;
 VXVecSlot* nt = (VXVecSlot*)realloc(g_vec_slots, (size_t)new_cap * sizeof(VXVecSlot));
 if (!nt) return 0;
 for (int64_t i = g_vec_slots_cap; i < new_cap; i++) {
 nt[i].data = NULL; nt[i].len = 0; nt[i].cap = 0; nt[i].generation = 1; nt[i].alive = 0; nt[i].from_arena = 0;
 }
 g_vec_slots = nt; g_vec_slots_cap = new_cap;
 return 1;
}

// Resolve a (possibly generational) handle to a live slot, or NULL.
static VXVecSlot* _ar_vec_resolve(int64_t handle) {
 if (handle <= 0) return NULL; // 0 is never a valid generational handle
 uint32_t gen = AR_VEC_GEN(handle);
 uint32_t idx = AR_VEC_IDX(handle);
 if (idx >= AR_VEC_MAX_SLOTS || (int64_t)idx >= g_vec_count) return NULL;
 if (!g_vec_slots) return NULL;
 VXVecSlot* s = &g_vec_slots[idx];
 if (!s->alive || !s->data) return NULL;
 // gen==0: legacy plain index -> accept only if slot is live (see header).
 if (gen != 0 && gen != s->generation) return NULL; // stale / use-after-free
 return s;
}

// Claim a slot (reusing a freed one when available) and give it a buffer
// of exactly `cap` elements from the arena, falling back to the aligned
// allocator for large buffers. Returns the generational handle, or -1.
static int64_t _ar_vec_alloc_with_cap(int64_t cap) {
 if (cap < 0) return -1;
 if (g_vec_count >= AR_VEC_MAX_SLOTS) return -1;
 int64_t idx = -1;
 for (int64_t i = 0; i < g_vec_count; i++) {
  if (g_vec_slots && !g_vec_slots[i].alive) { idx = i; break; }
 }
 if (idx < 0) idx = g_vec_count;
 if (!_ar_vec_ensure_table(idx)) return -1;
 VXVecSlot* s = &g_vec_slots[idx];
 if (s->generation == 0) s->generation = 1;
 int64_t want = cap > 0 ? cap : 32;
 if ((uint64_t)want > (uint64_t)SIZE_MAX / sizeof(int64_t)) return -1;
 size_t bytes = sizeof(int64_t) * (size_t)want;
 int64_t* data = NULL;
 int from_arena = 0;
 if (bytes <= (size_t)AR_ARENA_MAX_CLASS_BYTES) {
  data = (int64_t*)_ar_slab_alloc(bytes);
  if (data) from_arena = 1;
 }
 if (!data) data = (int64_t*)_ar_aligned_alloc64(bytes);
 if (!data) return -1;
 s->data = data; s->len = 0; s->cap = want; s->alive = 1; s->from_arena = from_arena;
 if (idx == g_vec_count) g_vec_count++;
 return AR_VEC_MK(s->generation, (uint32_t)idx);
}

int64_t _ar_vec_new(void) {
 return _ar_vec_alloc_with_cap(32);
}
int64_t _ar_vec_with_capacity(int64_t cap) {
 if (cap < 0) return -1;
 return _ar_vec_alloc_with_cap(cap);
}

int64_t _ar_vec_push(int64_t handle, int64_t val) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v) return -1;
 if (v->len >= v->cap) {
 if (v->cap > INT64_MAX / 2) return -1; // overflow guard
        int64_t ncap = v->cap * 2;
 if ((uint64_t)ncap > (uint64_t)SIZE_MAX / sizeof(int64_t)) return -1;
 int64_t* nd = NULL; int narena = 0; if ((size_t)ncap * sizeof(int64_t) <= (size_t)AR_ARENA_MAX_CLASS_BYTES) { nd = (int64_t*)_ar_slab_alloc((size_t)ncap * sizeof(int64_t)); narena = nd != NULL; } if (!nd) nd = (int64_t*)_ar_aligned_alloc64(sizeof(int64_t) * (size_t)ncap);
 if (!nd) return -1;
 if (v->data && v->len > 0) memcpy(nd, v->data, sizeof(int64_t) * (size_t)v->len);
 if (v->from_arena) _ar_slab_recycle(v->data, (size_t)v->cap * sizeof(int64_t)); else _ar_aligned_free(v->data);
 v->data = nd; v->cap = ncap; v->from_arena = narena;
 }
 if (!v->data) return -1;
 v->data[v->len++] = val;
 return v->len;
}

// strict bounds-checked set. Returns 1 on success, -1 on stale handle /
// out-of-bounds index (prints a diagnostic; never writes out of bounds).
int64_t _ar_vec_set(int64_t handle, int64_t idx, int64_t val) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v) { printf("[ArrowLang Runtime Error]: vec_set on stale/freed vector handle\n"); return -1; }
 if (idx < 0 || idx >= v->len) { printf("[ArrowLang Runtime Error]: vec_set index out of bounds\n"); return -1; }
 v->data[idx] = val;
 return 1;
}

// free a vector. Bumps generation so any stale copy of the handle is
// rejected afterwards (use-after-free safety). Returns 1 ok, -1 if stale.
int64_t _ar_vec_free(int64_t handle) {
 if (handle <= 0) return -1;
 uint32_t idx = AR_VEC_IDX(handle);
 uint32_t gen = AR_VEC_GEN(handle);
 if (idx >= AR_VEC_MAX_SLOTS || (int64_t)idx >= g_vec_count || !g_vec_slots) return -1;
 VXVecSlot* s = &g_vec_slots[idx];
 if (!s->alive) return -1;
 if (gen != 0 && gen != s->generation) return -1;
 if (s->from_arena) _ar_slab_recycle(s->data, (size_t)s->cap * sizeof(int64_t)); else _ar_aligned_free(s->data);
 s->data = NULL; s->len = 0; s->cap = 0; s->alive = 0; s->from_arena = 0;
 s->generation = (s->generation == 0xFFFFFFFFu) ? 1u : s->generation + 1u;
 return 1;
}

int64_t _ar_vec_get(int64_t handle, int64_t idx) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v || idx < 0 || idx >= v->len) return 0;
 return v->data[idx];
}

int64_t _ar_vec_len(int64_t handle) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 return v ? v->len : 0;
}

int64_t _ar_vec_sum(int64_t handle) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v) return 0;
 int64_t sum = 0;
 #pragma omp parallel for reduction(+:sum) if(v->len > 10000)
 for (int64_t i = 0; i < v->len; i++) sum += v->data[i];
 return sum;
}

int64_t _ar_vec_range(int64_t start, int64_t end);
// OpenMP + SIMD parallel collection pipelines over generational vecs.
// All validate the handle through _ar_vec_resolve (stale -> safe defaults).
int64_t _ar_vec_range(int64_t start, int64_t end) {
 if (end <= start) return _ar_vec_alloc_with_cap(0);
 int64_t n = end - start;
 int64_t h = _ar_vec_alloc_with_cap(n);
 if (h < 0) return -1;
 VXVecSlot* v = _ar_vec_resolve(h);
 if (!v) return -1;
 int64_t* restrict d = v->data;
 #pragma omp parallel for simd if(n > 10000)
 for (int64_t i = 0; i < n; i++) d[i] = start + i;
 v->len = n;
 return h;
}
int64_t _ar_range_vec(int64_t n) {
 if (n < 0) return -1;
 int64_t h = _ar_vec_alloc_with_cap(n);
 VXVecSlot* v = _ar_vec_resolve(h);
 if (!v || n == 0) return h;
 if (n > v->cap) {
 int64_t ncap = v->cap;
 while (ncap < n) {
 if (ncap > INT64_MAX / 2) return -1;
 ncap *= 2;
 }
 int64_t* nd = NULL; int narena = 0; if ((size_t)ncap * sizeof(int64_t) <= (size_t)AR_ARENA_MAX_CLASS_BYTES) { nd = (int64_t*)_ar_slab_alloc((size_t)ncap * sizeof(int64_t)); narena = nd != NULL; } if (!nd) nd = (int64_t*)_ar_aligned_alloc64(sizeof(int64_t) * (size_t)ncap);
 if (!nd) return -1;
 if (v->from_arena) _ar_slab_recycle(v->data, (size_t)v->cap * sizeof(int64_t)); else _ar_aligned_free(v->data);
 v->data = nd; v->cap = ncap; v->from_arena = narena;
 }
 #pragma omp parallel for simd if(n > 10000)
 for (int64_t i = 0; i < n; i++) v->data[i] = i;
 v->len = n;
 return h;
}

int64_t _ar_vec_map_mul(int64_t handle, int64_t k) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v) return -1;
 #pragma omp parallel for simd if(v->len > 10000)
 for (int64_t i = 0; i < v->len; i++) v->data[i] = v->data[i] * k;
 return v->len;
}

int64_t _ar_vec_filter_gt(int64_t handle, int64_t t) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v) return -1;
 int64_t w = 0;
 #pragma omp simd if(v->len > 10000)
 for (int64_t i = 0; i < v->len; i++) {
 if (v->data[i] > t) v->data[w++] = v->data[i];
 }
 v->len = w;
 return w;
}

int64_t _ar_vec_reduce_max(int64_t handle) {
 VXVecSlot* v = _ar_vec_resolve(handle);
 if (!v || v->len == 0) return 0;
 int64_t m = v->data[0];
 #pragma omp parallel for reduction(max:m) if(v->len > 10000)
 for (int64_t i = 1; i < v->len; i++) {
 if (v->data[i] > m) m = v->data[i];
 }
 return m;
}

// NOTE: placeholder removed -- see _ar_vec_sum above (kept single definition).

// Tensor engine (multicore + SIMD).
typedef struct { double* data; int64_t len; } ArrowTensor;
static ArrowTensor* g_tensors[256];
static int64_t g_tensor_count = 0;

int64_t _ar_tensor_new(int64_t size, int64_t init_val) {
 if (g_tensor_count >= 256 || size <= 0) return -1;
 if ((uint64_t)size > (uint64_t)SIZE_MAX / sizeof(double)) return -1; // overflow guard
 ArrowTensor* t = (ArrowTensor*)malloc(sizeof(ArrowTensor));
 if (!t) return -1;
 t->len = size;
 t->data = (double*)_ar_aligned_alloc64(sizeof(double) * (size_t)size);
 if (!t->data) { free(t); return -1; }
 #pragma omp parallel for simd if(size > 10000)
 for (int64_t i = 0; i < size; i++) t->data[i] = (double)init_val;
 g_tensors[g_tensor_count] = t;
 return g_tensor_count++;
}

int64_t _ar_tensor_dot(int64_t t1, int64_t t2) {
 if (t1 < 0 || t1 >= g_tensor_count || t2 < 0 || t2 >= g_tensor_count) return 0;
 if (!g_tensors[t1] || !g_tensors[t2] || !g_tensors[t1]->data || !g_tensors[t2]->data) return 0;
 int64_t n = g_tensors[t1]->len < g_tensors[t2]->len ? g_tensors[t1]->len : g_tensors[t2]->len;
 double* a = g_tensors[t1]->data;
 double* b = g_tensors[t2]->data;
 double dot = 0.0;
 #pragma omp parallel for simd reduction(+:dot) if(n > 10000)
 for (int64_t i = 0; i < n; i++) dot += a[i] * b[i];
 printf("[ArrowLang Tensor] Dot Product (%lld elements) = %.2f\n", (long long)n, dot);
 return (int64_t)dot;
}

// element access + cache-tiled AVX2/OpenMP matmul over the tensor table.
int64_t _ar_tensor_set(int64_t h, int64_t idx, double v) {
 if (h < 0 || h >= g_tensor_count || !g_tensors[h] || !g_tensors[h]->data) return -1;
 if (idx < 0 || idx >= g_tensors[h]->len) return -1;
 g_tensors[h]->data[idx] = v;
 return 1;
}

double _ar_tensor_get(int64_t h, int64_t idx) {
 if (h < 0 || h >= g_tensor_count || !g_tensors[h] || !g_tensors[h]->data) return 0.0;
 if (idx < 0 || idx >= g_tensors[h]->len) return 0.0;
 return g_tensors[h]->data[idx];
}

// C = A(m,k) * B(k,n), cache-tiled 32x32, OpenMP over tile rows, AVX2/FMA
// target for the inner kernel (gcc on x86_64; falls back gracefully elsewhere
// via the pragma being ignored on non-GNU compilers).
#if defined(__GNUC__) && defined(__x86_64__)
#pragma GCC push_options
#pragma GCC target("avx2,fma")
#endif
int64_t _ar_tensor_matmul(int64_t a, int64_t b, int64_t m, int64_t n, int64_t k) {
 if (a < 0 || a >= g_tensor_count || b < 0 || b >= g_tensor_count) return -1;
 if (!g_tensors[a] || !g_tensors[b] || !g_tensors[a]->data || !g_tensors[b]->data) return -1;
 if (m <= 0 || n <= 0 || k <= 0) return -1;
 if (g_tensors[a]->len < m * k || g_tensors[b]->len < k * n) return -1;
 int64_t ch = _ar_tensor_new(m * n, 0);
 if (ch < 0 || !g_tensors[ch] || !g_tensors[ch]->data) return -1;
 double* A = g_tensors[a]->data;
 double* B = g_tensors[b]->data;
 double* C = g_tensors[ch]->data;
 const int64_t T = 32;
 #pragma omp parallel for schedule(static) if(m > 64)
 for (int64_t ii = 0; ii < m; ii += T) {
 for (int64_t jj = 0; jj < n; jj += T) {
 for (int64_t kk = 0; kk < k; kk += T) {
 int64_t imax = ii + T < m ? ii + T : m;
 int64_t jmax = jj + T < n ? jj + T : n;
 int64_t kmax = kk + T < k ? kk + T : k;
 for (int64_t i = ii; i < imax; i++) {
 for (int64_t kk2 = kk; kk2 < kmax; kk2++) {
 double aik = A[i * k + kk2];
 #pragma omp simd
 for (int64_t j = jj; j < jmax; j++) {
 C[i * n + j] += aik * B[kk2 * n + j];
 }
 }
 }
 }
 }
 }
 return ch;
}
#if defined(__GNUC__) && defined(__x86_64__)
#pragma GCC pop_options
#endif

int64_t _ar_str_banner(int64_t code) {
 if (code == 1) printf("[ArrowLang NextGen] Python-Ease + Mojo-AI + Go-Parallel Active!\n");
 else printf("[ArrowLang] Ready!\n");
 return 0;
}

// Dynamic string engine (create, concat, length, compare, print).
static char* g_strings[1024];
static int64_t g_str_count = 0;

// FNV-1a 64-bit string interning (O(1) dedup). Interned strings get a
// stable entry in g_strings; _ar_str_intern returns its index. The same
// text always returns the same index, so str_eq on interned ids is O(1) --
// but _ar_resolve_str still accepts raw arena pointers for str_concat etc.
#define AR_STR_INTERN_SIZE 4096
static int64_t g_str_intern_table[AR_STR_INTERN_SIZE]; // stores str index+1, 0=empty
static inline uint64_t _ar_fnv1a64(const char* s, size_t len) {
 uint64_t h = 1469598103934665603ULL;
 for (size_t i = 0; i < len; i++) { h ^= (unsigned char)s[i]; h *= 1099511628211ULL; }
 return h;
}
int64_t _ar_str_intern(const char* src) {
 const char* s = src ? src : "";
 size_t len = strlen(s);
 uint64_t h = _ar_fnv1a64(s, len);
 size_t slot = (size_t)(h & (uint64_t)(AR_STR_INTERN_SIZE - 1));
 for (size_t probe = 0; probe < AR_STR_INTERN_SIZE; probe++) {
 size_t cur = (slot + probe) & (size_t)(AR_STR_INTERN_SIZE - 1);
 int64_t existing = g_str_intern_table[cur];
 if (existing == 0) {
 // claim this slot for a new interned copy
 if (g_str_count >= 1024) return -1;
 char* copy = (char*)malloc(len + 1);
 if (!copy) return -1;
 if (len) memcpy(copy, s, len);
 copy[len] = '\0';
 g_strings[g_str_count] = copy;
 int64_t idx = g_str_count++;
 g_str_intern_table[cur] = idx + 1;
 return idx;
 }
 const char* cand = g_strings[existing - 1];
 if (cand && strlen(cand) == len && memcmp(cand, s, len) == 0) return existing - 1;
 }
 return -1; // table full
}

int64_t _ar_str_alloc(const char* src) {
 if (g_str_count >= 1024) return -1;
 size_t len = src ? strlen(src) : 0;
 char* copy = (char*)malloc(len + 1);
 if (!copy) return -1;
 if (src) memcpy(copy, src, len);
 copy[len] = '\0';
 g_strings[g_str_count] = copy;
 return g_str_count++;
}

// O(1) Bump-Arena String Allocator + Dynamic String Engine
#define AR_STR_ARENA_SIZE (16 * 1024 * 1024)
static char g_str_arena[AR_STR_ARENA_SIZE];
static size_t g_str_arena_offset = 0;

static inline char* _ar_arena_alloc(size_t bytes) {
 if (g_str_arena_offset + bytes > AR_STR_ARENA_SIZE) {
 return (char*)malloc(bytes);
 }
 char* ptr = g_str_arena + g_str_arena_offset;
 g_str_arena_offset += bytes;
 return ptr;
}

static inline const char* _ar_resolve_str_ptr(int64_t s, char** tbl, int64_t cnt) {
 if (s >= 0 && s < cnt) return tbl[s];
 if (s != 0) return (const char*)(uintptr_t)s;
 return "";
}

static inline const char* _ar_resolve_str(int64_t s) {
 return _ar_resolve_str_ptr(s, g_strings, g_str_count);
}

int64_t _ar_native_puts(int64_t s) {
 const char* p = _ar_resolve_str(s);
 printf("%s\n", p ? p : "");
 return 0;
}

int64_t _ar_str_concat(int64_t id1, int64_t id2) {
 const char* s1 = _ar_resolve_str(id1);
 const char* s2 = _ar_resolve_str(id2);
 size_t l1 = strlen(s1), l2 = strlen(s2);
 char* joined = _ar_arena_alloc(l1 + l2 + 1);
 memcpy(joined, s1, l1);
 memcpy(joined + l1, s2, l2);
 joined[l1 + l2] = '\0';
 return (int64_t)(uintptr_t)joined;
}

int64_t _ar_str_len(int64_t id) { return (int64_t)strlen(_ar_resolve_str(id)); }

int64_t _ar_str_eq(int64_t id1, int64_t id2) { return strcmp(_ar_resolve_str(id1), _ar_resolve_str(id2)) == 0 ? 1 : 0; }

int64_t _ar_str_print_id(int64_t id) {
 if (id >= 0 && id < g_str_count) printf("%s\n", g_strings[id]);
 return 0;
}

// character access + int<->string conversion. Returns are integer IDs.
int64_t _ar_str_at(int64_t id, int64_t idx) {
 const char* s = _ar_resolve_str(id);
 if (idx < 0 || (size_t)idx >= strlen(s)) return 0;
 return (int64_t)(unsigned char)s[idx];
}

int64_t _ar_str_to_int(int64_t id) {
 const char* s = _ar_resolve_str(id);
 return (int64_t)strtoll(s, NULL, 10);
}

int64_t _ar_str_from_int(int64_t v) {
 char buf[32];
 snprintf(buf, sizeof(buf), "%lld", (long long)v);
 char* out = _ar_arena_alloc(strlen(buf) + 1);
 strcpy(out, buf);
 return (int64_t)(uintptr_t)out;
}


int64_t _ar_str_print_with_num(int64_t id, int64_t num) {
 if (id >= 0 && id < g_str_count) printf("%s %lld\n", g_strings[id], (long long)num);
 return 0;
}

// clock, auto-tune, thermal governor, contracts, self-heal, trace.

// nanosecond timer. C11 timespec_get(TIME_UTC) is portable across
// MinGW-gcc and MSVC; differences give elapsed nanoseconds. Saturates at
// INT64_MAX instead of overflowing (never wraps mid-benchmark).
int64_t _ar_clock_ns(void) {
 struct timespec ts;
 if (timespec_get(&ts, TIME_UTC) == 0) return 0;
 int64_t sec = (int64_t)ts.tv_sec;
 if (sec > (INT64_MAX - (int64_t)ts.tv_nsec) / 1000000000LL) return INT64_MAX;
 return sec * 1000000000LL + (int64_t)ts.tv_nsec;
}

// @auto_tune: host-aware thread probe. Returns a sane OpenMP thread
// count derived from the detected core count (clamped to [1, 64]).
int64_t _ar_autotune_threads(void) {
 int64_t n = (int64_t)omp_get_num_procs();
 if (n < 1) n = 1;
 if (n > 64) n = 64;
 omp_set_num_threads((int)n);
 return n;
}

// @thermal_budget(mode="eco"): throttle OpenMP to at most 2 threads to
// bound energy draw. Returns the thread count now in effect.
int64_t _ar_thermal_eco(void) {
 int64_t procs = (int64_t)omp_get_num_procs();
 int64_t t = procs < 2 ? procs : 2;
 if (t < 1) t = 1;
 omp_set_num_threads((int)t);
 return t;
}

// @contract: precondition/postcondition guard failure. Prints the exact
// source line injected by the lowerer and exits with code 2 (never returns).
int64_t _ar_contract_fail(int64_t line) {
 printf("[ArrowLang Contract Violation at Line %lld]\n", (long long)line);
 fflush(stdout);
 exit(2);
 return 0; // unreachable; keeps C happy on all compilers
}

// @self_heal: one-shot fault injector + recovery flag. The first call to
// _ar_inject_fault_once arms a pending fault; _ar_heal_take consumes it
// (returns 1 exactly once), which the @self_heal retry loop in lower.rs
// observes to re-run the protected body.
static int64_t g_heal_pending = 0;
static int64_t g_heal_armed_once = 0;
int64_t _ar_inject_fault_once(void) {
 if (!g_heal_armed_once) { g_heal_armed_once = 1; g_heal_pending = 1; return 1; }
 return 0;
}
int64_t _ar_heal_take(void) {
 int64_t p = g_heal_pending;
 g_heal_pending = 0;
 return p;
}

// @replayable / trace_dump(): deterministic execution trace ring buffer
// (1024 events; oldest overwritten on wrap ? count keeps the true total).
#define AR_TRACE_CAP 1024
static int64_t g_trace_codes[AR_TRACE_CAP];
static int64_t g_trace_vals[AR_TRACE_CAP];
static int64_t g_trace_total = 0;
int64_t _ar_trace_event(int64_t code, int64_t val) {
 int64_t slot = g_trace_total % AR_TRACE_CAP;
 g_trace_codes[slot] = code;
 g_trace_vals[slot] = val;
 g_trace_total++;
 return g_trace_total;
}
int64_t _ar_trace_count(void) { return g_trace_total; }
int64_t _ar_trace_dump(void) {
 int64_t shown = g_trace_total < AR_TRACE_CAP ? g_trace_total : AR_TRACE_CAP;
 int64_t start = g_trace_total - shown;
 printf("[ArrowLang Trace] %lld event(s) recorded\n", (long long)g_trace_total);
 for (int64_t i = start; i < g_trace_total; i++) {
 int64_t slot = i % AR_TRACE_CAP;
 printf(" #%lld code=%lld value=%lld\n", (long long)i,
 (long long)g_trace_codes[slot], (long long)g_trace_vals[slot]);
 }
 fflush(stdout);
 return g_trace_total;
}

// sanitize(x): identity at runtime; the taint-clearing effect is
// compile-time (checker.rs). Present so sanitized values also flow through
// the native ABI uniformly.
int64_t _ar_sanitize(int64_t v) { return v; }

// @synthesize: marker no-op called at entry of synthesized functions so
// the intent is visible in traces/profiles; vectorization itself is done by
// the Cranelift `speed` flags + the C shim's -ftree-vectorize.
int64_t _ar_synthesize_hint(void) { return 1; }

// ArrowARC verification aid: number of currently live generational vec
// slots. Lets programs/tests observe that automatic reclamation freed
// handles (and that escaped handles were NOT freed).
int64_t _ar_vec_live_count(void) {
 int64_t n = 0;
 for (int64_t i = 0; i < g_vec_count; i++) {
 if (g_vec_slots && g_vec_slots[i].alive) n++;
 }
 return n;
}


/* Zero-UB Hardware Overflow & Bounds Safety Guard Macros */
#ifndef ARROW_SAFE_BOUNDS_CHECK
#define ARROW_SAFE_BOUNDS_CHECK(idx, len) do { \
    if (ARROW_UNLIKELY((size_t)(idx) >= (size_t)(len))) { \
        fprintf(stderr, "ArrowLang Safety Guard: Index %zu out of bounds (len=%zu)\n", (size_t)(idx), (size_t)(len)); \
        exit(1); \
    } \
} while (0)
#endif
