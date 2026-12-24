
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define VX 64
#define VY 32
#define VZ 64

static uint8_t world[VX][VY][VZ];

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static void build_voxel_world(void) {
    const int water_lvl = 8;
    for (int x = 0; x < VX; ++x) {
        for (int z = 0; z < VZ; ++z) {
            float fx = (float)x * 0.11f, fz = (float)z * 0.11f;
            int h = (int)(10.0f + 5.5f * sinf(fx) * cosf(fz) + 3.0f * sinf(fx * 2.1f + 0.7f) + 2.2f * cosf(fz * 1.9f - 0.4f));
            if (h < 3) h = 3;
            if (h >= VY - 6) h = VY - 6;
            for (int y = 0; y < VY; ++y) {
                if (y < h - 3) world[x][y][z] = 3;
                else if (y < h) world[x][y][z] = 2;
                else if (y == h) world[x][y][z] = (h >= 16) ? 3 : 1;
                else if (y <= water_lvl) world[x][y][z] = 4;
                else world[x][y][z] = 0;
            }
            if (h > water_lvl + 1 && h < 15 && (x % 9 == 4) && (z % 9 == 5) && x > 4 && x < VX - 5 && z > 4 && z < VZ - 5) {
                for (int ty = 1; ty <= 4; ++ty) world[x][h + ty][z] = 5;
                for (int lx = -2; lx <= 2; ++lx) {
                    for (int lz = -2; lz <= 2; ++lz) {
                        for (int ly = 3; ly <= 5; ++ly) {
                            if (abs(lx) + abs(lz) + abs(ly - 4) <= 3 && world[x+lx][h+ly][z+lz] == 0)
                                world[x+lx][h+ly][z+lz] = 6;
                        }
                    }
                }
            }
        }
    }
}

static uint8_t raycast_voxel(v3 ro, v3 rd, float max_dist, float* out_t, v3* out_norm, v3* out_hit) {
    int ix = (int)floorf(ro.x), iy = (int)floorf(ro.y), iz = (int)floorf(ro.z);
    int step_x = (rd.x >= 0.0f) ? 1 : -1, step_y = (rd.y >= 0.0f) ? 1 : -1, step_z = (rd.z >= 0.0f) ? 1 : -1;
    float inv_x = fabsf(rd.x) > 1e-6f ? fabsf(1.0f / rd.x) : 1e30f;
    float inv_y = fabsf(rd.y) > 1e-6f ? fabsf(1.0f / rd.y) : 1e30f;
    float inv_z = fabsf(rd.z) > 1e-6f ? fabsf(1.0f / rd.z) : 1e30f;
    float t_max_x = ((rd.x >= 0.0f) ? ((float)(ix + 1) - ro.x) : (ro.x - (float)ix)) * inv_x;
    float t_max_y = ((rd.y >= 0.0f) ? ((float)(iy + 1) - ro.y) : (ro.y - (float)iy)) * inv_y;
    float t_max_z = ((rd.z >= 0.0f) ? ((float)(iz + 1) - ro.z) : (ro.z - (float)iz)) * inv_z;
    float t = 0.0f;
    v3 n = {0.0f, 1.0f, 0.0f};
    for (int step = 0; step < 160; ++step) {
        if (ix >= 0 && ix < VX && iy >= 0 && iy < VY && iz >= 0 && iz < VZ) {
            uint8_t blk = world[ix][iy][iz];
            if (blk != 0) {
                if (out_t) *out_t = t;
                if (out_norm) *out_norm = n;
                if (out_hit) *out_hit = v3_add(ro, v3_mul(rd, t));
                return blk;
            }
        } else if (t > max_dist) break;
        if (t_max_x < t_max_y) {
            if (t_max_x < t_max_z) { t = t_max_x; t_max_x += inv_x; ix += step_x; n = (v3){(float)(-step_x), 0.0f, 0.0f}; }
            else { t = t_max_z; t_max_z += inv_z; iz += step_z; n = (v3){0.0f, 0.0f, (float)(-step_z)}; }
        } else {
            if (t_max_y < t_max_z) { t = t_max_y; t_max_y += inv_y; iy += step_y; n = (v3){0.0f, (float)(-step_y), 0.0f}; }
            else { t = t_max_z; t_max_z += inv_z; iz += step_z; n = (v3){0.0f, 0.0f, (float)(-step_z)}; }
        }
        if (t > max_dist) break;
    }
    return 0;
}

static v3 shade_voxel_ray(v3 ro, v3 rd, v3 sun_dir, float time_sec) {
    float t = 0.0f;
    v3 n = {0,1,0}, hit = {0,0,0};
    uint8_t blk = raycast_voxel(ro, rd, 95.0f, &t, &n, &hit);
    float sky_t = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    v3 sky_col = { arrow_fma_lerp(0.55f, 0.22f, sky_t), arrow_fma_lerp(0.75f, 0.52f, sky_t), arrow_fma_lerp(0.95f, 0.96f, sky_t) };
    float sun_glare = powf(arrow_clampf(v3_dot(rd, sun_dir), 0.0f, 1.0f), 64.0f);
    sky_col = v3_add(sky_col, (v3){sun_glare * 1.2f, sun_glare * 1.0f, sun_glare * 0.75f});
    if (blk == 0) return sky_col;

    float grain = 0.92f + 0.08f * sinf(floorf((hit.x + hit.z) * 4.0f) * 12.9898f + floorf((hit.y + hit.z) * 4.0f) * 78.233f);
    v3 albedo = {0.5f, 0.5f, 0.5f};
    if (blk == 1) albedo = (n.y > 0.5f) ? (v3){0.22f, 0.62f, 0.18f} : (v3){0.36f, 0.42f, 0.20f};
    else if (blk == 2) albedo = (v3){0.45f, 0.30f, 0.17f};
    else if (blk == 3) albedo = (v3){0.46f, 0.48f, 0.52f};
    else if (blk == 4) albedo = (v3){0.08f, 0.36f, 0.68f};
    else if (blk == 5) albedo = (v3){0.38f, 0.24f, 0.12f};
    else if (blk == 6) albedo = (v3){0.14f, 0.48f, 0.15f};
    albedo = v3_mul(albedo, grain);

    uint8_t in_shadow = raycast_voxel(v3_add(hit, v3_mul(n, 0.02f)), sun_dir, 45.0f, NULL, NULL, NULL);
    float diff = arrow_clampf(v3_dot(n, sun_dir), 0.0f, 1.0f) * (in_shadow ? 0.22f : 1.0f);
    float edge_ao = arrow_clampf(0.78f + 0.22f * fminf(fabsf(hit.x - roundf(hit.x)), fabsf(hit.z - roundf(hit.z))) * 4.0f, 0.78f, 1.0f);
    v3 lit = v3_mul(albedo, (diff * 0.95f + 0.28f) * edge_ao);

    if (blk == 4) {
        v3 wn = v3_norm((v3){0.04f * sinf(hit.x * 5.0f + time_sec * 3.0f), 1.0f, 0.04f * cosf(hit.z * 5.0f + time_sec * 2.5f)});
        v3 half_v = v3_norm(v3_sub(sun_dir, rd));
        float spec = powf(arrow_clampf(v3_dot(wn, half_v), 0.0f, 1.0f), 72.0f) * (in_shadow ? 0.1f : 1.1f);
        lit = v3_add(v3_add(v3_mul(lit, 0.65f), v3_mul(sky_col, 0.35f)), (v3){spec, spec * 0.95f, spec * 0.85f});
    }
    float fog = arrow_clampf(expf(-0.00038f * t * t), 0.0f, 1.0f);
    return v3_add(v3_mul(lit, fog), v3_mul(sky_col, 1.0f - fog));
}

static LRESULT CALLBACK VoxelWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    build_voxel_world();
    const int W = 760, H = 428;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = VoxelWndProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowRealisticVoxel";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Realistic 3D Voxel World (ESC to close)",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);
    MSG msg;
    int f = 0;
    while (IsWindow(hwnd)) { ++f;
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) { if (msg.message == WM_QUIT) { free(fb); return 0; } TranslateMessage(&msg); DispatchMessageA(&msg); }
        float t = (float)f * 0.025f;
        v3 ro = { 32.0f + cosf(t * 0.35f) * 20.0f, 22.5f + 1.5f * sinf(t * 0.5f), 32.0f + sinf(t * 0.35f) * 20.0f };
        v3 fwd = v3_norm(v3_sub((v3){32.0f, 10.0f, 32.0f}, ro));
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };
        v3 sun_dir = v3_norm((v3){0.6f, 0.78f, -0.45f});
        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.8f), v3_mul(up, v * 0.8f)), fwd));
                v3 c = shade_voxel_ray(ro, rd, sun_dir, t);
                uint32_t R = (uint32_t)(arrow_clampf(c.x / (1.0f + 0.45f * c.x), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(c.y / (1.0f + 0.45f * c.y), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(c.z / (1.0f + 0.45f * c.z), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(10);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
