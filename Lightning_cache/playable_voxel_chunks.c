
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define CHUNK_SIZE 16
#define WORLD_H 32
#define GRID_R 7 /* 7x7 active chunks = 112x112 blocks streaming around player */

typedef struct { int cx, cz; uint8_t blk[CHUNK_SIZE][WORLD_H][CHUNK_SIZE]; int valid; } VoxelChunk;
static VoxelChunk chunks[GRID_R][GRID_R];

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static inline int floor_div16(int a) { return (a >= 0) ? (a / 16) : ((a - 15) / 16); }
static inline int mod16(int a) { int m = a % 16; return (m < 0) ? (m + 16) : m; }

static void generate_chunk(VoxelChunk* ch, int cx, int cz) {
    ch->cx = cx; ch->cz = cz; ch->valid = 1;
    const int water_lvl = 8;
    for (int lx = 0; lx < CHUNK_SIZE; ++lx) {
        for (int lz = 0; lz < CHUNK_SIZE; ++lz) {
            int wx = cx * CHUNK_SIZE + lx;
            int wz = cz * CHUNK_SIZE + lz;
            float fx = (float)wx * 0.085f, fz = (float)wz * 0.085f;
            float ridge = fabsf(sinf(fx * 0.7f + cosf(fz * 0.6f)));
            int h = (int)(10.0f + 6.5f * sinf(fx) * cosf(fz) + 4.5f * ridge + 2.5f * sinf(fx * 2.2f - fz * 1.7f));
            if (h < 3) h = 3;
            if (h >= WORLD_H - 6) h = WORLD_H - 6;

            for (int y = 0; y < WORLD_H; ++y) {
                if (y < h - 3) ch->blk[lx][y][lz] = 3;
                else if (y < h) ch->blk[lx][y][lz] = 2;
                else if (y == h) ch->blk[lx][y][lz] = (h >= 17) ? 3 : ((h <= water_lvl + 1) ? 7 : 1); /* 7 = Sand beach */
                else if (y <= water_lvl) ch->blk[lx][y][lz] = 4;
                else ch->blk[lx][y][lz] = 0;
            }
            /* Deterministic Procedural Trees inside chunk interior */
            uint32_t hash = (uint32_t)(wx * 73856093 ^ wz * 19349663);
            if (h > water_lvl + 1 && h < 16 && lx >= 2 && lx <= 13 && lz >= 2 && lz <= 13 && (hash % 47u == 0u)) {
                for (int ty = 1; ty <= 4; ++ty) ch->blk[lx][h + ty][lz] = 5;
                for (int dx = -2; dx <= 2; ++dx)
                    for (int dz = -2; dz <= 2; ++dz)
                        for (int dy = 3; dy <= 5; ++dy)
                            if (abs(dx) + abs(dz) + abs(dy - 4) <= 3 && ch->blk[lx+dx][h+dy][lz+dz] == 0)
                                ch->blk[lx+dx][h+dy][lz+dz] = 6;
            }
        }
    }
}

static void stream_chunks_around(int pcx, int pcz) {
    int half = GRID_R / 2;
    for (int gx = 0; gx < GRID_R; ++gx) {
        for (int gz = 0; gz < GRID_R; ++gz) {
            int cx = pcx - half + gx;
            int cz = pcz - half + gz;
            int slot_x = ((cx % GRID_R) + GRID_R) % GRID_R;
            int slot_z = ((cz % GRID_R) + GRID_R) % GRID_R;
            VoxelChunk* ch = &chunks[slot_x][slot_z];
            if (!ch->valid || ch->cx != cx || ch->cz != cz) generate_chunk(ch, cx, cz);
        }
    }
}

static inline uint8_t get_voxel_world(int wx, int wy, int wz) {
    if (wy < 0 || wy >= WORLD_H) return 0;
    int cx = floor_div16(wx), cz = floor_div16(wz);
    int slot_x = ((cx % GRID_R) + GRID_R) % GRID_R;
    int slot_z = ((cz % GRID_R) + GRID_R) % GRID_R;
    VoxelChunk* ch = &chunks[slot_x][slot_z];
    if (!ch->valid || ch->cx != cx || ch->cz != cz) return 0;
    return ch->blk[mod16(wx)][wy][mod16(wz)];
}

static uint8_t raycast_voxel(v3 ro, v3 rd, float max_dist, float* out_t, v3* out_norm, v3* out_hit) {
    int ix = (int)floorf(ro.x), iy = (int)floorf(ro.y), iz = (int)floorf(ro.z);
    int sx = (rd.x >= 0.0f) ? 1 : -1, sy = (rd.y >= 0.0f) ? 1 : -1, sz = (rd.z >= 0.0f) ? 1 : -1;
    float inv_x = fabsf(rd.x) > 1e-6f ? fabsf(1.0f / rd.x) : 1e30f;
    float inv_y = fabsf(rd.y) > 1e-6f ? fabsf(1.0f / rd.y) : 1e30f;
    float inv_z = fabsf(rd.z) > 1e-6f ? fabsf(1.0f / rd.z) : 1e30f;
    float tmx = ((rd.x >= 0.0f) ? ((float)(ix + 1) - ro.x) : (ro.x - (float)ix)) * inv_x;
    float tmy = ((rd.y >= 0.0f) ? ((float)(iy + 1) - ro.y) : (ro.y - (float)iy)) * inv_y;
    float tmz = ((rd.z >= 0.0f) ? ((float)(iz + 1) - ro.z) : (ro.z - (float)iz)) * inv_z;
    float t = 0.0f;
    v3 n = {0.0f, 1.0f, 0.0f};
    for (int step = 0; step < 140; ++step) {
        if (iy >= 0 && iy < WORLD_H) {
            uint8_t blk = get_voxel_world(ix, iy, iz);
            if (blk != 0) {
                if (out_t) *out_t = t;
                if (out_norm) *out_norm = n;
                if (out_hit) *out_hit = v3_add(ro, v3_mul(rd, t));
                return blk;
            }
        }
        if (tmx < tmy) {
            if (tmx < tmz) { t = tmx; tmx += inv_x; ix += sx; n = (v3){(float)(-sx), 0.0f, 0.0f}; }
            else { t = tmz; tmz += inv_z; iz += sz; n = (v3){0.0f, 0.0f, (float)(-sz)}; }
        } else {
            if (tmy < tmz) { t = tmy; tmy += inv_y; iy += sy; n = (v3){0.0f, (float)(-sy), 0.0f}; }
            else { t = tmz; tmz += inv_z; iz += sz; n = (v3){0.0f, 0.0f, (float)(-sz)}; }
        }
        if (t > max_dist) break;
    }
    return 0;
}

static v3 shade_ray(v3 ro, v3 rd, v3 sun_dir, float time_sec) {
    float t = 0.0f;
    v3 n = {0,1,0}, hit = {0,0,0};
    uint8_t blk = raycast_voxel(ro, rd, 54.0f, &t, &n, &hit);
    float sky_t = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    v3 sky = { arrow_fma_lerp(0.58f, 0.20f, sky_t), arrow_fma_lerp(0.78f, 0.50f, sky_t), arrow_fma_lerp(0.96f, 0.96f, sky_t) };
    float sun_g = powf(arrow_clampf(v3_dot(rd, sun_dir), 0.0f, 1.0f), 64.0f);
    sky = v3_add(sky, (v3){sun_g * 1.2f, sun_g * 1.0f, sun_g * 0.7f});
    if (blk == 0) return sky;

    float grain = 0.92f + 0.08f * sinf(floorf((hit.x + hit.z) * 4.0f) * 12.9898f + floorf((hit.y + hit.z) * 4.0f) * 78.233f);
    v3 alb = {0.5f, 0.5f, 0.5f};
    if (blk == 1) alb = (n.y > 0.5f) ? (v3){0.22f, 0.64f, 0.18f} : (v3){0.36f, 0.42f, 0.20f};
    else if (blk == 2) alb = (v3){0.45f, 0.30f, 0.17f};
    else if (blk == 3) alb = (v3){0.48f, 0.50f, 0.55f};
    else if (blk == 4) alb = (v3){0.08f, 0.38f, 0.72f};
    else if (blk == 5) alb = (v3){0.38f, 0.24f, 0.12f};
    else if (blk == 6) alb = (v3){0.14f, 0.50f, 0.15f};
    else if (blk == 7) alb = (v3){0.86f, 0.80f, 0.56f};
    alb = v3_mul(alb, grain);

    uint8_t sh = raycast_voxel(v3_add(hit, v3_mul(n, 0.02f)), sun_dir, 32.0f, NULL, NULL, NULL);
    float diff = arrow_clampf(v3_dot(n, sun_dir), 0.0f, 1.0f) * (sh ? 0.24f : 1.0f);
    v3 lit = v3_mul(alb, diff * 0.95f + 0.30f);

    if (blk == 4) {
        v3 wn = v3_norm((v3){0.04f * sinf(hit.x * 5.0f + time_sec * 3.0f), 1.0f, 0.04f * cosf(hit.z * 5.0f + time_sec * 2.5f)});
        float spec = powf(arrow_clampf(v3_dot(wn, v3_norm(v3_sub(sun_dir, rd))), 0.0f, 1.0f), 64.0f) * (sh ? 0.1f : 1.1f);
        lit = v3_add(v3_add(v3_mul(lit, 0.65f), v3_mul(sky, 0.35f)), (v3){spec, spec * 0.95f, spec * 0.85f});
    }
    float fog = arrow_clampf(expf(-0.0011f * t * t), 0.0f, 1.0f);
    return v3_add(v3_mul(lit, fog), v3_mul(sky, 1.0f - fog));
}

static LRESULT CALLBACK GameWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    const int W = 720, H = 405;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = GameWndProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowPlayableVoxel";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Infinite Voxel Game ? WASD: Move | Arrows: Look | Space: Jump/Fly | ESC: Quit",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float px = 8.0f, py = 20.0f, pz = 8.0f, vy = 0.0f;
    float yaw = 0.6f, pitch = -0.25f, t = 0.0f;
    MSG msg;

    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        t += 0.03f;
        /* Keyboard Look (Arrow Keys) */
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) yaw -= 0.055f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) yaw += 0.055f;
        if (GetAsyncKeyState(VK_UP) & 0x8000) pitch = arrow_clampf(pitch + 0.04f, -1.2f, 1.2f);
        if (GetAsyncKeyState(VK_DOWN) & 0x8000) pitch = arrow_clampf(pitch - 0.04f, -1.2f, 1.2f);

        /* Keyboard Movement (WASD + Space Jump/Fly) */
        float spd = (GetAsyncKeyState(VK_SHIFT) & 0x8000) ? 0.55f : 0.28f;
        float fx = sinf(yaw), fz = cosf(yaw);
        float rx = cosf(yaw), rz = -sinf(yaw);
        float nx = px, nz = pz;
        if (GetAsyncKeyState('W') & 0x8000) { nx += fx * spd; nz += fz * spd; }
        if (GetAsyncKeyState('S') & 0x8000) { nx -= fx * spd; nz -= fz * spd; }
        if (GetAsyncKeyState('D') & 0x8000) { nx += rx * spd; nz += rz * spd; }
        if (GetAsyncKeyState('A') & 0x8000) { nx -= rx * spd; nz -= rz * spd; }

        stream_chunks_around(floor_div16((int)floorf(nx)), floor_div16((int)floorf(nz)));
        if (get_voxel_world((int)floorf(nx), (int)floorf(py - 1.2f), (int)floorf(pz)) == 0) px = nx;
        if (get_voxel_world((int)floorf(px), (int)floorf(py - 1.2f), (int)floorf(nz)) == 0) pz = nz;

        /* Gravity & Jump/Jetpack */
        if (GetAsyncKeyState(VK_SPACE) & 0x8000) vy = 0.32f;
        else vy -= 0.035f;
        float ny = py + vy;
        if (ny < 2.0f) { ny = 2.0f; vy = 0.0f; }
        if (ny > 30.0f) { ny = 30.0f; vy = 0.0f; }
        if (get_voxel_world((int)floorf(px), (int)floorf(ny - 1.6f), (int)floorf(pz)) != 0 && vy < 0.0f) {
            vy = 0.0f;
        } else {
            py = ny;
        }

        v3 ro = {px, py, pz};
        v3 fwd = v3_norm((v3){sinf(yaw)*cosf(pitch), sinf(pitch), cosf(yaw)*cosf(pitch)});
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };
        v3 sun_dir = v3_norm((v3){0.55f, 0.80f, -0.45f});

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.82f), v3_mul(up, v * 0.82f)), fwd));
                v3 c = shade_ray(ro, rd, sun_dir, t);
                uint32_t R = (uint32_t)(arrow_clampf(c.x / (1.0f + 0.45f * c.x), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(c.y / (1.0f + 0.45f * c.y), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(c.z / (1.0f + 0.45f * c.z), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }
        /* Draw simple center crosshair */
        for (int i = -5; i <= 5; ++i) {
            fb[(H/2)*W + (W/2 + i)] = 0xFFFFFF;
            fb[(H/2 + i)*W + (W/2)] = 0xFFFFFF;
        }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(10);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
