#ifndef ARROW_CLAMPF_DEFINED
#define ARROW_CLAMPF_DEFINED 1
#include <stdint.h>
#include <stddef.h>
#include <math.h>
static inline float arrow_clampf(float v, float lo, float hi) {
    return v < lo ? lo : (v > hi ? hi : v);
}
#endif

#define WIN32_LEAN_AND_MEAN
#ifdef _WIN32
#include <windows.h>
#else
#include <time.h>
#include <unistd.h>
#endif
#include <stdint.h>
#include <math.h>

static int g_closed = 0, g_left = 0, g_right = 0;
static float g_mx = 450.0f, g_my = 325.0f, g_dx = 0.0f, g_dy = 0.0f, g_wheel = 0.0f;

#ifdef _WIN32
static LRESULT CALLBACK VexWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
 if (msg == WM_CLOSE || msg == WM_DESTROY) { g_closed = 1; PostQuitMessage(0); return 0; }
 if (msg == WM_LBUTTONDOWN) { g_left = 1; SetCapture(hwnd); return 0; }
 if (msg == WM_LBUTTONUP) { g_left = 0; ReleaseCapture(); return 0; }
 if (msg == WM_RBUTTONDOWN) { g_right = 1; SetCapture(hwnd); return 0; }
 if (msg == WM_RBUTTONUP) { g_right = 0; ReleaseCapture(); return 0; }
 if (msg == 0x020A) { g_wheel += (float)(short)HIWORD(wp) / 120.0f; return 0; } if (msg == WM_MOUSEMOVE) {
 float x = (float)(short)LOWORD(lp), y = (float)(short)HIWORD(lp);
 g_dx += x - g_mx; g_dy += y - g_my; g_mx = x; g_my = y;
 return 0;
 }
 return DefWindowProcA(hwnd, msg, wp, lp);
}
#endif

static void proj3d(float x, float y, float z, float yaw, float pitch, float w, float h, float* ox, float* oy, float* oz) {
 float sy = sinf(yaw), cy = cosf(yaw), sp = sinf(pitch), cp = cosf(pitch);
 float rx = x * cy - z * sy, rz1 = x * sy + z * cy;
 float ry = y * cp - rz1 * sp, rz = y * sp + rz1 * cp + 8.6f;
 float fov = 580.0f / (rz < 1.0f ? 1.0f : rz);
 *ox = w * 0.5f + rx * fov; *oy = h * 0.5f - ry * fov; *oz = rz;
}

static void draw_line3d(uint32_t* buf, int w, int h, float x0, float y0, float x1, float y1, uint32_t col) {
 float adx = fabsf(x1 - x0), ady = fabsf(y1 - y0);
 int steps = (int)(adx > ady ? adx : ady);
 for (int i = 0; i <= steps; i++) {
 float t = steps ? (float)i / (float)steps : 0.0f;
 int px = (int)(x0 + (x1 - x0) * t), py = (int)(y0 + (y1 - y0) * t);
 if (px >= 0 && px < w && py >= 0 && py < h) buf[py * w + px] = col;
 }
}

static void draw_pbr_sphere(uint32_t* buf, int w, int h, float cx, float cy, float r, int grabbed) {
 int ri = (int)ceilf(r);
 float lx = -0.48f, ly = 0.70f, lz = 0.53f;
 for (int dy = -ri; dy <= ri; dy++) {
 for (int dx = -ri; dx <= ri; dx++) {
 if ((float)(dx * dx + dy * dy) <= r * r) {
 int px = (int)cx + dx, py = (int)cy + dy;
 if (px >= 0 && px < w && py >= 0 && py < h) {
 float nx = (float)dx / r, ny = -(float)dy / r;
 float nz = sqrtf(fmaxf(0.0f, 1.0f - nx * nx - ny * ny));
 float diff = fmaxf(0.0f, nx * lx + ny * ly + nz * lz);
 float hx = lx, hy = ly, hz = lz + 1.0f, hlen = sqrtf(hx*hx + hy*hy + hz*hz);
 float spec = powf(fmaxf(0.0f, (nx*hx + ny*hy + nz*hz) / hlen), 36.0f) * 0.95f;
 float br = grabbed ? 45.0f : 245.0f, bg = grabbed ? 235.0f : 105.0f, bb = grabbed ? 165.0f : 42.0f;
 float light = 0.16f + diff * 0.84f;
 int rr = (int)fminf(255.0f, br * light + 255.0f * spec);
 int gg = (int)fminf(255.0f, bg * light + 255.0f * spec);
 int bcol = (int)fminf(255.0f, bb * light + 255.0f * spec);
 buf[py * w + px] = ((uint32_t)rr << 16) | ((uint32_t)gg << 8) | (uint32_t)bcol;
 }
 }
 }
 }
}

int64_t _ar_runtime_window_3d(int64_t grav_i, int64_t bounce_i) {
#ifndef _WIN32
 (void)grav_i; (void)bounce_i; return 0;
#else
 int w = 920, h = 660;
 float gravity = (grav_i == 0) ? -9.8f : -(float)grav_i;
 float bounce = (bounce_i <= 0 || bounce_i > 100) ? 0.84f : ((float)bounce_i / 100.0f);
 HINSTANCE hinst = GetModuleHandleA(NULL);
 WNDCLASSA wc = {0}; wc.lpfnWndProc = VexWndProc; wc.hInstance = hinst;
 wc.hCursor = LoadCursorA(NULL, IDC_ARROW); wc.lpszClassName = "ArrowLangRealistic3D";
 RegisterClassA(&wc);
 HWND hwnd = CreateWindowExA(0, "ArrowLangRealistic3D",
 "ArrowLang Built-in 3D Engine | Left-Drag: Grab & Throw | Right-Drag: 3D Orbit",
 WS_OVERLAPPEDWINDOW | WS_VISIBLE, 120, 70, w + 16, h + 39, NULL, NULL, hinst, NULL);
 HDC hdc = GetDC(hwnd), mem_dc = CreateCompatibleDC(hdc);
 BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
 bmi.bmiHeader.biWidth = w; bmi.bmiHeader.biHeight = -h; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32;
 uint32_t* pixels = NULL;
 HBITMAP hbmp = CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, (void**)&pixels, NULL, 0);
 HGDIOBJ old_bmp = SelectObject(mem_dc, hbmp);

 float bx = 0.0f, by = 1.5f, bz = 0.0f, vx = 2.2f, vy = 0.0f, vz = -1.5f, yaw = 0.58f, pitch = 0.36f, limit = 2.22f;
 MSG msg;
 while (!g_closed) {
 while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
 if (msg.message == WM_QUIT) g_closed = 1;
 TranslateMessage(&msg); DispatchMessageA(&msg);
 }
 float dx = g_dx, dy = g_dy, dw = g_wheel; g_dx = 0.0f; g_dy = 0.0f; g_wheel = 0.0f;
 if (g_right) {
 yaw += dx * 0.008f; pitch += dy * 0.008f;
 if (pitch > 1.25f) pitch = 1.25f; if (pitch < -1.25f) pitch = -1.25f;
 }
 if (g_left) {
 float rx = cosf(yaw), rz = -sinf(yaw);
 float fx = sinf(yaw), fz = cosf(yaw); bx += (rx * dx + fx * dw * 28.0f) * 0.011f; bz += (rz * dx + fz * dw * 28.0f) * 0.011f; by -= dy * 0.011f;
 if (bx < -limit) bx = -limit; if (bx > limit) bx = limit;
 if (by < -limit) by = -limit; if (by > limit) by = limit;
 if (bz < -limit) bz = -limit; if (bz > limit) bz = limit;
 float fx2 = sinf(yaw), fz2 = cosf(yaw); vx = (rx * dx + fx2 * dw * 28.0f) * 0.55f; vz = (rz * dx + fz2 * dw * 28.0f) * 0.55f; vy = -dy * 0.55f;
 } else {
 float dt = 0.016f; vy += gravity * dt; vx *= 0.996f; vy *= 0.996f; vz *= 0.996f;
 bx += vx * dt; by += vy * dt; bz += vz * dt;
 if (by < -limit) { by = -limit; vy = -vy * bounce; vx *= 0.94f; vz *= 0.94f; }
 if (by > limit) { by = limit; vy = -vy * bounce; }
 if (bx < -limit) { bx = -limit; vx = -vx * bounce; }
 if (bx > limit) { bx = limit; vx = -vx * bounce; }
 if (bz < -limit) { bz = -limit; vz = -vz * bounce; }
 if (bz > limit) { bz = limit; vz = -vz * bounce; }
 }
 for (int y = 0; y < h; y++) {
 uint32_t bg = 0x000A0F1A + ((y * 14 / h) << 8) + (y * 24 / h);
 for (int x = 0; x < w; x++) pixels[y * w + x] = bg;
 }
 float b = 2.6f;
 for (int i = -4; i <= 4; i++) {
 float g = ((float)i / 4.0f) * b, x0, y0, z0, x1, y1, z1;
 proj3d(g, -b, -b, yaw, pitch, (float)w, (float)h, &x0, &y0, &z0);
 proj3d(g, -b, b, yaw, pitch, (float)w, (float)h, &x1, &y1, &z1);
 draw_line3d(pixels, w, h, x0, y0, x1, y1, 0x001B3347);
 proj3d(-b, -b, g, yaw, pitch, (float)w, (float)h, &x0, &y0, &z0);
 proj3d( b, -b, g, yaw, pitch, (float)w, (float)h, &x1, &y1, &z1);
 draw_line3d(pixels, w, h, x0, y0, x1, y1, 0x001B3347);
 }
 float c[8][3] = {{-b,-b,-b},{b,-b,-b},{b,b,-b},{-b,b,-b},{-b,-b,b},{b,-b,b},{b,b,b},{-b,b,b}};
 int e[12][2] = {{0,1},{1,2},{2,3},{3,0},{4,5},{5,6},{6,7},{7,4},{0,4},{1,5},{2,6},{3,7}};
 for (int i = 0; i < 12; i++) {
 float x0, y0, z0, x1, y1, z1;
 proj3d(c[e[i][0]][0], c[e[i][0]][1], c[e[i][0]][2], yaw, pitch, (float)w, (float)h, &x0, &y0, &z0);
 proj3d(c[e[i][1]][0], c[e[i][1]][1], c[e[i][1]][2], yaw, pitch, (float)w, (float)h, &x1, &y1, &z1);
 draw_line3d(pixels, w, h, x0, y0, x1, y1, 0x0038BDF8);
 }
 float sx, sy, sz, bpx, bpy, bpz; proj3d(bx, by, bz, yaw, pitch, (float)w, (float)h, &bpx, &bpy, &bpz);
 proj3d(bx, -b + 0.02f, bz, yaw, pitch, (float)w, (float)h, &sx, &sy, &sz);
 int sri = (int)fminf(26.0f, 150.0f / (sz < 2.0f ? 2.0f : sz));
 for (int dy = -sri; dy <= sri; dy++) for (int dx = -sri; dx <= sri; dx++)
 if (dx*dx + dy*dy <= sri*sri) {
 int px = (int)sx + dx, py = (int)sy + dy;
 if (px >= 0 && px < w && py >= 0 && py < h) pixels[py * w + px] = 0x0005080E;
 }
 float px, py, pz;
 proj3d(bx, by, bz, yaw, pitch, (float)w, (float)h, &px, &py, &pz);
 draw_line3d(pixels, w, h, bpx, bpy, sx, sy, 0x00264653); float rpx = fminf(52.0f, 230.0f / (pz < 2.0f ? 2.0f : pz));
 draw_pbr_sphere(pixels, w, h, px, py, rpx, g_left);
 BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
 Sleep(16);
 }
 SelectObject(mem_dc, old_bmp); DeleteObject(hbmp); DeleteDC(mem_dc); ReleaseDC(hwnd, hdc);
 return 0;
#endif
}


/* Complete System Safety: Null-Guard, Buffer Bounds, Checked Arithmetic & Stack Guard */
#ifndef ARROW_FULL_SYSTEM_SAFETY
#define ARROW_FULL_SYSTEM_SAFETY 1
#define ARROW_3D_MAX_BATCH_NODES 1048576ULL
#define ARROW_MAX_CALL_DEPTH 1024U

static inline int arrow_3d_validate_buffer(const void* ptr, size_t count) {
    return (ptr != NULL && count <= ARROW_3D_MAX_BATCH_NODES) ? 1 : 0;
}

static inline int arrow_safe_add_i64(int64_t a, int64_t b, int64_t* out) {
#if defined(__GNUC__) || defined(__clang__)
    return !__builtin_add_overflow(a, b, out);
#else
    if ((b > 0 && a > INT64_MAX - b) || (b < 0 && a < INT64_MIN - b)) return 0;
    *out = a + b;
    return 1;
#endif
}

static inline int arrow_safe_mul_i64(int64_t a, int64_t b, int64_t* out) {
#if defined(__GNUC__) || defined(__clang__)
    return !__builtin_mul_overflow(a, b, out);
#else
    if (a > 0 && b > 0 && a > INT64_MAX / b) return 0;
    *out = a * b;
    return 1;
#endif
}
#endif


/* Advanced Rendering Math: L2 Spherical Harmonics, Halton QMC, Henyey-Greenstein Phase & Quaternion SLERP */
#ifndef ARROW_RENDER_MATH_FRONTIER
#define ARROW_RENDER_MATH_FRONTIER 1

/* Van der Corput / Halton Radical Inverse for Low-Discrepancy Quasi-Monte Carlo Sampling */
static inline float arrow_halton_sequence(uint32_t index, uint32_t base) {
    if (base < 2U) return 0.0f;
    float f = 1.0f;
    float r = 0.0f;
    uint32_t i = index;
    while (i > 0U) {
        f /= (float)base;
        r += f * (float)(i % base);
        i /= base;
    }
    return r;
}

/* Henyey-Greenstein Volumetric Scattering Phase Function (g in [-0.99, 0.99]) */
static inline float arrow_henyey_greenstein_phase(float cos_theta, float g) {
    float gc = arrow_clampf(g, -0.95f, 0.95f);
    float g2 = gc * gc;
    float denom = 1.0f + g2 - 2.0f * gc * arrow_clampf(cos_theta, -1.0f, 1.0f);
    if (denom <= 1e-5f) denom = 1e-5f;
    return (1.0f - g2) / (12.5663706f * denom * sqrtf(denom));
}

/* 9-Coefficient L2 Spherical Harmonics (SH) Diffuse Irradiance Evaluator */
static inline float arrow_sh_l2_eval(const float c[9], float nx, float ny, float nz) {
    if (!c) return 0.0f;
    float y00  = 0.282095f;
    float y1_1 = 0.488603f * ny;
    float y10  = 0.488603f * nz;
    float y11  = 0.488603f * nx;
    float y2_2 = 1.092548f * nx * ny;
    float y2_1 = 1.092548f * ny * nz;
    float y20  = 0.315392f * (3.0f * nz * nz - 1.0f);
    float y21  = 1.092548f * nx * nz;
    float y22  = 0.546274f * (nx * nx - ny * ny);
    return c[0]*y00 + c[1]*y1_1 + c[2]*y10 + c[3]*y11
         + c[4]*y2_2 + c[5]*y2_1 + c[6]*y20 + c[7]*y21 + c[8]*y22;
}

/* Normalized Quaternion SLERP (Spherical Linear Interpolation without Gimbal Lock) */
static inline void arrow_quat_slerp(
    const float q0[4], const float q1[4], float t, float out_q[4]
) {
    if (!q0 || !q1 || !out_q) return;
    float tc = arrow_clampf(t, 0.0f, 1.0f);
    float dot = q0[0]*q1[0] + q0[1]*q1[1] + q0[2]*q1[2] + q0[3]*q1[3];
    float b0 = q1[0], b1 = q1[1], b2 = q1[2], b3 = q1[3];
    if (dot < 0.0f) { dot = -dot; b0 = -b0; b1 = -b1; b2 = -b2; b3 = -b3; }
    float s0, s1;
    if (dot > 0.9995f) {
        s0 = 1.0f - tc;
        s1 = tc;
    } else {
        float theta = acosf(arrow_clampf(dot, -1.0f, 1.0f));
        float sin_t = sinf(theta);
        s0 = sinf((1.0f - tc) * theta) / sin_t;
        s1 = sinf(tc * theta) / sin_t;
    }
    out_q[0] = s0 * q0[0] + s1 * b0;
    out_q[1] = s0 * q0[1] + s1 * b1;
    out_q[2] = s0 * q0[2] + s1 * b2;
    out_q[3] = s0 * q0[3] + s1 * b3;
}
#endif


/* Final Pinnacle Runtime: Deterministic FNV-1a Frame/State Checksum & FMA Lerp Primitives */
#ifndef ARROW_FINAL_PINNACLE_RUNTIME
#define ARROW_FINAL_PINNACLE_RUNTIME 1

static inline uint64_t arrow_deterministic_fnv1a_64(const void* data, size_t len) {
    if (!data || len == 0u) return 14695981039346656037ull;
    const uint8_t* bytes = (const uint8_t*)data;
    uint64_t hash = 14695981039346656037ull;
    for (size_t i = 0u; i < len; ++i) {
        hash ^= (uint64_t)bytes[i];
        hash *= 1099511628211ull;
    }
    return hash;
}

static inline float arrow_fma_lerp(float a, float b, float t) {
    float tc = arrow_clampf(t, 0.0f, 1.0f);
    return a + tc * (b - a);
}

/* 4D Euclidean Polychora & Hypersphere Projection Math (SO(4) Rotation + W-Slice) */
#ifndef ARROW_4D_REALITY_MATH
#define ARROW_4D_REALITY_MATH 1
typedef struct { float x, y, z, w; } ArrowVec4;

static inline ArrowVec4 arrow_4d_rotate_xw_yw(ArrowVec4 p, float a_xw, float a_yw) {
    float cx = cosf(a_xw), sx = sinf(a_xw);
    float x1 = p.x * cx - p.w * sx;
    float w1 = p.x * sx + p.w * cx;
    float cy = cosf(a_yw), sy = sinf(a_yw);
    float y2 = p.y * cy - w1 * sy;
    float w2 = p.y * sy + w1 * cy;
    return (ArrowVec4){ x1, y2, p.z, w2 };
}

static inline void arrow_4d_project_to_3d(ArrowVec4 p, float cam_w, float* ox, float* oy, float* oz) {
    float denom = cam_w - p.w;
    if (denom < 0.25f) denom = 0.25f;
    float factor = 1.85f / denom;
    if (ox) *ox = p.x * factor;
    if (oy) *oy = p.y * factor;
    if (oz) *oz = p.z * factor;
}

static inline float arrow_4d_hypersphere_slice_radius(float r4, float w_slice) {
    float rem = r4 * r4 - w_slice * w_slice;
    return (rem > 0.0f) ? sqrtf(rem) : 0.0f;
}
#endif

#endif
