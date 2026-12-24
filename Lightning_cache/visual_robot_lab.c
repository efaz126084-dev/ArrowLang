
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

typedef struct { float x, y, z; } v3;
static inline v3 v3_add(v3 a, v3 b) { return (v3){a.x+b.x, a.y+b.y, a.z+b.z}; }
static inline v3 v3_sub(v3 a, v3 b) { return (v3){a.x-b.x, a.y-b.y, a.z-b.z}; }
static inline v3 v3_mul(v3 a, float s) { return (v3){a.x*s, a.y*s, a.z*s}; }
static inline float v3_dot(v3 a, v3 b) { return a.x*b.x + a.y*b.y + a.z*b.z; }
static inline v3 v3_norm(v3 a) { float l = sqrtf(v3_dot(a, a)); return l > 1e-6f ? v3_mul(a, 1.0f/l) : (v3){0,1,0}; }

#define MAX_BLOCKS 16
static float blk_x[MAX_BLOCKS] = { 1.6f, -1.8f, 0.2f, -1.2f };
static float blk_z[MAX_BLOCKS] = { 1.2f, -0.8f, 2.2f,  1.8f };
static int num_blocks = 4;

static float rx = -2.2f, rz = -2.2f, ryaw = 0.65f, arm_ang = 0.0f, spd_mult = 1.0f;
static int auto_mode = 1, show_lidar = 1;

static float sd_box(v3 p, v3 b) {
    v3 q = { fabsf(p.x) - b.x, fabsf(p.y) - b.y, fabsf(p.z) - b.z };
    float ox = fmaxf(q.x, 0.0f), oy = fmaxf(q.y, 0.0f), oz = fmaxf(q.z, 0.0f);
    return sqrtf(ox*ox + oy*oy + oz*oz) + fminf(fmaxf(q.x, fmaxf(q.y, q.z)), 0.0f);
}

static float map_obstacles(v3 p) {
    float d = fminf(6.2f - fabsf(p.x), 6.2f - fabsf(p.z));
    for (int i = 0; i < num_blocks; ++i) {
        float b = sd_box(v3_sub(p, (v3){blk_x[i], -0.45f, blk_z[i]}), (v3){0.48f, 0.70f, 0.48f});
        if (d > b) d = b;
    }
    return d;
}

/* Distance from point p to 3D line segment AB (used to draw glowing Lidar laser beams) */
static float sd_segment(v3 p, v3 a, v3 b) {
    v3 pa = v3_sub(p, a), ba = v3_sub(b, a);
    float h = arrow_clampf(v3_dot(pa, ba) / (v3_dot(ba, ba) + 1e-6f), 0.0f, 1.0f);
    v3 d = v3_sub(pa, v3_mul(ba, h));
    return sqrtf(v3_dot(d, d));
}

static float ray_sensor_dist(float sx, float sz, float ang) {
    float dx = sinf(ang), dz = cosf(ang), t = 0.35f;
    for (int i = 0; i < 32; ++i) {
        float h = map_obstacles((v3){sx + dx * t, -0.5f, sz + dz * t});
        if (0.04f > h) return t;
        t += fmaxf(h, 0.08f);
        if (t > 3.2f) break;
    }
    return 3.2f;
}

static float g_d_left = 2.0f, g_d_mid = 2.0f, g_d_right = 2.0f;

static float map_scene(v3 p, int* mat) {
    float d = p.y + 1.15f; int m = 1;
    float d_obs = map_obstacles(p);
    if (d > d_obs) { d = d_obs; m = 2; }

    /* Visual Glowing Lidar Sensor Beams coming out of Robot Head */
    if (show_lidar) {
        v3 head_pos = { rx + sinf(ryaw)*0.32f, -0.22f, rz + cosf(ryaw)*0.32f };
        float angs[3] = { ryaw - 0.42f, ryaw, ryaw + 0.42f };
        float dists[3] = { g_d_left, g_d_mid, g_d_right };
        for (int b = 0; b < 3; ++b) {
            v3 end_p = { head_pos.x + sinf(angs[b])*dists[b], -0.22f, head_pos.z + cosf(angs[b])*dists[b] };
            float dl = sd_segment(p, head_pos, end_p) - 0.018f;
            if (d > dl) { d = dl; m = (dists[b] < 1.1f) ? 7 : 5; } /* Red laser if danger, Cyan if clear */
        }
    }

    float cy = cosf(-ryaw), sy = sinf(-ryaw);
    v3 rel = v3_sub(p, (v3){rx, -0.65f, rz});
    v3 rp = { rel.x * cy - rel.z * sy, rel.y, rel.x * sy + rel.z * cy };

    float d_body = sd_box(rp, (v3){0.42f, 0.25f, 0.50f}) - 0.04f;
    if (d > d_body) { d = d_body; m = 3; }

    float d_head = sd_box(v3_sub(rp, (v3){0.0f, 0.42f, 0.10f}), (v3){0.25f, 0.19f, 0.23f}) - 0.03f;
    if (d > d_head) { d = d_head; m = 4; }

    float d_eye = sd_box(v3_sub(rp, (v3){0.0f, 0.44f, 0.33f}), (v3){0.17f, 0.055f, 0.03f});
    if (d > d_eye) { d = d_eye; m = (g_d_mid < 1.1f) ? 7 : 5; }

    float wx = fabsf(rp.x) - 0.47f, wy = rp.y + 0.22f, wz = rp.z;
    float d_wheel = fmaxf(sqrtf(wy*wy + wz*wz) - 0.25f, fabsf(wx) - 0.08f);
    if (d > d_wheel) { d = d_wheel; m = 6; }

    v3 ap = v3_sub(rp, (v3){0.30f, 0.22f, 0.12f});
    float ca = cosf(arm_ang), sa = sinf(arm_ang);
    v3 ap_r = { ap.x, ap.y * ca - ap.z * sa, ap.y * sa + ap.z * ca };
    float d_arm = sd_box(v3_sub(ap_r, (v3){0.0f, 0.22f, 0.24f}), (v3){0.055f, 0.055f, 0.32f});
    if (d > d_arm) { d = d_arm; m = 4; }

    if (mat) *mat = m;
    return d;
}

static v3 calc_normal(v3 p) {
    const float e = 0.003f;
    return v3_norm((v3){
        map_scene((v3){p.x+e,p.y,p.z},NULL) - map_scene((v3){p.x-e,p.y,p.z},NULL),
        map_scene((v3){p.x,p.y+e,p.z},NULL) - map_scene((v3){p.x,p.y-e,p.z},NULL),
        map_scene((v3){p.x,p.y,p.z+e},NULL) - map_scene((v3){p.x,p.y,p.z-e},NULL)
    });
}

static v3 shade_ray(v3 ro, v3 rd) {
    float t = 0.0f; int mat = 0;
    for (int i = 0; i < 60; ++i) {
        v3 p = v3_add(ro, v3_mul(rd, t));
        float h = map_scene(p, &mat);
        if (0.0025f > h) {
            if (mat == 5) return (v3){0.12f, 0.96f, 0.85f};
            if (mat == 7) return (v3){1.00f, 0.22f, 0.25f};
            v3 n = calc_normal(p);
            v3 ldir = v3_norm((v3){0.55f, 0.85f, -0.50f});
            float diff = arrow_clampf(v3_dot(n, ldir), 0.0f, 1.0f);
            v3 base = (v3){0.7f, 0.75f, 0.82f};
            if (mat == 1) { int c = ((int)floorf(p.x*1.5f) + (int)floorf(p.z*1.5f)) & 1; base = c ? (v3){0.13f,0.17f,0.24f} : (v3){0.56f,0.62f,0.70f}; }
            else if (mat == 2) base = (v3){0.92f, 0.42f, 0.22f};
            else if (mat == 3) base = (v3){0.98f, 0.72f, 0.18f};
            else if (mat == 4) base = (v3){0.22f, 0.55f, 0.95f};
            else if (mat == 6) base = (v3){0.12f, 0.12f, 0.15f};
            return v3_mul(base, diff * 0.85f + 0.25f);
        }
        t += h;
        if (t > 16.0f) break;
    }
    return (v3){0.06f, 0.11f, 0.20f};
}

static LRESULT CALLBACK LabProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_SPACE) auto_mode = !auto_mode;
        if (wp == 'L') show_lidar = !show_lidar;
        if (wp == 'B' && MAX_BLOCKS > num_blocks) {
            /* Drop a new obstacle block right in front of the robot to test its reaction! */
            blk_x[num_blocks] = arrow_clampf(rx + sinf(ryaw) * 1.8f, -3.4f, 3.4f);
            blk_z[num_blocks] = arrow_clampf(rz + cosf(ryaw) * 1.8f, -3.4f, 3.4f);
            num_blocks++;
        }
        if (wp == 'C' && num_blocks > 0) num_blocks--;
        if (wp == VK_UP) spd_mult = arrow_clampf(spd_mult + 0.25f, 0.25f, 2.5f);
        if (wp == VK_DOWN) spd_mult = arrow_clampf(spd_mult - 0.25f, 0.25f, 2.5f);
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    const int W = 680, H = 382;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = LabProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowVisualRobotLab";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Visual 3D Robot Lab ? [B]: Drop Obstacle in Front | [C]: Remove Block | [L]: Lidar Rays | [Space]: Auto/Manual | [WASD]: Drive",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float t = 0.0f; MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.04f;
        g_d_left  = ray_sensor_dist(rx, rz, ryaw - 0.42f);
        g_d_mid   = ray_sensor_dist(rx, rz, ryaw);
        g_d_right = ray_sensor_dist(rx, rz, ryaw + 0.42f);

        float fx = sinf(ryaw), fz = cosf(ryaw);
        if (auto_mode) {
            if (1.15f > g_d_mid || 0.85f > g_d_left || 0.85f > g_d_right) {
                ryaw += (g_d_left > g_d_right) ? -0.09f : 0.09f;
                arm_ang = sinf(t * 5.0f) * 0.45f;
            } else {
                rx += fx * 0.11f * spd_mult; rz += fz * 0.11f * spd_mult;
                arm_ang = sinf(t * 2.0f) * 0.25f;
            }
        } else {
            if (GetAsyncKeyState('A') & 0x8000) ryaw -= 0.06f;
            if (GetAsyncKeyState('D') & 0x8000) ryaw += 0.06f;
            if ((GetAsyncKeyState('W') & 0x8000) && g_d_mid > 0.7f) { rx += fx * 0.07f; rz += fz * 0.07f; }
            if (GetAsyncKeyState('S') & 0x8000) { rx -= fx * 0.06f; rz -= fz * 0.06f; }
            if (GetAsyncKeyState('Q') & 0x8000) arm_ang = arrow_clampf(arm_ang + 0.05f, -0.8f, 0.8f);
            if (GetAsyncKeyState('E') & 0x8000) arm_ang = arrow_clampf(arm_ang - 0.05f, -0.8f, 0.8f);
        }

        v3 ro = { rx - 3.6f, 4.6f, rz - 3.8f };
        v3 fwd = v3_norm(v3_sub((v3){rx, -0.5f, rz}, ro));
        v3 right = v3_norm((v3){fwd.z, 0.0f, -fwd.x});
        v3 up = { fwd.y * right.z - fwd.z * right.y, fwd.z * right.x - fwd.x * right.z, fwd.x * right.y - fwd.y * right.x };

        #pragma omp parallel for schedule(dynamic, 4)
        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                v3 rd = v3_norm(v3_add(v3_add(v3_mul(right, u * 0.72f), v3_mul(up, v * 0.72f)), fwd));
                v3 c = shade_ray(ro, rd);
                fb[y*W + x] = ((uint32_t)(arrow_clampf(c.x,0,1)*255)<<16) | ((uint32_t)(arrow_clampf(c.y,0,1)*255)<<8) | (uint32_t)(arrow_clampf(c.z,0,1)*255);
            }
        }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(12);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}

