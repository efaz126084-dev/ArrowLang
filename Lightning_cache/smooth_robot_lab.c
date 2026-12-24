
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

#define W 800
#define H 450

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

static inline uint32_t shade_color(uint32_t base, float shade) {
    float s = arrow_clampf(shade, 0.15f, 1.35f);
    uint32_t r = (uint32_t)arrow_clampf((float)((base >> 16) & 255) * s, 0.0f, 255.0f);
    uint32_t g = (uint32_t)arrow_clampf((float)((base >> 8) & 255) * s, 0.0f, 255.0f);
    uint32_t b = (uint32_t)arrow_clampf((float)(base & 255) * s, 0.0f, 255.0f);
    return (r << 16) | (g << 8) | b;
}

static inline int project_pt(v3 p, float* sx, float* sy, float* sz) {
    v3 d = v3_sub(p, cam_pos);
    float z = v3_dot(d, cam_fwd);
    if (0.25f > z) return 0;
    float x = v3_dot(d, cam_right);
    float y = v3_dot(d, cam_up);
    float fov = 420.0f / z;
    *sx = (float)(W / 2) + x * fov;
    *sy = (float)(H / 2) - y * fov;
    *sz = z;
    return 1;
}

static void lab_draw_line3d(v3 a, v3 b, uint32_t col, int thick) {
    float x0, y0, z0, x1, y1, z1;
    if (!project_pt(a, &x0, &y0, &z0) || !project_pt(b, &x1, &y1, &z1)) return;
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

static void draw_tri3d(v3 p0, v3 p1, v3 p2, uint32_t col) {
    v3 n = v3_norm(v3_cross(v3_sub(p1, p0), v3_sub(p2, p0)));
    v3 ldir = v3_norm((v3){0.45f, 0.85f, -0.35f});
    float lit = 0.35f + 0.75f * fabsf(v3_dot(n, ldir));
    uint32_t sc = shade_color(col, lit);

    float x0, y0, z0, x1, y1, z1, x2, y2, z2;
    if (!project_pt(p0, &x0, &y0, &z0) || !project_pt(p1, &x1, &y1, &z1) || !project_pt(p2, &x2, &y2, &z2)) return;

    int minx = (int)fmaxf(0.0f, fminf(x0, fminf(x1, x2)));
    int maxx = (int)fminf((float)(W - 1), fmaxf(x0, fmaxf(x1, x2)));
    int miny = (int)fmaxf(0.0f, fminf(y0, fminf(y1, y2)));
    int maxy = (int)fminf((float)(H - 1), fmaxf(y0, fmaxf(y1, y2)));
    float area = (x1 - x0)*(y2 - y0) - (y1 - y0)*(x2 - x0);
    if (1e-3f > fabsf(area)) return;
    float inv_a = 1.0f / area;

    for (int y = miny; y <= maxy; ++y) {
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
}

static void draw_quad3d(v3 a, v3 b, v3 c, v3 d, uint32_t col) {
    draw_tri3d(a, b, c, col);
    draw_tri3d(a, c, d, col);
}

static v3 rot_y(v3 p, float ang, v3 org) {
    float c = cosf(ang), s = sinf(ang);
    return (v3){ org.x + p.x*c + p.z*s, org.y + p.y, org.z - p.x*s + p.z*c };
}

static void draw_box_rot(v3 org, float yaw, v3 mn, v3 mx, uint32_t col) {
    v3 c[8] = {
        rot_y((v3){mn.x,mn.y,mn.z},yaw,org), rot_y((v3){mx.x,mn.y,mn.z},yaw,org),
        rot_y((v3){mx.x,mx.y,mn.z},yaw,org), rot_y((v3){mn.x,mx.y,mn.z},yaw,org),
        rot_y((v3){mn.x,mn.y,mx.z},yaw,org), rot_y((v3){mx.x,mn.y,mx.z},yaw,org),
        rot_y((v3){mx.x,mx.y,mx.z},yaw,org), rot_y((v3){mn.x,mx.y,mx.z},yaw,org)
    };
    draw_quad3d(c[0],c[1],c[2],c[3],col); draw_quad3d(c[5],c[4],c[7],c[6],col);
    draw_quad3d(c[4],c[0],c[3],c[7],col); draw_quad3d(c[1],c[5],c[6],c[2],col);
    draw_quad3d(c[3],c[2],c[6],c[7],col); draw_quad3d(c[4],c[5],c[1],c[0],col);
}

static void draw_cylinder(v3 base, float r, float h, uint32_t col) {
    for (int i = 0; i < 10; ++i) {
        float a0 = (float)i * 0.6283f, a1 = (float)(i + 1) * 0.6283f;
        v3 b0 = {base.x + cosf(a0)*r, base.y, base.z + sinf(a0)*r};
        v3 b1 = {base.x + cosf(a1)*r, base.y, base.z + sinf(a1)*r};
        v3 t0 = {b0.x, base.y + h, b0.z}, t1 = {b1.x, base.y + h, b1.z};
        draw_quad3d(b0, b1, t1, t0, col);
        draw_tri3d((v3){base.x, base.y+h, base.z}, t0, t1, col);
    }
}

static void draw_crystal(v3 pos, float t, uint32_t col) {
    v3 top = {pos.x, pos.y + 0.85f, pos.z}, bot = {pos.x, pos.y + 0.05f, pos.z}, mid[4];
    for (int i = 0; i < 4; ++i) {
        float a = t * 2.0f + (float)i * 1.5708f;
        mid[i] = (v3){pos.x + cosf(a)*0.30f, pos.y + 0.45f, pos.z + sinf(a)*0.30f};
    }
    for (int i = 0; i < 4; ++i) {
        int j = (i + 1) & 3;
        draw_tri3d(top, mid[i], mid[j], col);
        draw_tri3d(bot, mid[j], mid[i], col);
    }
}

#define MAX_OBS 12
static float obs_x[MAX_OBS] = { 2.0f, -2.2f, 0.0f, -2.5f };
static float obs_z[MAX_OBS] = { 1.5f, -1.0f, 3.0f,  2.5f };
static int n_obs = 4;

static float gem_x[5] = { 3.2f, -3.5f, 1.0f, -1.2f, 3.6f };
static float gem_z[5] = { -2.8f, 1.5f, -3.2f, 3.8f, 3.2f };
static int gem_active[5] = { 1, 1, 1, 1, 1 };

static float rx = -1.5f, rz = -2.5f, ryaw = 0.5f, arm_a = 0.0f;
static int auto_pilot = 1, show_lidar = 1, score = 0;

static float sense_dist(float ang) {
    float dx = sinf(ang), dz = cosf(ang);
    for (float d = 0.4f; 4.2f >= d; d += 0.15f) {
        float px = rx + dx * d, pz = rz + dz * d;
        if (fabsf(px) > 5.4f || fabsf(pz) > 5.4f) return d;
        for (int i = 0; i < n_obs; ++i)
            if (0.78f > fabsf(px - obs_x[i]) && 0.78f > fabsf(pz - obs_z[i])) return d;
    }
    return 4.2f;
}

static LRESULT CALLBACK SmoothLabProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_SPACE) auto_pilot = !auto_pilot;
        if (wp == 'L') show_lidar = !show_lidar;
        if (wp == 'B' && MAX_OBS > n_obs) {
            obs_x[n_obs] = arrow_clampf(rx + sinf(ryaw) * 2.2f, -4.5f, 4.5f);
            obs_z[n_obs] = arrow_clampf(rz + cosf(ryaw) * 2.2f, -4.5f, 4.5f);
            n_obs++;
        }
        if (wp == 'C' && n_obs > 0) n_obs--;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = SmoothLabProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowSmoothRobot3D";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "Smooth 120-FPS 3D Robotics Lab ? [Space]: Auto/Drive | [WASD]: Move | [B]: Add Pillar | [C]: Remove | [L]: Lidar",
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

        float dl = sense_dist(ryaw - 0.45f), dm = sense_dist(ryaw), dr = sense_dist(ryaw + 0.45f);
        float fx = sinf(ryaw), fz = cosf(ryaw);

        if (auto_pilot) {
            if (1.45f > dm || 1.05f > dl || 1.05f > dr) {
                ryaw += (dl > dr) ? -0.07f : 0.07f;
                arm_a = sinf(t * 6.0f) * 0.45f;
            } else {
                rx += fx * 0.075f; rz += fz * 0.075f;
                arm_a = sinf(t * 2.5f) * 0.2f;
            }
        } else {
            if (GetAsyncKeyState('A') & 0x8000) ryaw -= 0.06f;
            if (GetAsyncKeyState('D') & 0x8000) ryaw += 0.06f;
            if ((GetAsyncKeyState('W') & 0x8000) && dm > 0.85f) { rx += fx * 0.09f; rz += fz * 0.09f; }
            if (GetAsyncKeyState('S') & 0x8000) { rx -= fx * 0.07f; rz -= fz * 0.07f; }
            if (GetAsyncKeyState('Q') & 0x8000) arm_a = arrow_clampf(arm_a + 0.06f, -0.8f, 0.8f);
            if (GetAsyncKeyState('E') & 0x8000) arm_a = arrow_clampf(arm_a - 0.06f, -0.8f, 0.8f);
        }

        for (int g = 0; g < 5; ++g)
            if (gem_active[g] && 0.95f > hypotf(rx - gem_x[g], rz - gem_z[g])) { gem_active[g] = 0; score++; }

        for (int i = 0; i < W * H; ++i) { fb[i] = 0x0B1324; zbuf[i] = 1e30f; }

        cam_pos = (v3){ rx - 4.2f, 4.8f, rz - 4.5f };
        cam_fwd = v3_norm(v3_sub((v3){rx, 0.4f, rz}, cam_pos));
        cam_right = v3_norm(v3_cross(cam_fwd, (v3){0, 1, 0}));
        cam_up = v3_cross(cam_right, cam_fwd);

        for (int gx = -6; gx < 6; ++gx)
            for (int gz = -6; gz < 6; ++gz) {
                uint32_t tc = ((gx + gz) & 1) ? 0x162238 : 0x1E2E4A;
                draw_quad3d((v3){(float)gx,0,(float)gz}, (v3){(float)(gx+1),0,(float)gz},
                            (v3){(float)(gx+1),0,(float)(gz+1)}, (v3){(float)gx,0,(float)(gz+1)}, tc);
            }
        for (int g = -6; g <= 6; ++g) {
            lab_draw_line3d((v3){(float)g, 0.01f, -6}, (v3){(float)g, 0.01f, 6}, 0x2563EB, 0);
            lab_draw_line3d((v3){-6, 0.01f, (float)g}, (v3){6, 0.01f, (float)g}, 0x2563EB, 0);
        }

        draw_box_rot((v3){0,0,0}, 0, (v3){-6.1f,0,-6.1f}, (v3){6.1f,0.65f,-5.9f}, 0x334155);
        draw_box_rot((v3){0,0,0}, 0, (v3){-6.1f,0, 5.9f}, (v3){6.1f,0.65f, 6.1f}, 0x334155);
        draw_box_rot((v3){0,0,0}, 0, (v3){-6.1f,0,-6.0f}, (v3){-5.9f,0.65f,6.0f}, 0x334155);
        draw_box_rot((v3){0,0,0}, 0, (v3){ 5.9f,0,-6.0f}, (v3){ 6.1f,0.65f,6.0f}, 0x334155);

        for (int i = 0; i < n_obs; ++i) draw_cylinder((v3){obs_x[i], 0.0f, obs_z[i]}, 0.45f, 1.35f, 0xEA580C);
        for (int g = 0; g < 5; ++g) if (gem_active[g]) draw_crystal((v3){gem_x[g], 0.1f, gem_z[g]}, t, 0x22D3EE);

        v3 rpos = {rx, 0.0f, rz};
        draw_box_rot(rpos, ryaw, (v3){-0.42f, 0.18f, -0.52f}, (v3){0.42f, 0.62f, 0.52f}, 0xF59E0B);
        draw_box_rot(rpos, ryaw, (v3){-0.26f, 0.62f, -0.22f}, (v3){0.26f, 0.98f, 0.28f}, 0x2563EB);
        draw_box_rot(rpos, ryaw, (v3){-0.18f, 0.74f,  0.27f}, (v3){0.18f, 0.86f, 0.31f}, (1.45f > dm) ? 0xEF4444 : 0x22D3EE);
        draw_box_rot(rpos, ryaw, (v3){-0.52f, 0.02f, -0.35f}, (v3){-0.42f, 0.34f, 0.35f}, 0x0F172A);
        draw_box_rot(rpos, ryaw, (v3){ 0.42f, 0.02f, -0.35f}, (v3){ 0.52f, 0.34f, 0.35f}, 0x0F172A);
        draw_box_rot(rpos, ryaw, (v3){-0.03f, 0.98f, -0.10f}, (v3){ 0.03f, 1.32f, -0.04f}, 0xFACC15);
        draw_box_rot(rpos, ryaw, (v3){ 0.30f, 0.45f,  0.10f}, (v3){ 0.42f, 0.56f + arm_a*0.2f, 0.78f}, 0x38BDF8);

        if (show_lidar) {
            v3 eye = rot_y((v3){0.0f, 0.80f, 0.32f}, ryaw, rpos);
            float angs[3] = { ryaw - 0.45f, ryaw, ryaw + 0.45f };
            float ds[3] = { dl, dm, dr };
            for (int b = 0; b < 3; ++b) {
                v3 endp = { rx + sinf(angs[b])*ds[b], 0.80f, rz + cosf(angs[b])*ds[b] };
                lab_draw_line3d(eye, endp, (1.45f > ds[b]) ? 0xEF4444 : 0x10B981, 1);
            }
        }

        int mx0 = W - 135, my0 = 15, msz = 120;
        for (int y = my0; y < my0 + msz; ++y)
            for (int x = mx0; x < mx0 + msz; ++x)
                fb[y*W + x] = (x==mx0 || x==mx0+msz-1 || y==my0 || y==my0+msz-1) ? 0x38BDF8 : 0x09101D;
        for (int i = 0; i < n_obs; ++i) {
            int ox = mx0 + 60 + (int)(obs_x[i] * 9.0f), oz = my0 + 60 - (int)(obs_z[i] * 9.0f);
            for (int dy = -3; dy <= 3; ++dy) for (int dx = -3; dx <= 3; ++dx) fb[(oz+dy)*W + (ox+dx)] = 0xEA580C;
        }
        int rmx = mx0 + 60 + (int)(rx * 9.0f), rmz = my0 + 60 - (int)(rz * 9.0f);
        for (int dy = -3; dy <= 3; ++dy) for (int dx = -3; dx <= 3; ++dx) fb[(rmz+dy)*W + (rmx+dx)] = 0xFACC15;

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(8);
    }
    ReleaseDC(hwnd, hdc); return 0;
}
