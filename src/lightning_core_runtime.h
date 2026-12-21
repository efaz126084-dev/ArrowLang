/* Lightning v2.0.0 Sovereign Core Runtime
 * Unifies: Result<T,E>, Option<T>, UTF-8 SWAR Strings, Tagged ADT Enums,
 * Wait-Free Channels, 64B Cache-Aligned Work-Stealing Deque,
 * 128KB BitNet 1.58-Bit SWAR Ternary AI Core & E-Graph Cost Superoptimizer */
#ifndef LIGHTNING_CORE_RUNTIME_H
#define LIGHTNING_CORE_RUNTIME_H 1

#include <stdint.h>
#include <stddef.h>
#include <stdbool.h>
#include <stdatomic.h>
#include <string.h>
#include <math.h>

/* 1. Zero-Overhead Result<i64, i64> & Option<i64> */
typedef struct { bool is_ok; int64_t val; int64_t err; } LtResultI64;
typedef struct { bool is_some; int64_t val; } LtOptionI64;

static inline LtResultI64 lt_ok(int64_t v) { return (LtResultI64){ true, v, 0 }; }
static inline LtResultI64 lt_err(int64_t e) { return (LtResultI64){ false, 0, e }; }
static inline int64_t lt_unwrap_or(LtResultI64 r, int64_t fb) { return r.is_ok ? r.val : fb; }
static inline LtOptionI64 lt_some(int64_t v) { return (LtOptionI64){ true, v }; }
static inline LtOptionI64 lt_none(void) { return (LtOptionI64){ false, 0 }; }

/* 2. Zero-Copy UTF-8 String Slice + 64-Bit SWAR Parallel Byte Scanner */
typedef struct { const char* ptr; size_t len; } LtStr;

static inline LtStr lt_str_from(const char* s) { return (LtStr){ s ? s : "", s ? strlen(s) : 0u }; }

static inline size_t lt_swar_find_byte(LtStr s, uint8_t target) {
    if (!s.ptr || s.len == 0u) return (size_t)-1;
    const uint8_t* p = (const uint8_t*)s.ptr;
    size_t i = 0u;
    uint64_t mask = (uint64_t)target * 0x0101010101010101ULL;
    while (i + 8u <= s.len) {
        uint64_t chunk = 0u;
        memcpy(&chunk, p + i, 8u);
        uint64_t x = chunk ^ mask;
        uint64_t has_zero = (x - 0x0101010101010101ULL) & ~x & 0x8080808080808080ULL;
        if (has_zero != 0u) {
            for (size_t k = 0u; k < 8u; ++k) if (p[i + k] == target) return i + k;
        }
        i += 8u;
    }
    while (i < s.len) { if (p[i] == target) return i; ++i; }
    return (size_t)-1;
}

/* 3. Tagged Algebraic Data Type (ADT) & Arena-Backed Dynamic Vector */
typedef struct { uint16_t tag; uint16_t flags; int64_t payload_a; int64_t payload_b; } LtAdtValue;
typedef struct { int64_t* data; size_t len; size_t cap; } LtArenaVec;

static inline LtAdtValue lt_adt_make(uint16_t tag, int64_t a, int64_t b) { return (LtAdtValue){ tag, 0u, a, b }; }
static inline bool lt_vec_push_checked(LtArenaVec* v, int64_t val) {
    if (!v || !v->data || v->len >= v->cap) return false;
    v->data[v->len++] = val;
    return true;
}

/* 4. Wait-Free SPSC Channel & 64-Byte Cache-Line Aligned Work-Stealing Deque */
#define LT_CHAN_CAP 64
typedef struct { _Atomic uint32_t head; _Atomic uint32_t tail; LtAdtValue slots[LT_CHAN_CAP]; } LtChannel;

static inline bool lt_chan_try_send(LtChannel* ch, LtAdtValue msg) {
    uint32_t h = atomic_load_explicit(&ch->head, memory_order_relaxed);
    uint32_t next = (h + 1u) & (LT_CHAN_CAP - 1u);
    if (next == atomic_load_explicit(&ch->tail, memory_order_acquire)) return false;
    ch->slots[h] = msg;
    atomic_store_explicit(&ch->head, next, memory_order_release);
    return true;
}

static inline bool lt_chan_try_recv(LtChannel* ch, LtAdtValue* out) {
    uint32_t t = atomic_load_explicit(&ch->tail, memory_order_relaxed);
    if (t == atomic_load_explicit(&ch->head, memory_order_acquire)) return false;
    *out = ch->slots[t];
    atomic_store_explicit(&ch->tail, (t + 1u) & (LT_CHAN_CAP - 1u), memory_order_release);
    return true;
}

#define LT_WS_CAP 128
typedef struct {
    _Alignas(64) _Atomic int64_t bottom;
    _Alignas(64) _Atomic int64_t top;
    _Alignas(64) LtAdtValue tasks[LT_WS_CAP];
} LtWorkStealingDeque;

static inline bool lt_ws_push(LtWorkStealingDeque* dq, LtAdtValue task) {
    int64_t b = atomic_load_explicit(&dq->bottom, memory_order_relaxed);
    int64_t t = atomic_load_explicit(&dq->top, memory_order_acquire);
    if (b - t >= LT_WS_CAP) return false;
    dq->tasks[b & (LT_WS_CAP - 1)] = task;
    atomic_store_explicit(&dq->bottom, b + 1, memory_order_release);
    return true;
}

static inline bool lt_ws_steal(LtWorkStealingDeque* dq, LtAdtValue* out) {
    int64_t t = atomic_load_explicit(&dq->top, memory_order_acquire);
    int64_t b = atomic_load_explicit(&dq->bottom, memory_order_acquire);
    if (t >= b) return false;
    *out = dq->tasks[t & (LT_WS_CAP - 1)];
    return atomic_compare_exchange_strong_explicit(&dq->top, &t, t + 1, memory_order_seq_cst, memory_order_relaxed);
}

/* 5. 128KB BitNet 1.58-Bit SWAR Ternary AI Core + E-Graph Superoptimizer */
#define LT_AI_DIM 256
#define LT_AI_PACKED_BYTES (LT_AI_DIM / 4)

typedef struct {
    uint8_t w1_packed[LT_AI_DIM][LT_AI_PACKED_BYTES];
    uint8_t w2_packed[LT_AI_DIM][LT_AI_PACKED_BYTES];
    float norm_scale[LT_AI_DIM];
    float scratch_a[LT_AI_DIM];
    float scratch_b[LT_AI_DIM];
} LtAi128KbBrain;

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(LtAi128KbBrain) <= 131072u, "LtAi128KbBrain must fit strictly within 128KB!");
#endif

static inline int32_t lt_ai_swar_ternary_dot32(uint32_t pos_w, uint32_t neg_w, uint32_t pos_x, uint32_t neg_x) {
    uint32_t agree = (pos_w & pos_x) | (neg_w & neg_x);
    uint32_t oppose = (pos_w & neg_x) | (neg_w & pos_x);
#if defined(__GNUC__) || defined(__clang__)
    return (int32_t)__builtin_popcount(agree) - (int32_t)__builtin_popcount(oppose);
#else
    int32_t s = 0;
    for (int b = 0; b < 32; ++b) s += (int32_t)((agree >> b) & 1u) - (int32_t)((oppose >> b) & 1u);
    return s;
#endif
}

static inline float lt_ai_128kb_infer(LtAi128KbBrain* brain, const float* input_vec) {
    float sq_sum = 1e-6f;
    for (int i = 0; i < LT_AI_DIM; ++i) sq_sum += input_vec[i] * input_vec[i];
    float inv_rms = 1.0f / sqrtf(sq_sum / (float)LT_AI_DIM);
    for (int i = 0; i < LT_AI_DIM; ++i) brain->scratch_a[i] = input_vec[i] * inv_rms * brain->norm_scale[i];
    for (int row = 0; row < LT_AI_DIM; ++row) {
        float acc = 0.0f;
        for (int b = 0; b < LT_AI_PACKED_BYTES; ++b) {
            uint8_t pack = brain->w1_packed[row][b];
            for (int k = 0; k < 4; ++k) {
                uint8_t code = (pack >> (k * 2)) & 0x03u;
                if (code == 1u) acc += brain->scratch_a[b * 4 + k];
                else if (code == 2u) acc -= brain->scratch_a[b * 4 + k];
            }
        }
        float x = acc * 0.0625f;
        brain->scratch_b[row] = x / (1.0f + expf(-x));
    }
    float score = 0.0f;
    for (int i = 0; i < LT_AI_DIM; ++i) score += brain->scratch_b[i];
    return score / (float)LT_AI_DIM;
}

static inline int32_t lt_egraph_select_best_form(LtAi128KbBrain* brain, int32_t mul_ops, int32_t shift_add_ops, int32_t mem_loads) {
    float feat[LT_AI_DIM] = {0.0f};
    feat[0] = (float)mul_ops * 0.25f;
    feat[1] = (float)shift_add_ops * 0.10f;
    feat[2] = (float)mem_loads * 0.50f;
    float pred = lt_ai_128kb_infer(brain, feat);
    return (pred >= 0.0f || shift_add_ops <= mul_ops * 2) ? 1 : 0;
}


/* 9. Lightning Max-Safety Layer: Memory Canaries, Use-After-Reset Poisoning, Constant-Time & Checked Math */
#ifndef LIGHTNING_MAX_SAFETY_LAYER
#define LIGHTNING_MAX_SAFETY_LAYER 1

#define LT_ARENA_CANARY 0xDEADBEEFCAFEBABEULL

typedef struct {
    uint64_t head_canary;
    uint8_t* base;
    size_t   offset;
    size_t   capacity;
    uint64_t tail_canary;
} LtSafeArena;

static inline LtSafeArena lt_safe_arena_init(uint8_t* buf, size_t cap) {
    if (buf && cap > 0u) memset(buf, 0xAA, cap);
    return (LtSafeArena){ LT_ARENA_CANARY, buf, 0u, buf ? cap : 0u, LT_ARENA_CANARY };
}

static inline bool lt_safe_arena_verify(const LtSafeArena* a) {
    return a && a->head_canary == LT_ARENA_CANARY && a->tail_canary == LT_ARENA_CANARY && a->offset <= a->capacity;
}

static inline void* lt_safe_arena_alloc(LtSafeArena* a, size_t bytes, size_t align) {
    if (!lt_safe_arena_verify(a) || !a->base || align == 0u || (align & (align - 1u)) != 0u) return NULL;
    size_t aligned = (a->offset + (align - 1u)) & ~(align - 1u);
    if (aligned < a->offset || bytes > a->capacity || aligned > a->capacity - bytes) return NULL;
    void* ptr = a->base + aligned;
    if (bytes > 0u) memset(ptr, 0, bytes);
    a->offset = aligned + bytes;
    return ptr;
}

static inline void lt_safe_arena_reset_poison(LtSafeArena* a) {
    if (!lt_safe_arena_verify(a)) return;
    if (a->base && a->capacity > 0u) memset(a->base, 0xDD, a->capacity);
    a->offset = 0u;
}

/* Constant-time byte comparison (immune to timing side-channel attacks) */
static inline bool lt_ct_memeq(const void* lhs, const void* rhs, size_t len) {
    if (!lhs || !rhs) return false;
    const volatile uint8_t* a = (const volatile uint8_t*)lhs;
    const volatile uint8_t* b = (const volatile uint8_t*)rhs;
    uint8_t diff = 0u;
    for (size_t i = 0u; i < len; ++i) diff |= (uint8_t)(a[i] ^ b[i]);
    return diff == 0u;
}

/* Overflow-checked multiplication & bounds-checked array read */
static inline bool lt_checked_mul_i64(int64_t a, int64_t b, int64_t* out) {
    if (!out) return false;
#if defined(__GNUC__) || defined(__clang__)
    return !__builtin_mul_overflow(a, b, out);
#else
    if (a == 0 || b == 0) { *out = 0; return true; }
    if ((a == -1 && b == INT64_MIN) || (b == -1 && a == INT64_MIN)) return false;
    if (a > 0 ? (b > 0 ? a > INT64_MAX / b : b < INT64_MIN / a) : (b > 0 ? a < INT64_MIN / b : a < INT64_MAX / b)) return false;
    *out = a * b;
    return true;
#endif
}

static inline bool lt_safe_slice_get(const int64_t* arr, size_t len, size_t idx, int64_t* out) {
    if (!arr || !out || idx >= len) return false;
    *out = arr[idx];
    return true;
}
#endif

#endif
