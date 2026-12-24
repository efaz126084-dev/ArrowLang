
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define W 920
#define H 518
#define MAZE_N 15
static uint32_t fb[W * H];
static float zbuf[W * H];

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_cross(v3 a, v3 b) { return (v3){a.y*b.z - a.z*b.y, a.z*b.x - a.x*b.z, a.x*b.y - a.y*b.x}; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

static v3 cam_pos, cam_fwd, cam_right, cam_up;

static inline uint32_t shade_col(uint32_t base, float shade) {
    float s = arrow_clampf(shade, 0.20f, 1.40f);
    uint32_t r = (uint32_t)arrow_clampf((float)((base >> 16) & 255) * s, 0.0f, 255.0f);
    uint32_t g = (uint32_t)arrow_clampf((float)((base >> 8) & 255) * s, 0.0f, 255.0f);
    uint32_t b = (uint32_t)arrow_clampf((float)(base & 255) * s, 0.0f, 255.0f);
    return (r << 16) | (g << 8) | b;
}

static inline int proj_pt(v3 p, float* sx, float* sy, float* sz) {
    v3 d = v3_sub(p, cam_pos);
    float z = v3_dot(d, cam_fwd);
    if (0.3f > z) return 0;
    float fov = 490.0f / z;
    *sx = (float)(W / 2) + v3_dot(d, cam_right) * fov;
    *sy = (float)(H / 2) - v3_dot(d, cam_up) * fov;
    *sz = z;
    return 1;
}

static v3 screen_to_floor(int mx, int my) {
    float u = ((float)mx - (float)(W / 2)) / 490.0f;
    float v = ((float)(H / 2) - (float)my) / 490.0f;
    v3 rd = v3_norm(v3_add(v3_add(v3_mul(cam_right, u), v3_mul(cam_up, v)), cam_fwd));
    float t = -cam_pos.y / (fabsf(rd.y) > 1e-4f ? rd.y : -0.1f);
    if (0.5f > t) t = 14.0f;
    v3 h = v3_add(cam_pos, v3_mul(rd, t));
    return (v3){ arrow_clampf(h.x, -14.0f, 14.0f), 0.05f, arrow_clampf(h.z, -14.0f, 14.0f) };
}

static void lab_line3d(v3 a, v3 b, uint32_t col, int thick) {
    float x0, y0, z0, x1, y1, z1;
    if (!proj_pt(a, &x0, &y0, &z0) || !proj_pt(b, &x1, &y1, &z1)) return;
    int steps = (int)fmaxf(fabsf(x1 - x0), fabsf(y1 - y0));
    if (steps > 900) steps = 900;
    if (1 > steps) steps = 1;
    for (int i = 0; i <= steps; ++i) {
        float t = (float)i / (float)steps;
        int px = (int)(x0 + (x1 - x0) * t), py = (int)(y0 + (y1 - y0) * t);
        float pz = z0 + (z1 - z0) * t - 0.04f;
        for (int dy = -thick; dy <= thick; ++dy)
            for (int dx = -thick; dx <= thick; ++dx) {
                int xx = px + dx, yy = py + dy;
                if (xx >= 0 && W > xx && yy >= 0 && H > yy && zbuf[yy*W + xx] > pz) {
                    zbuf[yy*W + xx] = pz; fb[yy*W + xx] = col;
                }
            }
    }
}

static void lab_tri3d(v3 p0, v3 p1, v3 p2, uint32_t col) {
    v3 n = v3_norm(v3_cross(v3_sub(p1, p0), v3_sub(p2, p0)));
    float lit = 0.42f + 0.68f * fabsf(v3_dot(n, v3_norm((v3){0.45f, 0.85f, -0.35f})));
    uint32_t sc = shade_col(col, lit);
    float x0, y0, z0, x1, y1, z1, x2, y2, z2;
    if (!proj_pt(p0, &x0, &y0, &z0) || !proj_pt(p1, &x1, &y1, &z1) || !proj_pt(p2, &x2, &y2, &z2)) return;
    int minx = (int)fmaxf(0.0f, fminf(x0, fminf(x1, x2)));
    int maxx = (int)fminf((float)(W - 1), fmaxf(x0, fmaxf(x1, x2)));
    int miny = (int)fmaxf(0.0f, fminf(y0, fminf(y1, y2)));
    int maxy = (int)fminf((float)(H - 1), fmaxf(y0, fmaxf(y1, y2)));
    float area = (x1 - x0)*(y2 - y0) - (y1 - y0)*(x2 - x0);
    if (1e-3f > fabsf(area)) return;
    float inv_a = 1.0f / area;
    for (int y = miny; y <= maxy; ++y)
        for (int x = minx; x <= maxx; ++x) {
            float px = (float)x + 0.5f, py = (float)y + 0.5f;
            float w0 = ((x1 - px)*(y2 - py) - (y1 - py)*(x2 - px)) * inv_a;
            float w1 = ((x2 - px)*(y0 - py) - (y2 - py)*(x0 - px)) * inv_a;
            float w2 = 1.0f - w0 - w1;
            if (w0 >= 0.0f && w1 >= 0.0f && w2 >= 0.0f) {
                float z = w0*z0 + w1*z1 + w2*z2;
                int idx = y * W + x;
                if (zbuf[idx] > z) { zbuf[idx] = z; fb[idx] = sc; }
            }
        }
}

static void lab_quad3d(v3 a, v3 b, v3 c, v3 d, uint32_t col) {
    lab_tri3d(a, b, c, col); lab_tri3d(a, c, d, col);
}

static v3 rot_y(v3 p, float ang, v3 org) {
    float c = cosf(ang), s = sinf(ang);
    return (v3){ org.x + p.x*c + p.z*s, org.y + p.y, org.z - p.x*s + p.z*c };
}

static void draw_box(v3 org, float yaw, v3 mn, v3 mx, uint32_t col) {
    v3 c[8] = {
        rot_y((v3){mn.x,mn.y,mn.z},yaw,org), rot_y((v3){mx.x,mn.y,mn.z},yaw,org),
        rot_y((v3){mx.x,mx.y,mn.z},yaw,org), rot_y((v3){mn.x,mx.y,mn.z},yaw,org),
        rot_y((v3){mn.x,mn.y,mx.z},yaw,org), rot_y((v3){mx.x,mn.y,mx.z},yaw,org),
        rot_y((v3){mx.x,mx.y,mx.z},yaw,org), rot_y((v3){mn.x,mx.y,mx.z},yaw,org)
    };
    lab_quad3d(c[0],c[1],c[2],c[3],col); lab_quad3d(c[5],c[4],c[7],c[6],col);
    lab_quad3d(c[4],c[0],c[3],c[7],col); lab_quad3d(c[1],c[5],c[6],c[2],col);
    lab_quad3d(c[3],c[2],c[6],c[7],col); lab_quad3d(c[4],c[5],c[1],c[0],col);
}

static void draw_ring_floor(v3 center, float rad, uint32_t col) {
    for (int i = 0; i < 16; ++i) {
        float a0 = (float)i * 0.3927f, a1 = (float)(i + 1) * 0.3927f;
        lab_line3d((v3){center.x + cosf(a0)*rad, 0.04f, center.z + sinf(a0)*rad},
                   (v3){center.x + cosf(a1)*rad, 0.04f, center.z + sinf(a1)*rad}, col, 1);
    }
}

/* 15x15 Maze Grid (each cell = 2.0m x 2.0m -> 30m x 30m 3D Labyrinth) */
static int maze[MAZE_N][MAZE_N] = {
    {1,1,1,1,1,1,1,1,1,1,1,1,1,1,1},
    {1,0,0,0,1,0,0,0,0,0,1,0,0,0,1},
    {1,0,1,0,1,0,1,1,1,0,1,0,1,0,1},
    {1,0,1,0,0,0,0,0,1,0,0,0,1,0,1},
    {1,0,1,1,1,1,1,0,1,1,1,0,1,0,1},
    {1,0,0,0,0,0,1,0,0,0,0,0,1,0,1},
    {1,1,1,0,1,0,1,1,1,1,1,0,1,0,1},
    {1,0,0,0,1,0,0,0,0,0,1,0,0,0,1},
    {1,0,1,1,1,0,1,1,1,0,1,1,1,0,1},
    {1,0,0,0,0,0,1,0,0,0,0,0,1,0,1},
    {1,0,1,1,1,1,1,0,1,1,1,0,1,0,1},
    {1,0,1,0,0,0,0,0,1,0,0,0,0,0,1},
    {1,0,1,0,1,1,1,1,1,0,1,1,1,0,1},
    {1,0,0,0,0,0,0,0,0,0,0,0,0,0,1},
    {1,1,1,1,1,1,1,1,1,1,1,1,1,1,1}
};

#define MAX_MINES 10
static float mine_x[MAX_MINES], mine_z[MAX_MINES];
static int mine_t[MAX_MINES] = {0};

static float rx = -12.0f, rz = -12.0f, ryaw = 0.5f, kvx = 0.0f, kvz = 0.0f;
static int bot_hp = 100, hurt_t = 0, mouse_x = W/2, mouse_y = H/2, sky_laser_t = 0, sky_cd = 0;
static v3 sky_target = {0, 0.05f, 0};

static v3 mpath[64];
static int mpath_len = 0;

/* Threat-Aware A* Solver: Finds shortest escape route in Maze while avoiding Sky Laser & Mines! */
static void solve_evasive_maze_astar(float sx, float sz, float gx, float gz) {
    int sx_i = (int)arrow_clampf((sx + 15.0f) * 0.5f, 1.0f, 13.0f);
    int sz_i = (int)arrow_clampf((sz + 15.0f) * 0.5f, 1.0f, 13.0f);
    int gx_i = (int)arrow_clampf((gx + 15.0f) * 0.5f, 1.0f, 13.0f);
    int gz_i = (int)arrow_clampf((gz + 15.0f) * 0.5f, 1.0f, 13.0f);
    if (maze[gx_i][gz_i] == 1) { gx_i = 13; gz_i = 13; }

    int closed[MAZE_N][MAZE_N] = {{0}}, open[MAZE_N][MAZE_N] = {{0}};
    int px[MAZE_N][MAZE_N], pz[MAZE_N][MAZE_N];
    float gcost[MAZE_N][MAZE_N], fcost[MAZE_N][MAZE_N];
    for (int x = 0; x < MAZE_N; ++x) for (int z = 0; z < MAZE_N; ++z) { gcost[x][z] = 1e9f; fcost[x][z] = 1e9f; px[x][z] = -1; }
    gcost[sx_i][sz_i] = 0.0f;
    fcost[sx_i][sz_i] = hypotf((float)(gx_i - sx_i), (float)(gz_i - sz_i));
    open[sx_i][sz_i] = 1;

    int dx4[4] = {1,-1,0,0}, dz4[4] = {0,0,1,-1};
    for (int it = 0; it < 250; ++it) {
        int bx = -1, bz = -1; float bf = 1e9f;
        for (int x = 1; x < MAZE_N - 1; ++x)
            for (int z = 1; z < MAZE_N - 1; ++z)
                if (open[x][z] && bf > fcost[x][z]) { bf = fcost[x][z]; bx = x; bz = z; }
        if (bx == -1) break;
        if (bx == gx_i && bz == gz_i) {
            mpath_len = 0; int cx = bx, cz = bz;
            while (cx != -1 && 63 > mpath_len) {
                mpath[mpath_len++] = (v3){ (float)cx * 2.0f - 14.0f, 0.08f, (float)cz * 2.0f - 14.0f };
                int tx = px[cx][cz], tz = pz[cx][cz]; cx = tx; cz = tz;
            }
            return;
        }
        open[bx][bz] = 0; closed[bx][bz] = 1;
        for (int d = 0; d < 4; ++d) {
            int nx = bx + dx4[d], nz = bz + dz4[d];
            if (closed[nx][nz] || maze[nx][nz] == 1) continue;
            float wx = (float)nx * 2.0f - 14.0f, wz = (float)nz * 2.0f - 14.0f;
            /* Add massive danger cost near Sky Laser Beam & Shockwave Mines so Robot detours smartly! */
            float danger = 0.0f;
            float dl = hypotf(wx - sky_target.x, wz - sky_target.z);
            if (4.2f > dl) danger += (4.2f - dl) * 14.0f;
            for (int m = 0; m < MAX_MINES; ++m) if (mine_t[m] > 0) {
                float dm = hypotf(wx - mine_x[m], wz - mine_z[m]);
                if (3.2f > dm) danger += (3.2f - dm) * 18.0f;
            }
            float ng = gcost[bx][bz] + 1.0f + danger;
            if (gcost[nx][nz] > ng) {
                px[nx][nz] = bx; pz[nx][nz] = bz;
                gcost[nx][nz] = ng; fcost[nx][nz] = ng + hypotf((float)(gx_i - nx), (float)(gz_i - nz));
                open[nx][nz] = 1;
            }
        }
    }
}

static LRESULT CALLBACK SkyMazeProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_MOUSEMOVE) { mouse_x = LOWORD(lp); mouse_y = HIWORD(lp); }
    if ((msg == WM_LBUTTONDOWN || (msg == WM_KEYDOWN && wp == VK_SPACE)) && 0 >= sky_cd) {
        sky_laser_t = 18; sky_cd = 26; Beep(640, 35);
    }
    if (msg == WM_RBUTTONDOWN || (msg == WM_KEYDOWN && wp == 'B')) {
        for (int m = 0; m < MAX_MINES; ++m) if (0 >= mine_t[m]) {
            mine_x[m] = sky_target.x; mine_z[m] = sky_target.z; mine_t[m] = 180; Beep(480, 20); break;
        }
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = SkyMazeProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowSkyLaserMaze";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Orbital Sky-Laser vs. Smart Maze Robot ? [Left-Click / Space]: SKY LASER BEAM | [Right-Click / B]: Shockwave Mine | [Arrows]: Camera",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float cam_yaw = 0.0f, t = 0.0f, goal_x = 12.0f, goal_z = 12.0f;
    int replan = 0; MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.035f;
        if (hurt_t > 0) --hurt_t;
        if (sky_cd > 0) --sky_cd;
        if (sky_laser_t > 0) --sky_laser_t;
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) cam_yaw -= 0.035f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) cam_yaw += 0.035f;

        for (int i = 0; i < W * H; ++i) { fb[i] = 0x070D19; zbuf[i] = 1e30f; }

        /* High Orbital Camera overlooking the 30x30 3D Maze */
        cam_pos = (v3){ sinf(cam_yaw) * 21.0f, 21.5f, -cosf(cam_yaw) * 21.0f };
        cam_fwd = v3_norm(v3_sub((v3){0.0f, 0.0f, 0.0f}, cam_pos));
        cam_right = v3_norm(v3_cross(cam_fwd, (v3){0, 1, 0}));
        cam_up = v3_cross(cam_right, cam_fwd);

        sky_target = screen_to_floor(mouse_x, mouse_y);

        /* Switch Maze Waypoint Goals continuously so Robot explores & dodges across the Maze */
        if (1.6f > hypotf(rx - goal_x, rz - goal_z)) {
            float pts[4][2] = {{12.0f,12.0f}, {-12.0f,12.0f}, {12.0f,-12.0f}, {-12.0f,-12.0f}};
            int pick = ((int)(t * 10.0f)) & 3;
            goal_x = pts[pick][0]; goal_z = pts[pick][1]; replan = 0;
        }
        /* Immediate Emergency Re-plan if Sky Laser aims close to Robot! */
        float sky_dist = hypotf(rx - sky_target.x, rz - sky_target.z);
        if (3.8f > sky_dist && replan > 3) replan = 0;

        if (--replan <= 0) { replan = 14; solve_evasive_maze_astar(rx, rz, goal_x, goal_z); }

        if (mpath_len >= 2) {
            v3 wp = mpath[mpath_len - 2];
            float gy = atan2f(wp.x - rx, wp.z - rz);
            float dy = atan2f(sinf(gy - ryaw), cosf(gy - ryaw));
            ryaw += arrow_clampf(dy, -0.18f, 0.18f);
            float spd = (3.8f > sky_dist) ? 0.16f : 0.115f; /* Turbo Sprint when escaping Sky Laser! */
            rx += sinf(ryaw) * spd; rz += cosf(ryaw) * spd;
        }
        rx += kvx; rz += kvz; kvx *= 0.80f; kvz *= 0.80f;

        /* Maze Wall Sliding Collision */
        for (int mx = 0; mx < MAZE_N; ++mx) for (int mz = 0; mz < MAZE_N; ++mz) {
            if (maze[mx][mz] == 0) continue;
            float bx = (float)mx * 2.0f - 14.0f, bz = (float)mz * 2.0f - 14.0f;
            float cx = arrow_clampf(rx, bx - 1.0f, bx + 1.0f), cz = arrow_clampf(rz, bz - 1.0f, bz + 1.0f);
            float dx = rx - cx, dz = rz - cz, d = hypotf(dx, dz) + 1e-5f;
            if (0.52f > d) { rx = cx + (dx / d) * 0.52f; rz = cz + (dz / d) * 0.52f; }
        }

        /* Check Sky Laser Beam Hit (from above!) */
        if (sky_laser_t == 16 && 1.55f > sky_dist) {
            hurt_t = 16; bot_hp = (bot_hp > 25) ? (bot_hp - 25) : 100;
            kvx = (rx - sky_target.x) * 0.35f; kvz = (rz - sky_target.z) * 0.35f; Beep(200, 45);
        }

        /* Check Shockwave Mines */
        for (int m = 0; m < MAX_MINES; ++m) if (mine_t[m] > 0) {
            mine_t[m]--;
            if (1.35f > hypotf(rx - mine_x[m], rz - mine_z[m])) {
                mine_t[m] = 0; hurt_t = 16; bot_hp = (bot_hp > 20) ? (bot_hp - 20) : 100;
                kvx = (rx - mine_x[m]) * 0.45f; kvz = (rz - mine_z[m]) * 0.45f; Beep(180, 50);
            }
        }

        /* Render 30x30 Maze Floor & Walls */
        for (int mx = 0; mx < MAZE_N; ++mx) for (int mz = 0; mz < MAZE_N; ++mz) {
            float x0 = (float)mx * 2.0f - 15.0f, z0 = (float)mz * 2.0f - 15.0f;
            uint32_t fc = ((mx + mz) & 1) ? 0x111C30 : 0x182742;
            lab_quad3d((v3){x0,0,z0}, (v3){x0+2,0,z0}, (v3){x0+2,0,z0+2}, (v3){x0,0,z0+2}, fc);
            if (maze[mx][mz] == 1) draw_box((v3){x0+1.0f, 0, z0+1.0f}, 0, (v3){-0.98f,0,-0.98f}, (v3){0.98f,1.25f,0.98f}, 0x334155);
        }

        /* Render Robot's Planned Escape Path (Cyan Line) */
        for (int i = 0; i < mpath_len - 1; ++i) lab_line3d(mpath[i], mpath[i + 1], 0x22D3EE, 0);

        /* Render Active Shockwave Mines */
        for (int m = 0; m < MAX_MINES; ++m) if (mine_t[m] > 0) {
            draw_box((v3){mine_x[m], 0, mine_z[m]}, t*2.0f, (v3){-0.32f,0,-0.32f}, (v3){0.32f,0.22f,0.32f}, 0xF59E0B);
            draw_ring_floor((v3){mine_x[m], 0, mine_z[m]}, 1.35f, 0xF59E0B);
        }

        /* Render Smart Maze-Dodging Robot */
        v3 rpos = {rx, 0.0f, rz};
        uint32_t bcol = (hurt_t > 0) ? 0xEF4444 : ((3.8f > sky_dist) ? 0xFACC15 : 0x10B981);
        draw_box(rpos, ryaw, (v3){-0.42f, 0.16f, -0.48f}, (v3){0.42f, 0.60f, 0.48f}, bcol);
        draw_box(rpos, ryaw, (v3){-0.25f, 0.60f, -0.20f}, (v3){0.25f, 0.94f, 0.25f}, 0x2563EB);
        draw_box(rpos, ryaw, (v3){-0.17f, 0.72f,  0.24f}, (v3){0.17f, 0.83f, 0.28f}, (3.8f > sky_dist) ? 0xEF4444 : 0x22D3EE);

        /* Render Orbital Sky-Laser Targeting Ring & Vertical Sky Beam from Above! */
        draw_ring_floor(sky_target, 1.55f, (sky_laser_t > 0) ? 0xF43F5E : 0x38BDF8);
        if (sky_laser_t > 0) {
            lab_line3d((v3){sky_target.x, 24.0f, sky_target.z}, sky_target, 0xF43F5E, 4);
            lab_line3d((v3){sky_target.x, 24.0f, sky_target.z}, sky_target, 0xFFFFFF, 1);
        }

        for (int y = 16; 34 > y; ++y)
            for (int x = 16; 216 > x; ++x)
                fb[y*W + x] = (x - 16 < bot_hp * 2) ? 0x10B981 : 0x1E293B;

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(8);
    }
    ReleaseDC(hwnd, hdc); return 0;
}
