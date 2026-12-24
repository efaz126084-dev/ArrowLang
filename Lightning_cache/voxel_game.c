
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define CHUNK_SIZE 16
#define WORLD_H 32
#define GRID_R 7
#define MAX_MOBS 14

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static v3 tex_atlas[11][16][16];
typedef struct { int cx, cz; uint8_t blk[CHUNK_SIZE][WORLD_H][CHUNK_SIZE]; int valid; } VoxelChunk;
static VoxelChunk chunks[GRID_R][GRID_R];
typedef struct { float x, y, z, vy, yaw, phase; int kind, active; } VoxelMob;
static VoxelMob mobs[MAX_MOBS];

static uint32_t hash2d(int x, int y, int seed) {
    uint32_t h = (uint32_t)(x * 374761393 + y * 668265263 + seed * 1442695041);
    h = (h ^ (h >> 13)) * 1274126177u;
    return h ^ (h >> 16);
}

static void init_textures(void) {
    for (int u = 0; u < 16; ++u) {
        for (int v = 0; v < 16; ++v) {
            float n1 = (float)(hash2d(u, v, 1) & 255) / 255.0f;
            float n2 = (float)(hash2d(u/2, v/2, 2) & 255) / 255.0f;
            tex_atlas[1][u][v] = (v3){0.18f + 0.08f*n1, 0.54f + 0.16f*n2, 0.14f + 0.05f*n1};
            tex_atlas[2][u][v] = (v3){0.42f + 0.10f*n1, 0.28f + 0.07f*n2, 0.15f + 0.04f*n1};
            float st = 0.44f + 0.12f * ((u + (int)(n2*3)) % 4 == 0 ? 0.7f : n1);
            tex_atlas[3][u][v] = (v3){st, st * 1.02f, st * 1.06f};
            tex_atlas[4][u][v] = (v3){0.07f, 0.36f + 0.10f*n2, 0.72f + 0.12f*n1};
            float bark = ((u % 4) == 0) ? 0.72f : (0.90f + 0.12f * n1);
            tex_atlas[5][u][v] = (v3){0.38f * bark, 0.24f * bark, 0.11f * bark};
            float lf = (n1 > 0.22f) ? 1.0f : 0.62f;
            tex_atlas[6][u][v] = (v3){0.12f * lf, (0.45f + 0.16f*n2) * lf, 0.13f * lf};
            tex_atlas[7][u][v] = (v3){0.85f + 0.08f*n1, 0.78f + 0.08f*n2, 0.52f + 0.06f*n1};
            float bd = (u == 0 || u == 15 || v == 0 || v == 15) ? 0.55f : 1.0f;
            tex_atlas[8][u][v] = (v3){(1.15f + 0.35f*n1)*bd, (0.88f + 0.25f*n2)*bd, (0.32f + 0.20f*n1)*bd};
            int mt = ((v % 4 == 0) || ((u + (v/4)*4) % 8 == 0));
            tex_atlas[9][u][v] = mt ? (v3){0.62f, 0.62f, 0.60f} : (v3){0.64f + 0.10f*n1, 0.26f + 0.06f*n2, 0.22f};
            tex_atlas[10][u][v] = (v < (3 + (int)(n1 * 3.0f))) ? tex_atlas[1][u][v] : tex_atlas[2][u][v];
        }
    }
}

static inline int floor_div16(int a) { return (a >= 0) ? (a / 16) : ((a - 15) / 16); }
static inline int mod16(int a) { int m = a % 16; return (m < 0) ? (m + 16) : m; }

static void generate_chunk(VoxelChunk* ch, int cx, int cz) {
    ch->cx = cx; ch->cz = cz; ch->valid = 1;
    for (int lx = 0; lx < CHUNK_SIZE; ++lx) {
        for (int lz = 0; lz < CHUNK_SIZE; ++lz) {
            int wx = cx * CHUNK_SIZE + lx, wz = cz * CHUNK_SIZE + lz;
            float fx = (float)wx * 0.085f, fz = (float)wz * 0.085f;
            int h = (int)(10.0f + 6.5f * sinf(fx) * cosf(fz) + 4.5f * fabsf(sinf(fx * 0.7f + cosf(fz * 0.6f))) + 2.5f * sinf(fx * 2.2f - fz * 1.7f));
            h = (h < 3) ? 3 : ((h >= WORLD_H - 6) ? (WORLD_H - 6) : h);
            for (int y = 0; y < WORLD_H; ++y) {
                if (y < h - 3) ch->blk[lx][y][lz] = 3;
                else if (y < h) ch->blk[lx][y][lz] = 2;
                else if (y == h) ch->blk[lx][y][lz] = (h >= 17) ? 3 : ((h <= 9) ? 7 : 1);
                else if (y <= 8) ch->blk[lx][y][lz] = 4;
                else ch->blk[lx][y][lz] = 0;
            }
            uint32_t hsh = hash2d(wx, wz, 99);
            if (h > 9 && h < 16 && lx >= 2 && lx <= 13 && lz >= 2 && lz <= 13) {
                if (hsh % 47u == 0u) {
                    for (int ty = 1; ty <= 4; ++ty) ch->blk[lx][h + ty][lz] = 5;
                    for (int dx = -2; dx <= 2; ++dx)
                        for (int dz = -2; dz <= 2; ++dz)
                            for (int dy = 3; dy <= 5; ++dy)
                                if (abs(dx) + abs(dz) + abs(dy - 4) <= 3 && ch->blk[lx+dx][h+dy][lz+dz] == 0)
                                    ch->blk[lx+dx][h+dy][lz+dz] = 6;
                } else if (hsh % 131u == 0u) ch->blk[lx][h + 1][lz] = 8;
            }
        }
    }
}

static void stream_chunks_around(int pcx, int pcz) {
    int half = GRID_R / 2;
    for (int gx = 0; gx < GRID_R; ++gx)
        for (int gz = 0; gz < GRID_R; ++gz) {
            int cx = pcx - half + gx, cz = pcz - half + gz;
            int sx = ((cx % GRID_R) + GRID_R) % GRID_R, sz = ((cz % GRID_R) + GRID_R) % GRID_R;
            if (!chunks[sx][sz].valid || chunks[sx][sz].cx != cx || chunks[sx][sz].cz != cz)
                generate_chunk(&chunks[sx][sz], cx, cz);
        }
}

static inline uint8_t get_voxel(int wx, int wy, int wz) {
    if (wy < 0 || wy >= WORLD_H) return 0;
    int cx = floor_div16(wx), cz = floor_div16(wz);
    int sx = ((cx % GRID_R) + GRID_R) % GRID_R, sz = ((cz % GRID_R) + GRID_R) % GRID_R;
    VoxelChunk* ch = &chunks[sx][sz];
    return (ch->valid && ch->cx == cx && ch->cz == cz) ? ch->blk[mod16(wx)][wy][mod16(wz)] : 0;
}

static inline void set_voxel(int wx, int wy, int wz, uint8_t val) {
    if (wy < 1 || wy >= WORLD_H - 1) return;
    int cx = floor_div16(wx), cz = floor_div16(wz);
    int sx = ((cx % GRID_R) + GRID_R) % GRID_R, sz = ((cz % GRID_R) + GRID_R) % GRID_R;
    VoxelChunk* ch = &chunks[sx][sz];
    if (ch->valid && ch->cx == cx && ch->cz == cz) ch->blk[mod16(wx)][wy][mod16(wz)] = val;
}

static uint8_t raycast_voxel(v3 ro, v3 rd, float max_dist, float* out_t, v3* out_norm, v3* out_hit, int* bpos, int* ppos) {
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
    for (int step = 0; step < 130; ++step) {
        if (iy >= 0 && iy < WORLD_H) {
            uint8_t blk = get_voxel(ix, iy, iz);
            if (blk != 0) {
                if (out_t) *out_t = t;
                if (out_norm) *out_norm = n;
                if (out_hit) *out_hit = v3_add(ro, v3_mul(rd, t));
                if (bpos) { bpos[0] = ix; bpos[1] = iy; bpos[2] = iz; }
                if (ppos) { ppos[0] = ix + (int)n.x; ppos[1] = iy + (int)n.y; ppos[2] = iz + (int)n.z; }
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

static float intersect_aabb(v3 ro, v3 rd, v3 bmin, v3 bmax, v3* out_n) {
    float tmin = 0.0f, tmax = 60.0f;
    v3 n = {0,1,0};
    for (int i = 0; i < 3; ++i) {
        float o = (&ro.x)[i], d = (&rd.x)[i], mn = (&bmin.x)[i], mx = (&bmax.x)[i];
        if (fabsf(d) < 1e-6f) { if (o < mn || o > mx) return -1.0f; }
        else {
            float inv = 1.0f / d, t1 = (mn - o) * inv, t2 = (mx - o) * inv, s = -1.0f;
            if (t1 > t2) { float tmp = t1; t1 = t2; t2 = tmp; s = 1.0f; }
            if (t1 > tmin) { tmin = t1; n = (v3){0,0,0}; (&n.x)[i] = s; }
            if (t2 < tmax) tmax = t2;
            if (tmin > tmax) return -1.0f;
        }
    }
    if (out_n) *out_n = n;
    return tmin;
}

static v3 shade_world(v3 ro, v3 rd, v3 sun_dir, float day_f, float t_sec, const int* sel_blk, int third_p, v3 p_pos) {
    float t = 65.0f;
    v3 n = {0,1,0}, hit = {0,0,0};
    int bpos[3] = {-9999,-9999,-9999};
    uint8_t blk = raycast_voxel(ro, rd, 54.0f, &t, &n, &hit, bpos, NULL);

    int hit_mob = -1;
    for (int m = 0; m < MAX_MOBS; ++m) {
        if (!mobs[m].active) continue;
        v3 mn_n;
        float tm = intersect_aabb(ro, rd, (v3){mobs[m].x-0.35f, mobs[m].y, mobs[m].z-0.35f}, (v3){mobs[m].x+0.35f, mobs[m].y+0.85f, mobs[m].z+0.35f}, &mn_n);
        if (tm > 0.1f && tm < t) { t = tm; n = mn_n; hit = v3_add(ro, v3_mul(rd, tm)); hit_mob = m; blk = 0; }
    }
    if (third_p) {
        v3 p_n;
        float tp = intersect_aabb(ro, rd, (v3){p_pos.x-0.3f, p_pos.y-1.6f, p_pos.z-0.3f}, (v3){p_pos.x+0.3f, p_pos.y+0.2f, p_pos.z+0.3f}, &p_n);
        if (tp > 0.1f && tp < t) { t = tp; n = p_n; hit = v3_add(ro, v3_mul(rd, tp)); hit_mob = 99; blk = 0; }
    }

    float sky_t = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    v3 sky = {
        arrow_fma_lerp(arrow_fma_lerp(0.05f, 0.01f, sky_t), arrow_fma_lerp(0.60f, 0.20f, sky_t), day_f),
        arrow_fma_lerp(arrow_fma_lerp(0.08f, 0.02f, sky_t), arrow_fma_lerp(0.80f, 0.52f, sky_t), day_f),
        arrow_fma_lerp(arrow_fma_lerp(0.18f, 0.06f, sky_t), arrow_fma_lerp(0.98f, 0.98f, sky_t), day_f)
    };
    float sun_g = powf(arrow_clampf(v3_dot(rd, sun_dir), 0.0f, 1.0f), 72.0f);
    sky = v3_add(sky, (v3){sun_g * 1.4f, sun_g * 1.15f, sun_g * 0.8f});
    if (blk == 0 && hit_mob < 0) return sky;

    v3 alb = {0.9f, 0.9f, 0.9f};
    if (hit_mob == 99) alb = (v3){0.18f, 0.65f, 0.95f};
    else if (hit_mob >= 0) {
        if (mobs[hit_mob].kind == 1) return (v3){0.25f, 0.95f, 0.45f};
        alb = (v3){0.96f, 0.94f, 0.90f};
    } else {
        if (blk == 8) return tex_atlas[8][8][8];
        float fu = (fabsf(n.x) > 0.5f) ? (hit.z - floorf(hit.z)) : (hit.x - floorf(hit.x));
        float fv = (fabsf(n.y) > 0.5f) ? (hit.z - floorf(hit.z)) : (1.0f - (hit.y - floorf(hit.y)));
        uint8_t tid = (blk == 1 && fabsf(n.y) < 0.5f) ? 10 : ((blk <= 9) ? blk : 1);
        alb = tex_atlas[tid][((int)(fu * 16.0f)) & 15][((int)(fv * 16.0f)) & 15];
    }

    uint8_t sh = raycast_voxel(v3_add(hit, v3_mul(n, 0.02f)), sun_dir, 32.0f, NULL, NULL, NULL, NULL, NULL);
    float diff = arrow_clampf(v3_dot(n, sun_dir), 0.0f, 1.0f) * (sh ? 0.22f : 1.0f) * (0.25f + 0.85f * day_f);
    float glow = 0.0f;
    int hx = (int)floorf(hit.x + n.x*0.2f), hy = (int)floorf(hit.y + n.y*0.2f), hz = (int)floorf(hit.z + n.z*0.2f);
    for (int dx = -2; dx <= 2; ++dx)
        for (int dy = -2; dy <= 2; ++dy)
            for (int dz = -2; dz <= 2; ++dz)
                if (get_voxel(hx+dx, hy+dy, hz+dz) == 8) glow += 0.45f / (1.0f + (float)(dx*dx + dy*dy + dz*dz));

    float amb = 0.14f + 0.22f * day_f;
    v3 lit = { alb.x * (diff + amb + glow * 1.15f), alb.y * (diff + amb + glow * 0.90f), alb.z * (diff + amb + glow * 0.45f) };

    if (hit_mob < 0 && bpos[0] == sel_blk[0] && bpos[1] == sel_blk[1] && bpos[2] == sel_blk[2]) {
        float fx = hit.x - floorf(hit.x), fy = hit.y - floorf(hit.y), fz = hit.z - floorf(hit.z);
        if (((fx < 0.05f || fx > 0.95f) + (fy < 0.05f || fy > 0.95f) + (fz < 0.05f || fz > 0.95f)) >= 2)
            return (v3){1.0f, 0.95f, 0.35f};
    }
    if (blk == 4) {
        v3 wn = v3_norm((v3){0.05f * sinf(hit.x * 5.0f + t_sec * 3.0f), 1.0f, 0.05f * cosf(hit.z * 5.0f + t_sec * 2.5f)});
        float spec = powf(arrow_clampf(v3_dot(wn, v3_norm(v3_sub(sun_dir, rd))), 0.0f, 1.0f), 64.0f) * (sh ? 0.1f : 1.1f);
        lit = v3_add(v3_add(v3_mul(lit, 0.62f), v3_mul(sky, 0.38f)), (v3){spec, spec*0.95f, spec*0.85f});
    }
    float fog = arrow_clampf(expf(-0.0010f * t * t), 0.0f, 1.0f);
    return v3_add(v3_mul(lit, fog), v3_mul(sky, 1.0f - fog));
}

static int g_lclick = 0, g_rclick = 0, g_mouse_locked = 0;
static LRESULT CALLBACK VoxelWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_LBUTTONDOWN) { g_lclick = 1; g_mouse_locked = 1; }
    if (msg == WM_RBUTTONDOWN) { g_rclick = 1; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    init_textures();
    const int W = 760, H = 428;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = VoxelWndProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowVoxelGame3";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "ArrowLang 3D Voxel Sandbox ? WASD: Move | Mouse/Arrows: Look | LClick: Mine | RClick: Place | 1-9: Slot | V: 3rd-Person | T: Day/Night",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float px = 8.0f, py = 20.0f, pz = 8.0f, vy = 0.0f, yaw = 0.6f, pitch = -0.25f, t = 0.0f, sun_ang = 0.85f;
    int slot = 0, third_p = 0, fly = 0, pv = 0, pf = 0, pr = 0;
    uint8_t hotbar[9] = {1, 2, 3, 5, 6, 7, 8, 9, 4};

    stream_chunks_around(0, 0);
    for (int m = 0; m < MAX_MOBS; ++m)
        mobs[m] = (VoxelMob){ 4.0f + (float)(m * 5 - 25), 22.0f, 6.0f + (float)((m % 4) * 6 - 9), 0.0f, (float)m * 0.9f, (float)m, m % 2, 1 };

    MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.03f;
        sun_ang += (GetAsyncKeyState('T') & 0x8000) ? 0.05f : 0.0012f;

        int cv = (GetAsyncKeyState('V') & 0x8000) != 0; if (cv && !pv) third_p = !third_p; pv = cv;
        int cf = (GetAsyncKeyState('F') & 0x8000) != 0; if (cf && !pf) fly = !fly; pf = cf;
        int cr = (GetAsyncKeyState('R') & 0x8000) != 0; if (cr && !pr) g_mouse_locked = !g_mouse_locked; pr = cr;
        for (int k = 0; k < 9; ++k) if (GetAsyncKeyState('1' + k) & 0x8000) slot = k;

        if (g_mouse_locked && GetForegroundWindow() == hwnd) {
            RECT rc; GetWindowRect(hwnd, &rc);
            int cx = (rc.left + rc.right) / 2, cy = (rc.top + rc.bottom) / 2;
            POINT pt; GetCursorPos(&pt);
            yaw += (float)(pt.x - cx) * 0.0035f;
            pitch = arrow_clampf(pitch - (float)(pt.y - cy) * 0.0035f, -1.35f, 1.35f);
            SetCursorPos(cx, cy);
        }
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) yaw -= 0.05f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) yaw += 0.05f;
        if (GetAsyncKeyState(VK_UP) & 0x8000) pitch = arrow_clampf(pitch + 0.04f, -1.35f, 1.35f);
        if (GetAsyncKeyState(VK_DOWN) & 0x8000) pitch = arrow_clampf(pitch - 0.04f, -1.35f, 1.35f);

        float spd = (GetAsyncKeyState(VK_SHIFT) & 0x8000) ? 0.50f : 0.25f;
        float fx = sinf(yaw), fz = cosf(yaw), rx = cosf(yaw), rz = -sinf(yaw);
        float nx = px, nz = pz;
        if (GetAsyncKeyState('W') & 0x8000) { nx += fx * spd; nz += fz * spd; }
        if (GetAsyncKeyState('S') & 0x8000) { nx -= fx * spd; nz -= fz * spd; }
        if (GetAsyncKeyState('D') & 0x8000) { nx += rx * spd; nz += rz * spd; }
        if (GetAsyncKeyState('A') & 0x8000) { nx -= rx * spd; nz -= rz * spd; }

        stream_chunks_around(floor_div16((int)floorf(nx)), floor_div16((int)floorf(nz)));
        uint8_t bx = get_voxel((int)floorf(nx), (int)floorf(py - 0.6f), (int)floorf(pz));
        uint8_t bz = get_voxel((int)floorf(px), (int)floorf(py - 0.6f), (int)floorf(nz));
        if (bx == 0 || bx == 4) px = nx;
        if (bz == 0 || bz == 4) pz = nz;

        uint8_t feet = get_voxel((int)floorf(px), (int)floorf(py - 1.65f), (int)floorf(pz));
        if (fly) vy = (GetAsyncKeyState(VK_SPACE) & 0x8000) ? 0.30f : ((GetAsyncKeyState(VK_CONTROL) & 0x8000) ? -0.30f : 0.0f);
        else { if ((GetAsyncKeyState(VK_SPACE) & 0x8000) && feet != 0) vy = 0.34f; else vy -= 0.032f; }
        float ny = arrow_clampf(py + vy, 2.0f, 30.0f);
        uint8_t nfeet = get_voxel((int)floorf(px), (int)floorf(ny - 1.6f), (int)floorf(pz));
        if (!fly && nfeet != 0 && nfeet != 4 && vy < 0.0f) vy = 0.0f; else py = ny;

        for (int m = 0; m < MAX_MOBS; ++m) {
            if (!mobs[m].active) continue;
            mobs[m].phase += 0.04f;
            if (((int)(mobs[m].phase * 10.0f) % 45) == 0) mobs[m].yaw += 0.6f * sinf(mobs[m].phase + (float)m);
            float mx = mobs[m].x + sinf(mobs[m].yaw) * 0.07f, mz = mobs[m].z + cosf(mobs[m].yaw) * 0.07f;
            uint8_t fr = get_voxel((int)floorf(mx), (int)floorf(mobs[m].y + 0.2f), (int)floorf(mz));
            if (fr != 0 && fr != 4) { mobs[m].vy = 0.28f; mobs[m].yaw += 0.35f; } else { mobs[m].x = mx; mobs[m].z = mz; }
            mobs[m].vy -= 0.03f;
            float my = mobs[m].y + mobs[m].vy;
            uint8_t mg = get_voxel((int)floorf(mobs[m].x), (int)floorf(my), (int)floorf(mobs[m].z));
            if (mg != 0 && mg != 4 && mobs[m].vy <= 0.0f) { mobs[m].vy = 0.0f; mobs[m].y = floorf(my) + 1.0f; }
            else mobs[m].y = arrow_clampf(my, 2.0f, 29.0f);
        }

        v3 fwd = v3_norm((v3){sinf(yaw)*cosf(pitch), sinf(pitch), cosf(yaw)*cosf(pitch)});
        v3 eye = {px, py, pz};
        v3 ro = third_p ? v3_sub(eye, v3_mul(fwd, 3.6f)) : eye;
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };

        int sel[3] = {-9999,-9999,-9999}, plc[3] = {-9999,-9999,-9999};
        uint8_t hit_t = raycast_voxel(eye, fwd, 7.5f, NULL, NULL, NULL, sel, plc);
        if (g_lclick) { g_lclick = 0; if (hit_t != 0) { set_voxel(sel[0], sel[1], sel[2], 0); Beep(320, 20); } }
        if (g_rclick) { g_rclick = 0; if (hit_t != 0) { set_voxel(plc[0], plc[1], plc[2], hotbar[slot]); Beep(520, 20); } }

        float sun_y = sinf(sun_ang);
        v3 sun_dir = v3_norm((v3){cosf(sun_ang) * 0.7f, fabsf(sun_y) + 0.15f, -0.45f});
        float day_f = arrow_clampf(sun_y * 0.5f + 0.55f, 0.05f, 1.0f);

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.82f), v3_mul(up, v * 0.82f)), fwd));
                v3 c = shade_world(ro, rd, sun_dir, day_f, t, sel, third_p, eye);
                uint32_t R = (uint32_t)(arrow_clampf(c.x / (1.0f + 0.42f * c.x), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(c.y / (1.0f + 0.42f * c.y), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(c.z / (1.0f + 0.42f * c.z), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }

        int sw = 34, bx0 = (W - 9 * sw) / 2, by0 = H - 42;
        for (int s = 0; s < 9; ++s) {
            int sx = bx0 + s * sw;
            uint32_t bc = (s == slot) ? 0xFFD700 : 0x334155;
            for (int dy = 0; dy < 32; ++dy)
                for (int dx = 0; dx < 32; ++dx) {
                    if (dx < 2 || dx >= 30 || dy < 2 || dy >= 30) fb[(by0 + dy) * W + (sx + dx)] = bc;
                    else if (dx >= 7 && dx < 23 && dy >= 7 && dy < 23) {
                        v3 tc = tex_atlas[hotbar[s]][dx - 7][dy - 7];
                        fb[(by0 + dy) * W + (sx + dx)] = ((uint32_t)(arrow_clampf(tc.x,0,1)*255)<<16) | ((uint32_t)(arrow_clampf(tc.y,0,1)*255)<<8) | (uint32_t)(arrow_clampf(tc.z,0,1)*255);
                    } else fb[(by0 + dy) * W + (sx + dx)] = 0x111827;
                }
        }
        for (int i = -5; i <= 5; ++i) { fb[(H/2)*W + (W/2 + i)] = 0xFFFFFF; fb[(H/2 + i)*W + (W/2)] = 0xFFFFFF; }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(10);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
