
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

typedef struct { float x, y, z, w; } v4;
typedef struct { float x, y, z; } v3;

static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static int g_mode = 0; /* 0:Glome, 1:Tesseract, 2:Duocylinder, 3:Spheritorus, 4:5-Cell Simplex, 5:4D Twist Morph */
static float g_w_slice = 0.0f;
static float g_rot_xw = 0.45f, g_rot_yw = 0.35f, g_rot_zw = 0.20f;

/* Full 4D SO(4) Rotation across XW, YW, and ZW 4D planes */
static inline v4 rot4d_full(v4 p, float axw, float ayw, float azw) {
    float c1 = cosf(axw), s1 = sinf(axw);
    float x1 = p.x * c1 - p.w * s1, w1 = p.x * s1 + p.w * c1;
    float c2 = cosf(ayw), s2 = sinf(ayw);
    float y2 = p.y * c2 - w1 * s2, w2 = p.y * s2 + w1 * c2;
    float c3 = cosf(azw), s3 = sinf(azw);
    float z3 = p.z * c3 - w2 * s3, w3 = p.z * s3 + w2 * c3;
    return (v4){x1, y2, z3, w3};
}

/* Exact 4D Signed Distance Field (SDF) for 6 Solid 4D Objects */
static float sdf_4d_object(v3 p3) {
    v4 p = rot4d_full((v4){p3.x, p3.y, p3.z, g_w_slice}, g_rot_xw, g_rot_yw, g_rot_zw);
    if (g_mode == 0) {
        /* 1. Solid 4D Hypersphere (Glome) */
        return sqrtf(p.x*p.x + p.y*p.y + p.z*p.z + p.w*p.w) - 1.38f;
    } else if (g_mode == 1) {
        /* 2. Solid 4D Hypercube (Tesseract) */
        float qx = fabsf(p.x) - 0.92f, qy = fabsf(p.y) - 0.92f;
        float qz = fabsf(p.z) - 0.92f, qw = fabsf(p.w) - 0.92f;
        float ox = fmaxf(qx, 0.0f), oy = fmaxf(qy, 0.0f), oz = fmaxf(qz, 0.0f), ow = fmaxf(qw, 0.0f);
        return sqrtf(ox*ox + oy*oy + oz*oz + ow*ow) + fminf(fmaxf(fmaxf(qx, qy), fmaxf(qz, qw)), 0.0f) - 0.04f;
    } else if (g_mode == 2) {
        /* 3. Solid 4D Duocylinder */
        float d1 = sqrtf(p.x*p.x + p.y*p.y) - 1.05f;
        float d2 = sqrtf(p.z*p.z + p.w*p.w) - 1.05f;
        float ox = fmaxf(d1, 0.0f), oy = fmaxf(d2, 0.0f);
        return sqrtf(ox*ox + oy*oy) + fminf(fmaxf(d1, d2), 0.0f) - 0.04f;
    } else if (g_mode == 3) {
        /* 4. Solid 4D Spheritorus */
        float r_xyz = sqrtf(p.x*p.x + p.y*p.y + p.z*p.z) - 1.05f;
        return sqrtf(r_xyz*r_xyz + p.w*p.w) - 0.42f;
    } else if (g_mode == 4) {
        /* 5. Solid 4D Pentachoron (5-Cell Simplex) via 5 half-space planes */
        float d1 = ( p.x + p.y + p.z - 0.45f * p.w) * 0.54f - 0.85f;
        float d2 = ( p.x - p.y - p.z - 0.45f * p.w) * 0.54f - 0.85f;
        float d3 = (-p.x + p.y - p.z - 0.45f * p.w) * 0.54f - 0.85f;
        float d4 = (-p.x - p.y + p.z - 0.45f * p.w) * 0.54f - 0.85f;
        float d5 = p.w - 0.95f;
        return fmaxf(fmaxf(fmaxf(d1, d2), fmaxf(d3, d4)), d5) - 0.04f;
    } else {
        /* 6. Solid 4D Clifford Torus / Hyper-Wave Crystal */
        float r1 = sqrtf(p.x*p.x + p.w*p.w) - 0.88f;
        float r2 = sqrtf(p.y*p.y + p.z*p.z) - 0.88f;
        return sqrtf(r1*r1 + r2*r2) - 0.36f;
    }
}

static float map_world(v3 p, int* mat) {
    float d_floor = p.y + 1.55f;
    float d_obj = sdf_4d_object(p);
    if (d_floor > d_obj) { if (mat) *mat = 2; return d_obj; }
    if (mat) *mat = 1;
    return d_floor;
}

static v3 calc_normal(v3 p) {
    const float e = 0.0025f;
    float dx = map_world((v3){p.x+e, p.y, p.z}, NULL) - map_world((v3){p.x-e, p.y, p.z}, NULL);
    float dy = map_world((v3){p.x, p.y+e, p.z}, NULL) - map_world((v3){p.x, p.y-e, p.z}, NULL);
    float dz = map_world((v3){p.x, p.y, p.z+e}, NULL) - map_world((v3){p.x, p.y, p.z-e}, NULL);
    return v3_norm((v3){dx, dy, dz});
}

static float soft_shadow(v3 ro, v3 rd) {
    float res = 1.0f, t = 0.04f;
    for (int i = 0; i < 24; ++i) {
        float h = map_world(v3_add(ro, v3_mul(rd, t)), NULL);
        if (0.001f > h) return 0.15f;
        res = fminf(res, 9.0f * h / t);
        t += arrow_clampf(h, 0.03f, 0.35f);
        if (t > 6.0f) break;
    }
    return arrow_clampf(res, 0.15f, 1.0f);
}

static v3 shade_ray(v3 ro, v3 rd, int depth) {
    float t = 0.0f;
    int mat = 0;
    for (int i = 0; i < 64; ++i) {
        v3 p = v3_add(ro, v3_mul(rd, t));
        float h = map_world(p, &mat);
        if (0.002f > h) {
            v3 n = calc_normal(p);
            v3 ldir = v3_norm((v3){0.6f, 0.85f, -0.55f});
            float diff = arrow_clampf(v3_dot(n, ldir), 0.0f, 1.0f);
            float sh = soft_shadow(v3_add(p, v3_mul(n, 0.015f)), ldir);
            v3 hv = v3_norm(v3_sub(ldir, rd));
            float spec = powf(arrow_clampf(v3_dot(n, hv), 0.0f, 1.0f), 48.0f);

            v3 base;
            if (mat == 1) {
                int chk = ((int)floorf(p.x * 1.4f) + (int)floorf(p.z * 1.4f)) & 1;
                base = chk ? (v3){0.12f, 0.16f, 0.24f} : (v3){0.65f, 0.70f, 0.78f};
            } else {
                float w_norm = arrow_clampf(0.5f + g_w_slice * 0.35f, 0.0f, 1.0f);
                base = (v3){ arrow_fma_lerp(0.15f, 0.98f, w_norm), arrow_fma_lerp(0.85f, 0.45f, w_norm), arrow_fma_lerp(0.98f, 0.20f, w_norm) };
            }
            float fresnel = powf(1.0f - arrow_clampf(v3_dot(n, v3_mul(rd, -1.0f)), 0.0f, 1.0f), 3.0f);
            v3 col = v3_add(v3_mul(base, diff * sh + 0.18f), (v3){spec*sh + fresnel*0.25f, spec*sh*0.9f + fresnel*0.35f, spec*sh*0.8f + fresnel*0.5f});

            /* Raytraced Planar Reflection on Marble Floor */
            if (depth == 0 && mat == 1) {
                v3 refl_rd = v3_sub(rd, v3_mul(n, 2.0f * v3_dot(rd, n)));
                v3 refl_col = shade_ray(v3_add(p, v3_mul(n, 0.02f)), refl_rd, 1);
                col = v3_add(v3_mul(col, 0.72f), v3_mul(refl_col, 0.28f));
            }
            float fog = expf(-0.032f * t * t);
            v3 sky = {0.06f, 0.10f, 0.18f};
            return v3_add(v3_mul(col, fog), v3_mul(sky, 1.0f - fog));
        }
        t += h;
        if (t > 12.0f) break;
    }
    float st = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    return (v3){arrow_fma_lerp(0.05f, 0.14f, st), arrow_fma_lerp(0.08f, 0.28f, st), arrow_fma_lerp(0.16f, 0.56f, st)};
}

static int g_drag = 0, g_lx = 0, g_ly = 0;
static LRESULT CALLBACK Solid4DProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_LBUTTONDOWN) { g_drag = 1; g_lx = LOWORD(lp); g_ly = HIWORD(lp); }
    if (msg == WM_LBUTTONUP) { g_drag = 0; }
    if (msg == WM_MOUSEMOVE && g_drag) {
        int nx = LOWORD(lp), ny = HIWORD(lp);
        g_rot_xw += (float)(nx - g_lx) * 0.01f;
        g_rot_yw += (float)(ny - g_ly) * 0.01f;
        g_lx = nx; g_ly = ny;
    }
    if (msg == WM_KEYDOWN) {
        if (wp >= '1' && wp <= '6') g_mode = (int)(wp - '1');
        if (wp == 'R') { g_w_slice = 0.0f; g_rot_xw = 0.45f; g_rot_yw = 0.35f; g_rot_zw = 0.20f; }
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    const int W = 680, H = 382;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = Solid4DProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowSolid4DAdv";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Solid 4D Engine ? [W/S or Up/Down]: Push In/Out of 4D | [Mouse Drag or A/D/Q/E]: Rotate 4D | [1-6]: 6 Solid 4D Shapes | [Space]: Auto",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    int auto_sweep = 0, prev_sp = 0;
    float cam_yaw = 0.0f, t = 0.0f;
    MSG msg;

    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.03f;
        int cur_sp = (GetAsyncKeyState(VK_SPACE) & 0x8000) != 0;
        if (cur_sp && !prev_sp) auto_sweep = !auto_sweep;
        prev_sp = cur_sp;

        if (GetAsyncKeyState('W') & 0x8000 || GetAsyncKeyState(VK_UP) & 0x8000)
            g_w_slice = arrow_clampf(g_w_slice + 0.035f, -1.65f, 1.65f);
        if (GetAsyncKeyState('S') & 0x8000 || GetAsyncKeyState(VK_DOWN) & 0x8000)
            g_w_slice = arrow_clampf(g_w_slice - 0.035f, -1.65f, 1.65f);
        if (auto_sweep) g_w_slice = sinf(t * 0.9f) * 1.45f;

        if (GetAsyncKeyState('A') & 0x8000) g_rot_xw -= 0.04f;
        if (GetAsyncKeyState('D') & 0x8000) g_rot_xw += 0.04f;
        if (GetAsyncKeyState('Q') & 0x8000) g_rot_yw -= 0.04f;
        if (GetAsyncKeyState('E') & 0x8000) g_rot_yw += 0.04f;
        if (GetAsyncKeyState('Z') & 0x8000) g_rot_zw -= 0.04f;
        if (GetAsyncKeyState('X') & 0x8000) g_rot_zw += 0.04f;
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) cam_yaw -= 0.04f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) cam_yaw += 0.04f;

        v3 ro = { sinf(cam_yaw) * 3.8f, 0.75f, -cosf(cam_yaw) * 3.8f };
        v3 fwd = v3_norm(v3_sub((v3){0, -0.15f, 0}, ro));
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.75f), v3_mul(up, v * 0.75f)), fwd));
                v3 c = shade_ray(ro, rd, 0);
                uint32_t R = (uint32_t)(arrow_clampf(c.x / (1.0f + 0.45f * c.x), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(c.y / (1.0f + 0.45f * c.y), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(c.z / (1.0f + 0.45f * c.z), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }

        int bar_x0 = W/2 - 140, bar_y0 = H - 22;
        for (int by = 0; by < 8; ++by)
            for (int bx = 0; bx < 280; ++bx)
                fb[(bar_y0 + by)*W + (bar_x0 + bx)] = 0x1E293B;
        int knob_x = bar_x0 + 140 + (int)(g_w_slice * 82.0f);
        for (int by = -3; by < 11; ++by)
            for (int bx = -5; bx <= 5; ++bx)
                if (knob_x + bx >= 0 && W > knob_x + bx)
                    fb[(bar_y0 + by)*W + (knob_x + bx)] = 0xFACC15;

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(10);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
