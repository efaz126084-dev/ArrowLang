
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline float v3_len(v3 a) { return sqrtf(v3_dot(a, a)); }
static inline v3 v3_norm(v3 a) { float l = v3_len(a); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static float g_time = 0.0f;

/* Complex 3D Scene SDF: Rotating Interlocked Torus-Knot + 4 Carved Pillars + Floor */
static float map_scene(v3 p, int* out_mat) {
    /* 1. Ground plane at y = -1.35 */
    float d_floor = p.y + 1.35f;
    int mat = 1;
    float d = d_floor;

    /* 2. Rotating complex 3D Torus-Knot at center */
    float ct = cosf(g_time), st = sinf(g_time);
    v3 q = { p.x * ct - p.z * st, p.y - 0.15f * sinf(g_time * 1.7f), p.x * st + p.z * ct };
    float r_xz = sqrtf(q.x * q.x + q.z * q.z) - 0.95f;
    float ang = atan2f(q.z, q.x);
    float twist = 3.0f * ang + g_time * 1.5f;
    float kx = r_xz * cosf(twist) - q.y * sinf(twist);
    float ky = r_xz * sinf(twist) + q.y * cosf(twist);
    float d_knot = sqrtf((kx - 0.28f)*(kx - 0.28f) + ky*ky) - 0.19f;
    if (d_knot < d) { d = d_knot; mat = 2; }

    /* Inner glowing energy core sphere */
    float d_core = v3_len(q) - 0.34f;
    if (d_core < d) { d = d_core; mat = 3; }

    /* 3. Four symmetric architectural columns around the sculpture */
    float px = fabsf(p.x) - 1.85f;
    float pz = fabsf(p.z) - 1.85f;
    float cyl = sqrtf(px*px + pz*pz) - (0.22f + 0.03f * sinf(p.y * 8.0f));
    float d_pil = fmaxf(cyl, fabsf(p.y) - 1.6f);
    if (d_pil < d) { d = d_pil; mat = 4; }

    if (out_mat) *out_mat = mat;
    return d;
}

static v3 calc_normal(v3 p) {
    const float e = 0.002f;
    float dx = map_scene((v3){p.x+e, p.y, p.z}, NULL) - map_scene((v3){p.x-e, p.y, p.z}, NULL);
    float dy = map_scene((v3){p.x, p.y+e, p.z}, NULL) - map_scene((v3){p.x, p.y-e, p.z}, NULL);
    float dz = map_scene((v3){p.x, p.y, p.z+e}, NULL) - map_scene((v3){p.x, p.y, p.z-e}, NULL);
    return v3_norm((v3){dx, dy, dz});
}

static float calc_soft_shadow(v3 ro, v3 rd) {
    float res = 1.0f, t = 0.04f;
    for (int i = 0; i < 28; ++i) {
        float h = map_scene(v3_add(ro, v3_mul(rd, t)), NULL);
        if (h < 0.001f) return 0.12f;
        res = fminf(res, 10.0f * h / t);
        t += arrow_clampf(h, 0.02f, 0.35f);
        if (t > 6.5f) break;
    }
    return arrow_clampf(res, 0.12f, 1.0f);
}

static v3 shade_ray(v3 ro, v3 rd, int depth) {
    float t = 0.0f;
    int mat = 0;
    for (int i = 0; i < 72; ++i) {
        v3 p = v3_add(ro, v3_mul(rd, t));
        float h = map_scene(p, &mat);
        if (h < 0.002f) {
            v3 n = calc_normal(p);
            v3 light_dir = v3_norm((v3){0.65f, 0.85f, -0.55f});
            float diff = arrow_clampf(v3_dot(n, light_dir), 0.0f, 1.0f);
            float sh = calc_soft_shadow(v3_add(p, v3_mul(n, 0.01f)), light_dir);
            v3 half_v = v3_norm(v3_sub(light_dir, rd));
            float spec = powf(arrow_clampf(v3_dot(n, half_v), 0.0f, 1.0f), 48.0f);

            v3 base = {0.8f, 0.8f, 0.85f};
            if (mat == 1) {
                int chk = ((int)floorf(p.x * 1.5f) + (int)floorf(p.z * 1.5f)) & 1;
                base = chk ? (v3){0.14f, 0.18f, 0.25f} : (v3){0.72f, 0.76f, 0.82f};
            } else if (mat == 2) {
                base = (v3){0.96f, 0.74f, 0.24f}; /* Gold Metallic Torus-Knot */
            } else if (mat == 3) {
                return (v3){0.15f, 0.92f, 1.0f};   /* Cyan Plasma Core */
            } else if (mat == 4) {
                base = (v3){0.55f, 0.72f, 0.95f}; /* Crystal Marble Pillars */
            }

            v3 col = v3_add(v3_mul(base, diff * sh + 0.16f), (v3){spec * sh, spec * sh * 0.9f, spec * sh * 0.8f});
            if (depth == 0 && (mat == 1 || mat == 2)) {
                v3 refl_rd = v3_sub(rd, v3_mul(n, 2.0f * v3_dot(rd, n)));
                v3 refl_col = shade_ray(v3_add(p, v3_mul(n, 0.015f)), refl_rd, 1);
                float kr = (mat == 2) ? 0.42f : 0.24f;
                col = v3_add(v3_mul(col, 1.0f - kr), v3_mul(refl_col, kr));
            }
            float fog = expf(-0.045f * t * t);
            v3 sky = {0.06f, 0.12f, 0.24f};
            return v3_add(v3_mul(col, fog), v3_mul(sky, 1.0f - fog));
        }
        t += h;
        if (t > 14.0f) break;
    }
    float sky_t = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    return (v3){arrow_fma_lerp(0.05f, 0.16f, sky_t), arrow_fma_lerp(0.09f, 0.36f, sky_t), arrow_fma_lerp(0.20f, 0.72f, sky_t)};
}

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    const int W = 720, H = 405;
    WNDCLASSA wc = {0};
    wc.lpfnWndProc = WndProc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "ArrowComplex3D";
    RegisterClassA(&wc);

    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Complex 3D Raymarched Torus-Knot & Reflective Temple (ESC to close)",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);

    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0};
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = W;
    bmi.bmiHeader.biHeight = -H;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    HDC hdc = GetDC(hwnd);
    MSG msg;
    for (int f = 0; f < 400; ++f) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        g_time = (float)f * 0.035f;
        float cam_a = g_time * 0.45f;
        v3 ro = { sinf(cam_a) * 3.8f, 0.75f + 0.25f * sinf(g_time * 0.6f), -cosf(cam_a) * 3.8f };
        v3 fwd = v3_norm(v3_sub((v3){0.0f, -0.15f, 0.0f}, ro));
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.75f), v3_mul(up, v * 0.75f)), fwd));
                v3 c = shade_ray(ro, rd, 0);
                uint32_t R = (uint32_t)(arrow_clampf(c.x / (1.0f + c.x), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(c.y / (1.0f + c.y), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(c.z / (1.0f + c.z), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(10);
    }
    ReleaseDC(hwnd, hdc);
    free(fb);
    return 0;
}
