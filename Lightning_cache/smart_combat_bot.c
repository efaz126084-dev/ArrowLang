
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define W 900
#define H 506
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
    float s = arrow_clampf(shade, 0.22f, 1.35f);
    uint32_t r = (uint32_t)arrow_clampf((float)((base >> 16) & 255) * s, 0.0f, 255.0f);
    uint32_t g = (uint32_t)arrow_clampf((float)((base >> 8) & 255) * s, 0.0f, 255.0f);
    uint32_t b = (uint32_t)arrow_clampf((float)(base & 255) * s, 0.0f, 255.0f);
    return (r << 16) | (g << 8) | b;
}

static inline int proj_pt(v3 p, float* sx, float* sy, float* sz) {
    v3 d = v3_sub(p, cam_pos);
    float z = v3_dot(d, cam_fwd);
    if (0.3f > z) return 0;
    float fov = 470.0f / z;
    *sx = (float)(W / 2) + v3_dot(d, cam_right) * fov;
    *sy = (float)(H / 2) - v3_dot(d, cam_up) * fov;
    *sz = z;
    return 1;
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
        float pz = z0 + (z1 - z0) * t - 0.03f;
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
    float lit = 0.40f + 0.70f * fabsf(v3_dot(n, v3_norm((v3){0.45f, 0.85f, -0.35f})));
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

static void draw_cyl(v3 base, float r, float h, uint32_t col) {
    for (int i = 0; i < 12; ++i) {
        float a0 = (float)i * 0.5236f, a1 = (float)(i + 1) * 0.5236f;
        v3 b0 = {base.x + cosf(a0)*r, base.y, base.z + sinf(a0)*r}, b1 = {base.x + cosf(a1)*r, base.y, base.z + sinf(a1)*r};
        v3 t0 = {b0.x, base.y + h, b0.z}, t1 = {b1.x, base.y + h, b1.z};
        lab_quad3d(b0, b1, t1, t0, col); lab_tri3d((v3){base.x, base.y+h, base.z}, t0, t1, col);
    }
}

static void draw_gem(v3 pos, float t, uint32_t col) {
    v3 top = {pos.x, pos.y + 0.95f, pos.z}, bot = {pos.x, pos.y + 0.1f, pos.z}, mid[4];
    for (int i = 0; i < 4; ++i) {
        float a = t * 2.5f + (float)i * 1.5708f;
        mid[i] = (v3){pos.x + cosf(a)*0.34f, pos.y + 0.52f, pos.z + sinf(a)*0.34f};
    }
    for (int i = 0; i < 4; ++i) { int j = (i + 1) & 3; lab_tri3d(top, mid[i], mid[j], col); lab_tri3d(bot, mid[j], mid[i], col); }
}

#define MAX_OBS 40
static float obs_x[MAX_OBS] = { -5.5f, 5.5f, -5.5f, 5.5f, 0.0f, 0.0f };
static float obs_z[MAX_OBS] = { -5.5f,-5.5f,  5.5f, 5.5f,-8.0f, 8.0f };
static int n_obs = 6;

#define MAX_GEMS 8
static float gem_x[MAX_GEMS] = { -11.0f, 11.0f, -11.0f, 11.0f, -8.0f, 8.0f, 0.0f, 0.0f };
static float gem_z[MAX_GEMS] = { -11.0f,-11.0f,  11.0f, 11.0f,  0.0f, 0.0f,-12.0f,12.0f };
static int gem_ok[MAX_GEMS] = { 1, 1, 1, 1, 1, 1, 1, 1 };

static float rx = -8.0f, rz = -8.0f, ryaw = 0.6f, kvx = 0.0f, kvz = 0.0f;
static float cam_orbit = -0.75f, cam_zoom = 10.5f;
static int auto_ai = 1, carrying_gem = 0, bot_hp = 100, hurt_t = 0, laser_t = 0;
static v3 laser_from = {0,0,0};

static LRESULT CALLBACK BotCombatProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_LBUTTONDOWN && MAX_OBS > n_obs) {
        int mx = LOWORD(lp), my = HIWORD(lp);
        int rx0 = W - 155, ry0 = 15;
        if (mx >= rx0 && rx0 + 140 >= mx && my >= ry0 && ry0 + 140 >= my) {
            obs_x[n_obs] = ((float)(mx - (rx0 + 70)) / 70.0f) * 15.0f;
            obs_z[n_obs] = ((float)((ry0 + 70) - my) / 70.0f) * 15.0f;
            n_obs++;
        }
    }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_SPACE) auto_ai = !auto_ai;
        if (wp == 'F') {
            laser_t = 10; hurt_t = 12; laser_from = cam_pos;
            bot_hp = (bot_hp > 20) ? (bot_hp - 20) : 100;
            v3 push = v3_norm((v3){rx - cam_pos.x, 0.0f, rz - cam_pos.z});
            kvx += push.x * 0.45f; kvz += push.z * 0.45f;
            Beep(260, 35);
        }
        if (wp == 'B' && MAX_OBS > n_obs) {
            obs_x[n_obs] = arrow_clampf(rx + sinf(ryaw) * 2.6f, -14.0f, 14.0f);
            obs_z[n_obs] = arrow_clampf(rz + cosf(ryaw) * 2.6f, -14.0f, 14.0f);
            n_obs++;
        }
        if (wp == 'C' && n_obs > 0) n_obs--;
        if (wp == 'G') { for (int g = 0; g < MAX_GEMS; ++g) if (!gem_ok[g]) { gem_ok[g] = 1; break; } }
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = BotCombatProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowSmartCombatBot";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Smart 3D Robot & Attack Lab ? [F]: ATTACK Robot | Click Radar: Place Pillar | [Space]: AI/WASD | [Arrows]: Camera",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float t = 0.0f; MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.035f;
        if (hurt_t > 0) --hurt_t;
        if (laser_t > 0) --laser_t;
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) cam_orbit -= 0.04f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) cam_orbit += 0.04f;
        if (GetAsyncKeyState(VK_UP) & 0x8000) cam_zoom = arrow_clampf(cam_zoom - 0.18f, 5.0f, 18.0f);
        if (GetAsyncKeyState(VK_DOWN) & 0x8000) cam_zoom = arrow_clampf(cam_zoom + 0.18f, 5.0f, 18.0f);

        float tx = 0.0f, tz = 0.0f;
        if (!carrying_gem) {
            float best_gd = 1e9f;
            for (int g = 0; g < MAX_GEMS; ++g) {
                if (!gem_ok[g]) continue;
                float gd = hypotf(gem_x[g] - rx, gem_z[g] - rz);
                if (best_gd > gd) { best_gd = gd; tx = gem_x[g]; tz = gem_z[g]; }
            }
        }

        if (auto_ai) {
            float gx = tx - rx, gz = tz - rz;
            float gl = hypotf(gx, gz) + 1e-5f;
            float steer_x = gx / gl, steer_z = gz / gl;
            for (int i = 0; i < n_obs; ++i) {
                float dx = rx - obs_x[i], dz = rz - obs_z[i];
                float d = hypotf(dx, dz) + 1e-5f;
                if (2.1f > d) {
                    float w = (2.1f - d) / 2.1f;
                    steer_x += (dx / d) * w * 1.8f + (-dz / d) * w * 0.9f;
                    steer_z += (dz / d) * w * 1.8f + ( dx / d) * w * 0.9f;
                }
            }
            float target_yaw = atan2f(steer_x, steer_z);
            float dy = atan2f(sinf(target_yaw - ryaw), cosf(target_yaw - ryaw));
            ryaw += arrow_clampf(dy, -0.14f, 0.14f);
            rx += sinf(ryaw) * 0.12f; rz += cosf(ryaw) * 0.12f;
        } else {
            float fx = sinf(ryaw), fz = cosf(ryaw);
            if (GetAsyncKeyState('A') & 0x8000) ryaw -= 0.06f;
            if (GetAsyncKeyState('D') & 0x8000) ryaw += 0.06f;
            if (GetAsyncKeyState('W') & 0x8000) { rx += fx * 0.13f; rz += fz * 0.13f; }
            if (GetAsyncKeyState('S') & 0x8000) { rx -= fx * 0.09f; rz -= fz * 0.09f; }
        }

        rx += kvx; rz += kvz; kvx *= 0.82f; kvz *= 0.82f;
        for (int i = 0; i < n_obs; ++i) {
            float dx = rx - obs_x[i], dz = rz - obs_z[i];
            float d = hypotf(dx, dz) + 1e-5f;
            if (1.02f > d) { rx = obs_x[i] + (dx / d) * 1.02f; rz = obs_z[i] + (dz / d) * 1.02f; }
        }
        rx = arrow_clampf(rx, -15.2f, 15.2f);
        rz = arrow_clampf(rz, -15.2f, 15.2f);

        if (!carrying_gem) {
            for (int g = 0; g < MAX_GEMS; ++g)
                if (gem_ok[g] && 1.15f > hypotf(rx - gem_x[g], rz - gem_z[g])) { gem_ok[g] = 0; carrying_gem = 1; break; }
        } else if (1.45f > hypotf(rx, rz)) {
            carrying_gem = 0;
            for (int g = 0; g < MAX_GEMS; ++g) if (!gem_ok[g]) { gem_ok[g] = 1; break; }
        }

        for (int i = 0; i < W * H; ++i) { fb[i] = 0x09111E; zbuf[i] = 1e30f; }
        cam_pos = (v3){ rx + sinf(cam_orbit) * cam_zoom, cam_zoom * 0.72f, rz + cosf(cam_orbit) * cam_zoom };
        cam_fwd = v3_norm(v3_sub((v3){rx, 0.45f, rz}, cam_pos));
        cam_right = v3_norm(v3_cross(cam_fwd, (v3){0, 1, 0}));
        cam_up = v3_cross(cam_right, cam_fwd);

        int cx = (int)floorf(rx), cz = (int)floorf(rz);
        for (int gx = cx - 10; gx <= cx + 10; ++gx)
            for (int gz = cz - 10; gz <= cz + 10; ++gz) {
                if (gx < -16 || gx >= 16 || gz < -16 || gz >= 16) continue;
                uint32_t tc = ((gx + gz) & 1) ? 0x152238 : 0x1D2E4A;
                if (gx >= -1 && gx <= 0 && gz >= -1 && gz <= 0) tc = 0x10B981;
                lab_quad3d((v3){(float)gx,0,(float)gz}, (v3){(float)(gx+1),0,(float)gz},
                           (v3){(float)(gx+1),0,(float)(gz+1)}, (v3){(float)gx,0,(float)(gz+1)}, tc);
            }

        for (int i = 0; i < n_obs; ++i) draw_cyl((v3){obs_x[i], 0.0f, obs_z[i]}, 0.52f, 1.55f, 0xEA580C);
        for (int g = 0; g < MAX_GEMS; ++g) if (gem_ok[g]) draw_gem((v3){gem_x[g], 0.1f, gem_z[g]}, t, 0x22D3EE);

        v3 rpos = {rx, 0.0f, rz};
        uint32_t body_col = (hurt_t > 0) ? 0xEF4444 : 0xF59E0B;
        draw_box(rpos, ryaw, (v3){-0.44f, 0.18f, -0.54f}, (v3){0.44f, 0.64f, 0.54f}, body_col);
        draw_box(rpos, ryaw, (v3){-0.26f, 0.64f, -0.22f}, (v3){0.26f, 1.00f, 0.28f}, (hurt_t > 0) ? 0xDC2626 : 0x2563EB);
        draw_box(rpos, ryaw, (v3){-0.18f, 0.76f,  0.27f}, (v3){0.18f, 0.88f, 0.31f}, 0x22D3EE);
        draw_box(rpos, ryaw, (v3){-0.54f, 0.02f, -0.38f}, (v3){-0.44f, 0.36f, 0.38f}, 0x0F172A);
        draw_box(rpos, ryaw, (v3){ 0.44f, 0.02f, -0.38f}, (v3){ 0.54f, 0.36f, 0.38f}, 0x0F172A);
        if (carrying_gem) draw_gem((v3){rx, 1.05f, rz}, t * 1.5f, 0x22D3EE);
        if (laser_t > 0) lab_line3d(v3_add(laser_from, (v3){0,-0.4f,0}), (v3){rx, 0.55f, rz}, 0xF43F5E, 2);

        for (int y = 16; 32 > y; ++y)
            for (int x = 16; 216 > x; ++x)
                fb[y*W + x] = (x - 16 < bot_hp * 2) ? 0xEF4444 : 0x1E293B;

        int mx0 = W - 155, my0 = 15, msz = 140;
        for (int y = my0; y < my0 + msz; ++y)
            for (int x = mx0; x < mx0 + msz; ++x)
                fb[y*W + x] = (x==mx0 || x==mx0+msz-1 || y==my0 || y==my0+msz-1) ? 0x38BDF8 : 0x09101D;
        for (int dy = -5; dy <= 5; ++dy) for (int dx = -5; dx <= 5; ++dx) fb[(my0+70+dy)*W + (mx0+70+dx)] = 0x10B981;
        for (int i = 0; i < n_obs; ++i) {
            int ox = mx0 + 70 + (int)(obs_x[i] * 4.3f), oz = my0 + 70 - (int)(obs_z[i] * 4.3f);
            for (int dy = -2; dy <= 2; ++dy) for (int dx = -2; dx <= 2; ++dx) fb[(oz+dy)*W + (ox+dx)] = 0xEA580C;
        }
        int rmx = mx0 + 70 + (int)(rx * 4.3f), rmz = my0 + 70 - (int)(rz * 4.3f);
        for (int dy = -3; dy <= 3; ++dy) for (int dx = -3; dx <= 3; ++dx) fb[(rmz+dy)*W + (rmx+dx)] = 0xFACC15;

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(8);
    }
    ReleaseDC(hwnd, hdc); return 0;
}
