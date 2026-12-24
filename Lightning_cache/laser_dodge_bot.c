
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmsystem.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define W 920
#define H 518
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

/* Convert mouse cursor (mx, my) on screen to exact 3D ground coordinate (y = 0.55) */
static v3 screen_to_arena(int mx, int my) {
    float u = ((float)mx - (float)(W / 2)) / 490.0f;
    float v = ((float)(H / 2) - (float)my) / 490.0f;
    v3 rd = v3_norm(v3_add(v3_add(v3_mul(cam_right, u), v3_mul(cam_up, v)), cam_fwd));
    float t = (0.55f - cam_pos.y) / (fabsf(rd.y) > 1e-4f ? rd.y : -0.1f);
    if (0.5f > t) t = 12.0f;
    v3 hit = v3_add(cam_pos, v3_mul(rd, t));
    return (v3){ arrow_clampf(hit.x, -14.5f, 14.5f), 0.55f, arrow_clampf(hit.z, -14.5f, 14.5f) };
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

static void draw_cyl(v3 base, float r, float h, uint32_t col) {
    for (int i = 0; i < 12; ++i) {
        float a0 = (float)i * 0.5236f, a1 = (float)(i + 1) * 0.5236f;
        v3 b0 = {base.x + cosf(a0)*r, base.y, base.z + sinf(a0)*r}, b1 = {base.x + cosf(a1)*r, base.y, base.z + sinf(a1)*r};
        v3 t0 = {b0.x, base.y + h, b0.z}, t1 = {b1.x, base.y + h, b1.z};
        lab_quad3d(b0, b1, t1, t0, col); lab_tri3d((v3){base.x, base.y+h, base.z}, t0, t1, col);
    }
}

#define MAX_OBS 24
static float obs_x[MAX_OBS] = { -5.0f, 5.0f, -5.0f, 5.0f, 0.0f, -8.5f, 8.5f, 0.0f };
static float obs_z[MAX_OBS] = { -5.0f,-5.0f,  5.0f, 5.0f,-7.0f,  0.0f, 0.0f, 7.0f };
static int n_obs = 8;

static v3 turret_pos = { 0.0f, 0.95f, -13.5f };
static v3 aim_pt = { 0.0f, 0.55f, 0.0f };
static int mouse_x = W / 2, mouse_y = H / 2, firing_laser = 0, fire_cooldown = 0;
static float rx = 0.0f, rz = 2.0f, ryaw = 3.14f, dash_vx = 0.0f, dash_vz = 0.0f;
static int bot_hp = 100, hurt_t = 0, dodge_cd = 0;

static float dist_to_laser_line(float px, float pz, v3 a, v3 b, float* out_u) {
    float abx = b.x - a.x, abz = b.z - a.z;
    float len2 = abx*abx + abz*abz + 1e-6f;
    float u = arrow_clampf(((px - a.x)*abx + (pz - a.z)*abz) / len2, 0.0f, 1.0f);
    if (out_u) *out_u = u;
    float cx = a.x + abx * u, cz = a.z + abz * u;
    return hypotf(px - cx, pz - cz);
}

static v3 clip_laser_on_pillars(v3 a, v3 b) {
    float best_u = 1.0f;
    for (int i = 0; i < n_obs; ++i) {
        float u = 1.0f;
        float d = dist_to_laser_line(obs_x[i], obs_z[i], a, b, &u);
        if (0.58f > d && best_u > u) best_u = u;
    }
    return (v3){ a.x + (b.x - a.x)*best_u, 0.65f, a.z + (b.z - a.z)*best_u };
}

static LRESULT CALLBACK LaserDodgeProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_MOUSEMOVE) { mouse_x = LOWORD(lp); mouse_y = HIWORD(lp); }
    if (msg == WM_LBUTTONDOWN && 0 >= fire_cooldown) { firing_laser = 14; fire_cooldown = 22; Beep(720, 30); }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_SPACE && 0 >= fire_cooldown) { firing_laser = 14; fire_cooldown = 22; Beep(720, 30); }
        if (wp == 'B' && MAX_OBS > n_obs) { obs_x[n_obs] = aim_pt.x; obs_z[n_obs] = aim_pt.z; n_obs++; }
        if (wp == 'C' && n_obs > 0) n_obs--;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = LaserDodgeProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowLaserDodgeBot";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Laser Dodging 3D Robot Arena ? Move Mouse to Aim | [Left-Click / Space]: FIRE LASER | [B]: Place Cover Pillar | [Arrows]: Camera",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    float cam_yaw = 0.0f, t = 0.0f; MSG msg;
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.035f;
        if (hurt_t > 0) --hurt_t;
        if (dodge_cd > 0) --dodge_cd;
        if (fire_cooldown > 0) --fire_cooldown;
        if (firing_laser > 0) --firing_laser;
        if (GetAsyncKeyState(VK_LEFT) & 0x8000) cam_yaw -= 0.035f;
        if (GetAsyncKeyState(VK_RIGHT) & 0x8000) cam_yaw += 0.035f;

        for (int i = 0; i < W * H; ++i) { fb[i] = 0x070D19; zbuf[i] = 1e30f; }

        cam_pos = (v3){ sinf(cam_yaw) * 18.5f, 12.5f, -cosf(cam_yaw) * 18.5f };
        cam_fwd = v3_norm(v3_sub((v3){0.0f, 0.2f, 0.0f}, cam_pos));
        cam_right = v3_norm(v3_cross(cam_fwd, (v3){0, 1, 0}));
        cam_up = v3_cross(cam_right, cam_fwd);

        turret_pos = (v3){ sinf(cam_yaw) * 14.2f, 0.95f, -cosf(cam_yaw) * 14.2f };
        aim_pt = screen_to_arena(mouse_x, mouse_y);
        v3 ray_dir = v3_norm(v3_sub(aim_pt, turret_pos));
        v3 full_end = v3_add(turret_pos, v3_mul(ray_dir, 30.0f));
        v3 beam_end = clip_laser_on_pillars(turret_pos, full_end);

        float line_dist = dist_to_laser_line(rx, rz, turret_pos, beam_end, NULL);
        float steer_x = cosf(t * 0.7f) * 0.65f - rx * 0.06f;
        float steer_z = sinf(t * 0.55f) * 0.65f - rz * 0.06f;

        if (2.4f > line_dist) {
            float perp_x = -ray_dir.z, perp_z = ray_dir.x;
            float side = ((rx - turret_pos.x)*perp_x + (rz - turret_pos.z)*perp_z >= 0.0f) ? 1.0f : -1.0f;
            steer_x += perp_x * side * 3.8f; steer_z += perp_z * side * 3.8f;
            if (0 >= dodge_cd && 1.5f > line_dist) {
                dash_vx = perp_x * side * 0.55f; dash_vz = perp_z * side * 0.55f; dodge_cd = 28;
            }
        }

        for (int i = 0; i < n_obs; ++i) {
            float dx = rx - obs_x[i], dz = rz - obs_z[i];
            float d = hypotf(dx, dz) + 1e-5f;
            if (1.9f > d) { float w = (1.9f - d) / 1.9f; steer_x += (dx / d) * w * 2.2f; steer_z += (dz / d) * w * 2.2f; }
        }

        ryaw = atan2f(steer_x, steer_z);
        rx += sinf(ryaw) * 0.14f + dash_vx; rz += cosf(ryaw) * 0.14f + dash_vz;
        dash_vx *= 0.80f; dash_vz *= 0.80f;

        for (int i = 0; i < n_obs; ++i) {
            float dx = rx - obs_x[i], dz = rz - obs_z[i];
            float d = hypotf(dx, dz) + 1e-5f;
            if (1.05f > d) { rx = obs_x[i] + (dx / d) * 1.05f; rz = obs_z[i] + (dz / d) * 1.05f; }
        }
        rx = arrow_clampf(rx, -13.5f, 13.5f); rz = arrow_clampf(rz, -13.5f, 13.5f);

        if (firing_laser == 13) {
            float hit_d = dist_to_laser_line(rx, rz, turret_pos, beam_end, NULL);
            if (0.78f > hit_d) {
                hurt_t = 14; bot_hp = (bot_hp > 20) ? (bot_hp - 20) : 100;
                dash_vx += ray_dir.x * 0.45f; dash_vz += ray_dir.z * 0.45f; Beep(220, 45);
            }
        }

        for (int gx = -14; gx < 14; gx += 2)
            for (int gz = -14; gz < 14; gz += 2) {
                uint32_t tc = (((gx/2) + (gz/2)) & 1) ? 0x111C30 : 0x182742;
                lab_quad3d((v3){(float)gx,0,(float)gz}, (v3){(float)(gx+2),0,(float)gz},
                           (v3){(float)(gx+2),0,(float)(gz+2)}, (v3){(float)gx,0,(float)(gz+2)}, tc);
            }

        for (int i = 0; i < n_obs; ++i) draw_cyl((v3){obs_x[i], 0.0f, obs_z[i]}, 0.55f, 1.65f, 0xEA580C);

        float tyaw = atan2f(ray_dir.x, ray_dir.z);
        draw_cyl((v3){turret_pos.x, 0.0f, turret_pos.z}, 0.65f, 0.75f, 0x334155);
        draw_box(turret_pos, tyaw, (v3){-0.22f, -0.15f, -0.3f}, (v3){0.22f, 0.25f, 0.95f}, 0x38BDF8);

        lab_line3d(turret_pos, beam_end, 0x22D3EE, 0);
        if (firing_laser > 0) lab_line3d(turret_pos, beam_end, 0xF43F5E, 3);

        v3 rpos = {rx, 0.0f, rz};
        uint32_t bcol = (hurt_t > 0) ? 0xEF4444 : ((2.4f > line_dist) ? 0xFACC15 : 0x10B981);
        draw_box(rpos, ryaw, (v3){-0.44f, 0.18f, -0.52f}, (v3){0.44f, 0.64f, 0.52f}, bcol);
        draw_box(rpos, ryaw, (v3){-0.26f, 0.64f, -0.22f}, (v3){0.26f, 1.00f, 0.28f}, 0x2563EB);
        draw_box(rpos, ryaw, (v3){-0.18f, 0.76f,  0.27f}, (v3){0.18f, 0.88f, 0.31f}, (2.4f > line_dist) ? 0xEF4444 : 0x22D3EE);
        draw_box(rpos, ryaw, (v3){-0.54f, 0.02f, -0.38f}, (v3){-0.44f, 0.36f, 0.38f}, 0x0F172A);
        draw_box(rpos, ryaw, (v3){ 0.44f, 0.02f, -0.38f}, (v3){ 0.54f, 0.36f, 0.38f}, 0x0F172A);

        for (int y = 16; 34 > y; ++y)
            for (int x = 16; 216 > x; ++x)
                fb[y*W + x] = (x - 16 < bot_hp * 2) ? 0x10B981 : 0x1E293B;

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(8);
    }
    ReleaseDC(hwnd, hdc); return 0;
}
