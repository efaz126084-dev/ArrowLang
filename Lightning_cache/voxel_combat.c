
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
#define MAX_MOBS 16
#define MAX_DROPS 32

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static v3 tex_atlas[11][16][16];
typedef struct { int cx, cz; uint8_t blk[CHUNK_SIZE][WORLD_H][CHUNK_SIZE]; int valid; } VoxelChunk;
static VoxelChunk chunks[GRID_R][GRID_R];

/* kind: 0 = Peaceful Sheep, 1 = Hostile Zombie */
typedef struct {
    float x, y, z, vx, vy, vz, yaw, walk_phase;
    int kind, hp, hurt_timer, atk_cooldown, active;
} VoxelMob;
static VoxelMob mobs[MAX_MOBS];

/* Dropped 3D spinning items on ground */
typedef struct {
    float x, y, z, vy, spin;
    uint8_t item_id;
    int active;
} ItemDrop;
static ItemDrop drops[MAX_DROPS];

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
            tex_atlas[1][u][v] = (v3){0.18f + 0.08f*n1, 0.56f + 0.16f*n2, 0.14f + 0.05f*n1};
            tex_atlas[2][u][v] = (v3){0.42f + 0.10f*n1, 0.28f + 0.07f*n2, 0.15f + 0.04f*n1};
            float st = 0.44f + 0.12f * ((u + (int)(n2*3)) % 4 == 0 ? 0.7f : n1);
            tex_atlas[3][u][v] = (v3){st, st * 1.02f, st * 1.06f};
            tex_atlas[4][u][v] = (v3){0.07f, 0.36f + 0.10f*n2, 0.72f + 0.12f*n1};
            float bark = ((u % 4) == 0) ? 0.72f : (0.90f + 0.12f * n1);
            tex_atlas[5][u][v] = (v3){0.38f * bark, 0.24f * bark, 0.11f * bark};
            float lf = (n1 > 0.22f) ? 1.0f : 0.62f;
            tex_atlas[6][u][v] = (v3){0.12f * lf, (0.46f + 0.16f*n2) * lf, 0.13f * lf};
            tex_atlas[7][u][v] = (v3){0.85f + 0.08f*n1, 0.78f + 0.08f*n2, 0.52f + 0.06f*n1};
            float bd = (u == 0 || u == 15 || v == 0 || v == 15) ? 0.55f : 1.0f;
            tex_atlas[8][u][v] = (v3){(1.20f + 0.35f*n1)*bd, (0.90f + 0.25f*n2)*bd, (0.35f + 0.20f*n1)*bd};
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
            int h = (int)(10.0f + 6.0f * sinf(fx) * cosf(fz) + 4.0f * fabsf(sinf(fx * 0.7f + cosf(fz * 0.6f))) + 2.2f * sinf(fx * 2.2f - fz * 1.7f));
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

static void spawn_item_drop(float x, float y, float z, uint8_t item_id) {
    for (int i = 0; i < MAX_DROPS; ++i) {
        if (!drops[i].active) {
            drops[i] = (ItemDrop){ x + 0.5f, y + 0.4f, z + 0.5f, 0.18f, 0.0f, item_id, 1 };
            return;
        }
    }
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
    for (int step = 0; step < 110; ++step) {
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
    float tmin = 0.0f, tmax = 50.0f;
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

/* Multi-part articulated 3D Mob Ray-Intersection */
static float intersect_articulated_mob(v3 ro, v3 rd, const VoxelMob* m, v3* out_n, v3* out_col) {
    float best_t = 999.0f;
    v3 bn = {0,1,0}, bcol = {1,1,1};
    float cy = cosf(m->yaw), sy = sinf(m->yaw);
    float leg_swing = sinf(m->walk_phase) * 0.18f;

    float parts[5][9];
    if (m->kind == 1) {
        float z_parts[5][9] = {
            {-0.22f, 1.35f, -0.22f,  0.22f, 1.80f,  0.22f, 0.25f, 0.68f, 0.28f},
            {-0.26f, 0.68f, -0.16f,  0.26f, 1.35f,  0.16f, 0.16f, 0.55f, 0.68f},
            {-0.22f, 0.00f, -0.14f + leg_swing,  0.22f, 0.68f,  0.14f + leg_swing, 0.24f, 0.22f, 0.52f},
            {-0.42f, 1.12f,  0.00f, -0.26f, 1.32f,  0.65f, 0.25f, 0.68f, 0.28f},
            { 0.26f, 1.12f,  0.00f,  0.42f, 1.32f,  0.65f, 0.25f, 0.68f, 0.28f}
        };
        for (int p = 0; p < 5; ++p) for (int k = 0; k < 9; ++k) parts[p][k] = z_parts[p][k];
    } else {
        float s_parts[5][9] = {
            {-0.32f, 0.42f, -0.45f,  0.32f, 0.96f,  0.45f, 0.95f, 0.94f, 0.90f},
            {-0.20f, 0.65f,  0.38f,  0.20f, 1.05f,  0.72f, 0.82f, 0.72f, 0.64f},
            {-0.26f, 0.00f,  0.18f + leg_swing, -0.10f, 0.42f,  0.34f + leg_swing, 0.45f, 0.36f, 0.30f},
            { 0.10f, 0.00f,  0.18f - leg_swing,  0.26f, 0.42f,  0.34f - leg_swing, 0.45f, 0.36f, 0.30f},
            {-0.24f, 0.00f, -0.35f - leg_swing,  0.24f, 0.42f, -0.18f - leg_swing, 0.45f, 0.36f, 0.30f}
        };
        for (int p = 0; p < 5; ++p) for (int k = 0; k < 9; ++k) parts[p][k] = s_parts[p][k];
    }

    v3 rel_o = { ro.x - m->x, ro.y - m->y, ro.z - m->z };
    v3 lro = { rel_o.x * cy - rel_o.z * sy, rel_o.y, rel_o.x * sy + rel_o.z * cy };
    v3 lrd = { rd.x * cy - rd.z * sy, rd.y, rd.x * sy + rd.z * cy };

    for (int p = 0; p < 5; ++p) {
        v3 ln;
        float tp = intersect_aabb(lro, lrd, (v3){parts[p][0], parts[p][1], parts[p][2]}, (v3){parts[p][3], parts[p][4], parts[p][5]}, &ln);
        if (tp > 0.05f && best_t > tp) {
            best_t = tp;
            bn = (v3){ ln.x * cy + ln.z * sy, ln.y, -ln.x * sy + ln.z * cy };
            bcol = (v3){ parts[p][6], parts[p][7], parts[p][8] };
            if (m->hurt_timer > 0) { bcol.x = 1.0f; bcol.y *= 0.25f; bcol.z *= 0.25f; }
        }
    }
    if (best_t > 500.0f) return -1.0f;
    if (out_n) *out_n = bn;
    if (out_col) *out_col = bcol;
    return best_t;
}

static v3 shade_world(v3 ro, v3 rd, v3 sun_dir, float day_f, const int* sel_blk, int third_p, v3 p_pos) {
    float t = 65.0f;
    v3 n = {0,1,0}, hit = {0,0,0}, hit_col = {0.9f, 0.9f, 0.9f};
    int bpos[3] = {-9999,-9999,-9999};
    uint8_t blk = raycast_voxel(ro, rd, 52.0f, &t, &n, &hit, bpos, NULL);
    int hit_entity = 0;

    for (int m = 0; m < MAX_MOBS; ++m) {
        if (!mobs[m].active) continue;
        v3 mn, mc;
        float tm = intersect_articulated_mob(ro, rd, &mobs[m], &mn, &mc);
        if (tm > 0.05f && t > tm) { t = tm; n = mn; hit = v3_add(ro, v3_mul(rd, tm)); hit_col = mc; blk = 0; hit_entity = 1; }
    }
    for (int d = 0; d < MAX_DROPS; ++d) {
        if (!drops[d].active) continue;
        v3 dn;
        float bob = 0.12f * sinf(drops[d].spin * 2.0f);
        float td = intersect_aabb(ro, rd, (v3){drops[d].x-0.16f, drops[d].y+bob, drops[d].z-0.16f}, (v3){drops[d].x+0.16f, drops[d].y+0.32f+bob, drops[d].z+0.16f}, &dn);
        if (td > 0.05f && t > td) { t = td; n = dn; hit = v3_add(ro, v3_mul(rd, td)); hit_col = tex_atlas[drops[d].item_id][8][8]; blk = 0; hit_entity = 1; }
    }
    if (third_p) {
        v3 pn;
        float tp = intersect_aabb(ro, rd, (v3){p_pos.x-0.28f, p_pos.y-1.6f, p_pos.z-0.28f}, (v3){p_pos.x+0.28f, p_pos.y+0.2f, p_pos.z+0.28f}, &pn);
        if (tp > 0.05f && t > tp) { t = tp; n = pn; hit = v3_add(ro, v3_mul(rd, tp)); hit_col = (v3){0.18f, 0.65f, 0.95f}; blk = 0; hit_entity = 1; }
    }

    float sky_t = arrow_clampf(0.5f * (rd.y + 1.0f), 0.0f, 1.0f);
    v3 sky = {
        arrow_fma_lerp(arrow_fma_lerp(0.05f, 0.01f, sky_t), arrow_fma_lerp(0.60f, 0.20f, sky_t), day_f),
        arrow_fma_lerp(arrow_fma_lerp(0.08f, 0.02f, sky_t), arrow_fma_lerp(0.80f, 0.52f, sky_t), day_f),
        arrow_fma_lerp(arrow_fma_lerp(0.18f, 0.06f, sky_t), arrow_fma_lerp(0.98f, 0.98f, sky_t), day_f)
    };
    float sun_g = powf(arrow_clampf(v3_dot(rd, sun_dir), 0.0f, 1.0f), 72.0f);
    sky = v3_add(sky, (v3){sun_g * 1.4f, sun_g * 1.15f, sun_g * 0.8f});
    if (blk == 0 && !hit_entity) return sky;

    v3 alb = hit_col;
    if (!hit_entity) {
        if (blk == 8) return tex_atlas[8][8][8];
        float fu = (fabsf(n.x) > 0.5f) ? (hit.z - floorf(hit.z)) : (hit.x - floorf(hit.x));
        float fv = (fabsf(n.y) > 0.5f) ? (hit.z - floorf(hit.z)) : (1.0f - (hit.y - floorf(hit.y)));
        uint8_t tid = (blk == 1 && fabsf(n.y)  0.95f) + (fy < 0.05f || fy > 0.95f) + (fz < 0.05f || fz > 0.95f);
        if (e_cnt >= 2) return (v3){1.0f, 0.95f, 0.35f};
    }
    float fog = arrow_clampf(expf(-0.0014f * t * t), 0.0f, 1.0f);
    return v3_add(v3_mul(lit, fog), v3_mul(sky, 1.0f - fog));
}

static int g_lclick = 0, g_rclick = 0, g_mouse_locked = 0;
static LRESULT CALLBACK VoxelCombatProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_LBUTTONDOWN) { g_lclick = 1; g_mouse_locked = 1; }
    if (msg == WM_RBUTTONDOWN) { g_rclick = 1; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    init_textures();
    const int W = 640, H = 360;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = VoxelCombatProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowVoxelCombat";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "ArrowLang 3D Voxel Combat ? LClick: Attack/Mine | RClick: Place | 1-9: Slot | V: 3rd-Person | F: Fly | T: Day/Night",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float px = 8.0f, py = 20.0f, pz = 8.0f, vx = 0.0f, vy = 0.0f, vz = 0.0f;
    float yaw = 0.6f, pitch = -0.20f, sun_ang = 0.90f;
    int slot = 0, third_p = 0, fly = 0, pv = 0, pf = 0, pr = 0, player_hp = 20, player_hurt = 0, swing_timer = 0;
    uint8_t hotbar_id[9] = {1, 2, 3, 5, 6, 7, 8, 9, 4};
    int hotbar_cnt[9] = {16, 16, 16, 16, 16, 16, 8, 16, 4};

    stream_chunks_around(0, 0);
    for (int m = 0; m < MAX_MOBS; ++m) {
        int is_zombie = (m % 2 == 1);
        mobs[m] = (VoxelMob){ 6.0f + (float)(m * 4 - 24), 22.0f, 10.0f + (float)((m % 4) * 5 - 8), 0,0,0, (float)m, 0.0f, is_zombie, is_zombie ? 4 : 3, 0, 0, 1 };
    }

    MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        sun_ang += (GetAsyncKeyState('T') & 0x8000) ? 0.05f : 0.001f;
        if (player_hurt > 0) --player_hurt;
        if (swing_timer > 0) --swing_timer;

        int cv = (GetAsyncKeyState('V') & 0x8000) != 0; if (cv && !pv) third_p = !third_p; pv = cv;
        int cf = (GetAsyncKeyState('F') & 0x8000) != 0; if (cf && !pf) fly = !fly; pf = cf;
        int cr = (GetAsyncKeyState('R') & 0x8000) != 0; if (cr && !pr) g_mouse_locked = !g_mouse_locked; pr = cr;
        for (int k = 0; k < 9; ++k) if (GetAsyncKeyState('1' + k) & 0x8000) slot = k;

        if (g_mouse_locked && GetForegroundWindow() == hwnd) {
            RECT rc; GetWindowRect(hwnd, &rc);
            int cx = (rc.left + rc.right) / 2, cy = (rc.top + rc.bottom) / 2;
            POINT pt; GetCursorPos(&pt);
            yaw += (float)(pt.x - cx) * 0.0038f;
            pitch = arrow_clampf(pitch - (float)(pt.y - cy) * 0.0038f, -1.35f, 1.35f);
            SetCursorPos(cx, cy);
        }
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) yaw -= 0.055f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) yaw += 0.055f;
        if (GetAsyncKeyState(VK_UP) & 0x8000) pitch = arrow_clampf(pitch + 0.045f, -1.35f, 1.35f);
        if (GetAsyncKeyState(VK_DOWN) & 0x8000) pitch = arrow_clampf(pitch - 0.045f, -1.35f, 1.35f);

        float spd = (GetAsyncKeyState(VK_SHIFT) & 0x8000) ? 0.48f : 0.25f;
        float fx = sinf(yaw), fz = cosf(yaw), rx = cosf(yaw), rz = -sinf(yaw);
        float mx_in = 0.0f, mz_in = 0.0f;
        if (GetAsyncKeyState('W') & 0x8000) { mx_in += fx * spd; mz_in += fz * spd; }
        if (GetAsyncKeyState('S') & 0x8000) { mx_in -= fx * spd; mz_in -= fz * spd; }
        if (GetAsyncKeyState('D') & 0x8000) { mx_in += rx * spd; mz_in += rz * spd; }
        if (GetAsyncKeyState('A') & 0x8000) { mx_in -= rx * spd; mz_in -= rz * spd; }

        vx = vx * 0.72f + mx_in * 0.35f; vz = vz * 0.72f + mz_in * 0.35f;
        float nx = px + vx, nz = pz + vz;
        stream_chunks_around(floor_div16((int)floorf(nx)), floor_div16((int)floorf(nz)));
        uint8_t bx = get_voxel((int)floorf(nx), (int)floorf(py - 0.6f), (int)floorf(pz));
        uint8_t bz = get_voxel((int)floorf(px), (int)floorf(py - 0.6f), (int)floorf(nz));
        if (bx == 0 || bx == 4) px = nx; else vx = 0.0f;
        if (bz == 0 || bz == 4) pz = nz; else vz = 0.0f;

        uint8_t feet = get_voxel((int)floorf(px), (int)floorf(py - 1.65f), (int)floorf(pz));
        if (fly) vy = (GetAsyncKeyState(VK_SPACE) & 0x8000) ? 0.30f : ((GetAsyncKeyState(VK_CONTROL) & 0x8000) ? -0.30f : 0.0f);
        else { if ((GetAsyncKeyState(VK_SPACE) & 0x8000) && feet != 0) vy = 0.35f; else vy -= 0.032f; }
        float ny = arrow_clampf(py + vy, 2.0f, 30.0f);
        uint8_t nfeet = get_voxel((int)floorf(px), (int)floorf(ny - 1.6f), (int)floorf(pz));
        if (!fly && nfeet != 0 && nfeet != 4 && vy < 0.0f) vy = 0.0f; else py = ny;

        v3 fwd = v3_norm((v3){sinf(yaw)*cosf(pitch), sinf(pitch), cosf(yaw)*cosf(pitch)});
        v3 eye = {px, py, pz};
        int sel[3] = {-9999,-9999,-9999}, plc[3] = {-9999,-9999,-9999};
        uint8_t hit_t = raycast_voxel(eye, fwd, 6.5f, NULL, NULL, NULL, sel, plc);
        if (g_lclick) {
            g_lclick = 0; swing_timer = 7;
            int hit_m = -1; float best_mt = 5.5f;
            for (int m = 0; m < MAX_MOBS; ++m) {
                if (!mobs[m].active) continue;
                float tm = intersect_articulated_mob(eye, fwd, &mobs[m], NULL, NULL);
                if (tm > 0.0f && tm < best_mt) { best_mt = tm; hit_m = m; }
            }
            if (hit_m >= 0) {
                mobs[hit_m].hp -= 1; mobs[hit_m].hurt_timer = 8;
                mobs[hit_m].vx = fwd.x * 0.42f; mobs[hit_m].vz = fwd.z * 0.42f; mobs[hit_m].vy = 0.25f;
                Beep(220, 25);
                if (mobs[hit_m].hp <= 0) {
                    mobs[hit_m].active = 0;
                    spawn_item_drop(mobs[hit_m].x, mobs[hit_m].y, mobs[hit_m].z, (mobs[hit_m].kind == 1) ? 8 : 6);
                    Beep(680, 35);
                }
            } else if (hit_t != 0) {
                set_voxel(sel[0], sel[1], sel[2], 0);
                spawn_item_drop((float)sel[0], (float)sel[1], (float)sel[2], hit_t);
                Beep(320, 18);
            }
        }
        if (g_rclick) {
            g_rclick = 0; swing_timer = 6;
            if (hit_t != 0 && hotbar_cnt[slot] > 0) { set_voxel(plc[0], plc[1], plc[2], hotbar_id[slot]); hotbar_cnt[slot]--; Beep(520, 18); }
        }

        for (int m = 0; m < MAX_MOBS; ++m) {
            if (!mobs[m].active) continue;
            if (mobs[m].hurt_timer > 0) --mobs[m].hurt_timer;
            if (mobs[m].atk_cooldown > 0) --mobs[m].atk_cooldown;
            float dx = px - mobs[m].x, dz = pz - mobs[m].z, dist = sqrtf(dx*dx + dz*dz), mspd = 0.06f;
            if (mobs[m].kind == 1 && dist < 18.0f) {
                mobs[m].yaw = atan2f(dx, dz); mspd = 0.115f;
                if (dist < 1.55f && mobs[m].atk_cooldown == 0) {
                    mobs[m].atk_cooldown = 35; player_hurt = 10;
                    player_hp = (player_hp > 2) ? (player_hp - 2) : 20;
                    vx += (dx / (dist + 0.1f)) * 0.45f; vz += (dz / (dist + 0.1f)) * 0.45f; vy = 0.22f;
                    Beep(140, 45);
                }
            } else if (((int)(mobs[m].walk_phase * 8.0f) % 50) == 0) mobs[m].yaw += 0.5f * sinf(mobs[m].walk_phase + (float)m);
            mobs[m].walk_phase += 0.16f; mobs[m].vx *= 0.80f; mobs[m].vz *= 0.80f;
            float mx = mobs[m].x + sinf(mobs[m].yaw) * mspd + mobs[m].vx, mz = mobs[m].z + cosf(mobs[m].yaw) * mspd + mobs[m].vz;
            uint8_t fr = get_voxel((int)floorf(mx), (int)floorf(mobs[m].y + 0.2f), (int)floorf(mz));
            if (fr != 0 && fr != 4) mobs[m].vy = 0.30f; else { mobs[m].x = mx; mobs[m].z = mz; }
            mobs[m].vy -= 0.032f; float my = mobs[m].y + mobs[m].vy;
            uint8_t mg = get_voxel((int)floorf(mobs[m].x), (int)floorf(my), (int)floorf(mobs[m].z));
            if (mg != 0 && mg != 4 && mobs[m].vy <= 0.0f) { mobs[m].vy = 0.0f; mobs[m].y = floorf(my) + 1.0f; }
            else mobs[m].y = arrow_clampf(my, 2.0f, 29.0f);
        }

        for (int d = 0; d < MAX_DROPS; ++d) {
            if (!drops[d].active) continue;
            drops[d].spin += 0.1f; drops[d].vy -= 0.025f; float dy = drops[d].y + drops[d].vy;
            if (get_voxel((int)floorf(drops[d].x), (int)floorf(dy - 0.05f), (int)floorf(drops[d].z)) != 0) drops[d].vy = 0.0f;
            else drops[d].y = arrow_clampf(dy, 2.0f, 29.0f);
            float pdx = px - drops[d].x, pdy = (py - 0.8f) - drops[d].y, pdz = pz - drops[d].z;
            float pdist = sqrtf(pdx*pdx + pdy*pdy + pdz*pdz);
            if (pdist < 2.6f) { drops[d].x += (pdx / (pdist + 0.05f)) * 0.22f; drops[d].z += (pdz / (pdist + 0.05f)) * 0.22f; }
            if (pdist < 1.15f) {
                drops[d].active = 0;
                for (int s = 0; s < 9; ++s) if (hotbar_id[s] == drops[d].item_id) { hotbar_cnt[s]++; break; }
                Beep(880, 15);
            }
        }

        v3 ro = third_p ? v3_sub(eye, v3_mul(fwd, 3.6f)) : eye;
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };
        float sun_y = sinf(sun_ang);
        v3 sun_dir = v3_norm((v3){cosf(sun_ang) * 0.7f, fabsf(sun_y) + 0.18f, -0.45f});
        float day_f = arrow_clampf(sun_y * 0.5f + 0.55f, 0.08f, 1.0f);

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.82f), v3_mul(up, v * 0.82f)), fwd));
                v3 c = shade_world(ro, rd, sun_dir, day_f, sel, third_p, eye);
                if (player_hurt > 0) c.x = arrow_clampf(c.x + 0.45f, 0.0f, 1.5f);
                fb[y * W + x] = ((uint32_t)(arrow_clampf(c.x/(1.0f+0.40f*c.x),0,1)*255)<<16) | ((uint32_t)(arrow_clampf(c.y/(1.0f+0.40f*c.y),0,1)*255)<<8) | (uint32_t)(arrow_clampf(c.z/(1.0f+0.40f*c.z),0,1)*255);
            }
        }
        int sw = 32, bx0 = (W - 9 * sw) / 2, by0 = H - 38;
        for (int h = 0; h < 10; ++h) {
            uint32_t hc = (player_hp >= (h + 1) * 2) ? 0xEF4444 : 0x334155;
            for (int dy = 0; dy < 8; ++dy) for (int dx = 0; dx < 12; ++dx) fb[(by0 - 13 + dy)*W + (bx0 + h*15 + dx)] = hc;
        }
        for (int s = 0; s < 9; ++s) {
            int sx = bx0 + s * sw; uint32_t bc = (s == slot) ? 0xFFD700 : 0x334155;
            for (int dy = 0; dy < 30; ++dy) for (int dx = 0; dx < 30; ++dx) {
                if (dx < 2 || dx >= 28 || dy < 2 || dy >= 28) fb[(by0 + dy) * W + (sx + dx)] = bc;
                else if (dx >= 7 && dx < 23 && dy >= 7 && dy < 23 && hotbar_cnt[s] > 0) {
                    v3 tc = tex_atlas[hotbar_id[s]][dx - 7][dy - 7];
                    fb[(by0 + dy) * W + (sx + dx)] = ((uint32_t)(arrow_clampf(tc.x,0,1)*255)<<16) | ((uint32_t)(arrow_clampf(tc.y,0,1)*255)<<8) | (uint32_t)(arrow_clampf(tc.z,0,1)*255);
                } else fb[(by0 + dy) * W + (sx + dx)] = 0x111827;
            }
        }
        for (int i = -5; i <= 5; ++i) { fb[(H/2)*W + (W/2 + i)] = 0xFFFFFF; fb[(H/2 + i)*W + (W/2)] = 0xFFFFFF; }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(8);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
