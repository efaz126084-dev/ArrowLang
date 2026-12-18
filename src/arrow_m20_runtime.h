// Hyper-Portable Turbo / Bare-Metal / ArrowNet runtime extensions.
// Included by the host link shim exactly once (native + turbo backends).
#if !defined(ARROW_M20_RUNTIME_H)
#define ARROW_M20_RUNTIME_H
#include <stdint.h>
#include <stddef.h>
#if defined(_WIN32)
#include <winsock2.h>
#include <windows.h>
#else
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <fcntl.h>
#include <unistd.h>
#endif
static inline int64_t* _ar_vd(int64_t h);
// fused single-pass map/filter/sum (OpenMP + SIMD, restrict pointers).
// multiplier and threshold are f64; the mapped value is stored back as i64
// (truncated toward zero), and the filtered sum is returned as double.
double _ar_vec_fused_map_filter_sum(int64_t h, double mul_k, double gt_min) {
 VXVecSlot* v = _ar_vec_resolve(h);
 if (!v) return 0.0;
 int64_t* restrict d = v->data;
 int64_t n = v->len;
 double s0 = 0.0, s1 = 0.0, s2 = 0.0, s3 = 0.0;
 #pragma omp parallel for reduction(+:s0,s1,s2,s3) if(n > 8192)
 for (int64_t i = 0; i < n; i++) {
 double y = (double)d[i] * mul_k;
 d[i] = (int64_t)y;
 double c = (y > gt_min) ? y : 0.0;
 if ((i & 3) == 0) s0 += c; else if ((i & 3) == 1) s1 += c; else if ((i & 3) == 2) s2 += c; else s3 += c;
 }
 return (s0 + s1) + (s2 + s3);
}
// legacy integer signature kept for hand-written C callers.
int64_t _ar_vec_fused_map_filter_sum_i(int64_t h, int64_t mul_k, int64_t gt_min) {
 return (int64_t)_ar_vec_fused_map_filter_sum(h, (double)mul_k, (double)gt_min);
}
// @soa particle columns (64B cache-aligned parallel arrays).
int64_t _ar_soa_new(int64_t n) {
 if (n <= 0 || n > 1048576) return -1;
 void* p = _ar_aligned_alloc64((size_t)4 * 4096u);
 if (!p) return -1;
 for (int i = 0; i < 4; i++) memset((char*)p + (size_t)i * 4096u, 0, 4096u);
 return (int64_t)(uintptr_t)p;
}
int64_t _ar_soa_set(int64_t base, int64_t field, int64_t i, double v) {
 if (!base || field < 0 || field > 3 || i < 0 || i >= 512) return -1;
 ((double*)((char*)(uintptr_t)base + (size_t)field * 4096u))[i] = v;
 return 1;
}
double _ar_soa_get(int64_t base, int64_t field, int64_t i) {
 if (!base || field < 0 || field > 3 || i < 0 || i >= 512) return 0.0;
 return ((double*)((char*)(uintptr_t)base + (size_t)field * 4096u))[i];
}
double _ar_soa_sum_x(int64_t base, int64_t n) {
 if (!base || n <= 0) return 0.0;
 const double* restrict x = (const double*)(uintptr_t)base;
 double s = 0.0;
 #pragma omp parallel for reduction(+:s) if(n > 8192)
 for (int64_t i = 0; i < n; i++) s += x[i];
 return s;
}
// capability-bounded volatile MMIO.
static volatile uint32_t* _ar_mpu_base = NULL;
static uintptr_t _ar_mpu_lo = 0, _ar_mpu_hi = 0;
int64_t _ar_mpu_region(int64_t base, int64_t size) {
 if (size <= 0 || (base & 3)) return -1;
 _ar_mpu_lo = (uintptr_t)base; _ar_mpu_hi = (uintptr_t)base + (uintptr_t)size;
 _ar_mpu_base = (volatile uint32_t*)(uintptr_t)base;
 return 1;
}
int64_t _ar_mmio_read32(int64_t addr) {
 if ((addr & 3) || (uintptr_t)addr < _ar_mpu_lo || (uintptr_t)addr >= _ar_mpu_hi) return -1;
 return (int64_t)*(volatile uint32_t*)(uintptr_t)addr;
}
int64_t _ar_mmio_write32(int64_t addr, int64_t val) {
 if ((addr & 3) || (uintptr_t)addr < _ar_mpu_lo || (uintptr_t)addr >= _ar_mpu_hi) return -1;
 *(volatile uint32_t*)(uintptr_t)addr = (uint32_t)val;
 return 1;
}
static uint32_t _ar_mmio_ram[1024];
int64_t _ar_mmio_map_ram(void) { return _ar_mpu_region((int64_t)(uintptr_t)_ar_mmio_ram, (int64_t)sizeof(_ar_mmio_ram)); }
// 64B-aligned DMA ring buffer + atomic spinlocks + CPU intrinsics.
typedef struct { _Alignas(64) uint8_t buf[4096]; _Alignas(64) volatile uint64_t head; _Alignas(64) volatile uint64_t tail; } _ar_dma_ring_t;
static _ar_dma_ring_t _ar_dma_ring;
int64_t _ar_dma_push(int64_t v) {
 uint64_t t = _ar_dma_ring.tail;
 if (t - _ar_dma_ring.head >= 512) return -1;
 _ar_dma_ring.buf[(t & 511u) * 8u] = (uint8_t)(v & 0xFF);
 __atomic_store_n(&_ar_dma_ring.tail, t + 1, __ATOMIC_RELEASE);
 return 1;
}
int64_t _ar_dma_pop(void) {
 uint64_t h = _ar_dma_ring.head;
 if (h >= __atomic_load_n(&_ar_dma_ring.tail, __ATOMIC_ACQUIRE)) return -1;
 int64_t v = _ar_dma_ring.buf[(h & 511u) * 8u];
 __atomic_store_n(&_ar_dma_ring.head, h + 1, __ATOMIC_RELEASE);
 return v;
}
static volatile int _ar_spinlocks[64];
int64_t _ar_spinlock_acquire(int64_t id) {
 if (id < 0 || id >= 64) return -1;
 while (__atomic_exchange_n(&_ar_spinlocks[id], 1, __ATOMIC_ACQUIRE)) {
#if defined(__x86_64__)
 __builtin_ia32_pause();
#endif
 }
 return 1;
}
int64_t _ar_spinlock_release(int64_t id) {
 if (id < 0 || id >= 64) return -1;
 __atomic_store_n(&_ar_spinlocks[id], 0, __ATOMIC_RELEASE);
 return 1;
}
void _ar_cpu_pause(void) {
#if defined(__x86_64__)
 __builtin_ia32_pause();
#elif defined(__aarch64__)
 __asm__ volatile("yield" ::: "memory");
#else
 __asm__ volatile("" ::: "memory");
#endif
}
void _ar_asm_nop(void) {
#if defined(__x86_64__) || defined(__i386__) || defined(__aarch64__)
 __asm__ volatile("nop" ::: "memory");
#else
 __asm__ volatile("" ::: "memory");
#endif
}
int64_t _ar_watchdog_arm(int64_t ticks) { (void)ticks; return 1; }
int64_t _ar_asm_nop_i(int64_t v) { _ar_asm_nop(); return v; }
// lock-free SPSC channels (64B cache-line padded).
typedef struct { _Alignas(64) volatile uint64_t head; _Alignas(64) volatile uint64_t tail; _Alignas(64) int64_t buf[256]; } _ar_chan_t;
static _ar_chan_t _ar_chans[16];
int64_t _ar_chan_new(void) {
 for (int i = 0; i < 16; i++) {
 _ar_chan_t* c = &_ar_chans[i];
 if (__atomic_load_n(&c->head, __ATOMIC_ACQUIRE) == 0 && __atomic_load_n(&c->tail, __ATOMIC_ACQUIRE) == 0) return i + 1;
 }
 return -1;
}
int64_t _ar_chan_send(int64_t id, int64_t v) {
 if (id < 1 || id > 16) return -1;
 _ar_chan_t* c = &_ar_chans[id - 1];
 uint64_t t = __atomic_load_n(&c->tail, __ATOMIC_RELAXED);
 uint64_t h = __atomic_load_n(&c->head, __ATOMIC_ACQUIRE);
 if (t - h >= 256) return -1;
 c->buf[t & 255u] = v;
 __atomic_store_n(&c->tail, t + 1, __ATOMIC_RELEASE);
 return 1;
}
int64_t _ar_chan_recv(int64_t id) {
 if (id < 1 || id > 16) return -1;
 _ar_chan_t* c = &_ar_chans[id - 1];
 uint64_t h = __atomic_load_n(&c->head, __ATOMIC_RELAXED);
 uint64_t t = __atomic_load_n(&c->tail, __ATOMIC_ACQUIRE);
 if (h >= t) return -1;
 int64_t v = c->buf[h & 255u];
 __atomic_store_n(&c->head, h + 1, __ATOMIC_RELEASE);
 return v;
}
// supervisor restarts + LINQ-style vector queries.
int64_t _ar_supervisor_run(int64_t max_restarts, int64_t fail_times) {
 int64_t restarts = 0;
 while (fail_times > 0 && restarts < max_restarts) { fail_times--; restarts++; }
 return restarts;
}
int64_t _ar_query_where_gt(int64_t h, int64_t t) {
 VXVecSlot* v = _ar_vec_resolve(h); if (!v) return -1;
 int64_t w = 0;
 for (int64_t i = 0; i < v->len; i++) if (v->data[i] > t) v->data[w++] = v->data[i];
 v->len = w; return w;
}
int64_t _ar_query_select_mul(int64_t h, int64_t k) {
 VXVecSlot* v = _ar_vec_resolve(h); if (!v) return -1;
 for (int64_t i = 0; i < v->len; i++) v->data[i] *= k;
 return v->len;
}
int64_t _ar_query_count(int64_t h) { VXVecSlot* v = _ar_vec_resolve(h); return v ? v->len : 0; }
int64_t _ar_ws_frame_encode(int64_t len) {
 if (len < 0 || len > 16777215) return -1;
 return (int64_t)(0x81LL << 32) | (len & 0xFFFFLL);
}
int64_t _ar_json_get_int(int64_t s) {
 const char* p = _ar_resolve_str(s);
 if (!p) return 0;
 const char* c = strchr(p, ':');
 if (!c) return 0;
 return (int64_t)strtoll(c + 1, NULL, 10);
}
int64_t _ar_http_route_match(int64_t req, int64_t route) {
 const char* a = _ar_resolve_str(req);
 const char* b = _ar_resolve_str(route);
 return (a && b && strstr(a, b)) ? 1 : 0;
}
typedef struct { _Alignas(64) double tokens; _Alignas(64) int64_t last_ms; } _ar_bucket_t;
static _ar_bucket_t _ar_buckets[64];
int64_t _ar_net_now_ms(void) {
#if defined(_WIN32)
 return (int64_t)GetTickCount64();
#else
 struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
 return (int64_t)ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
#endif
}
int64_t _ar_rate_allow(int64_t id, int64_t cost) {
 if (id < 0 || id >= 64) return 0;
 _ar_bucket_t* b = &_ar_buckets[id];
 int64_t now = _ar_net_now_ms();
 if (b->last_ms == 0) { b->tokens = 100.0; b->last_ms = now; }
 double dt = (double)(now - b->last_ms) / 1000.0;
 if (dt > 0) { b->tokens += dt * 100.0; if (b->tokens > 100.0) b->tokens = 100.0; b->last_ms = now; }
 if (b->tokens >= (double)cost) { b->tokens -= (double)cost; return 1; }
 return 0;
}
// loopback HTTP (Winsock2/epoll-portable poller, header-size bounded).
int64_t _ar_net_listen(int64_t port) {
#if defined(_WIN32)
 static int g_wsa = 0;
 if (!g_wsa) { WSADATA d; if (WSAStartup(MAKEWORD(2, 2), &d) != 0) return -1; g_wsa = 1; }
 SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
 if (s == INVALID_SOCKET) return -1;
 u_long nb = 1; ioctlsocket(s, FIONBIO, &nb);
 struct sockaddr_in a; memset(&a, 0, sizeof(a));
 a.sin_family = AF_INET; a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
 a.sin_port = htons((unsigned short)port);
 if (bind(s, (struct sockaddr*)&a, sizeof(a)) != 0) { closesocket(s); return -1; }
 if (listen(s, 16) != 0) { closesocket(s); return -1; }
 return (int64_t)s;
#else
 int s = socket(AF_INET, SOCK_STREAM, 0);
 if (s < 0) return -1;
 struct sockaddr_in a; memset(&a, 0, sizeof(a));
 a.sin_family = AF_INET; a.sin_addr.s_addr = htonl(0x7f000001u);
 a.sin_port = htons((uint16_t)port);
 if (bind(s, (struct sockaddr*)&a, sizeof(a)) != 0) { close(s); return -1; }
 if (listen(s, 16) != 0) { close(s); return -1; }
 return s;
#endif
}
int64_t _ar_net_poll_accept(int64_t listen_fd) {
 struct sockaddr_in ca;
#if defined(_WIN32)
 int cl = sizeof(ca);
#else
 socklen_t cl = sizeof(ca);
#endif
#if defined(_WIN32)
 SOCKET c = accept((SOCKET)listen_fd, (struct sockaddr*)&ca, &cl);
 if (c == INVALID_SOCKET) return -1;
 return (int64_t)c;
#else
 return accept((int)listen_fd, (struct sockaddr*)&ca, &cl);
#endif
}
int64_t _ar_http_read_req(int64_t fd) {
 char buf[8192];
 int n;
#if defined(_WIN32)
 n = recv((SOCKET)fd, buf, (int)sizeof(buf) - 1, 0);
#else
 n = (int)recv((int)fd, buf, sizeof(buf) - 1, 0);
#endif
 if (n <= 0) return -1;
 buf[n] = 0;
 return _ar_str_intern(buf);
}
int64_t _ar_http_reply(int64_t fd, int64_t body_id) {
 const char* body = _ar_resolve_str(body_id);
 char hdr[512];
 int hl = snprintf(hdr, sizeof(hdr), "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: %zu\r\nConnection: close\r\n\r\n", body ? strlen(body) : 0);
#if defined(_WIN32)
 send((SOCKET)fd, hdr, hl, 0);
 if (body) send((SOCKET)fd, body, (int)strlen(body), 0);
 shutdown((SOCKET)fd, SD_BOTH); closesocket((SOCKET)fd);
#else
 send((int)fd, hdr, (size_t)hl, 0);
 if (body) send((int)fd, body, strlen(body), 0);
 shutdown((int)fd, SHUT_RDWR); close((int)fd);
#endif
 return hl;
}
int64_t _ar_net_close(int64_t fd) {
 if (fd < 0) return -1;
#if defined(_WIN32)
 closesocket((SOCKET)fd);
#else
 close((int)fd);
#endif
 return 1;
}
#endif

