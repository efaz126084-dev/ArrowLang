#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdint.h>
#include <math.h>
#include <stdio.h>

#define W 960
#define H 600

static uint32_t fb[W * H];
static int render_style = 0; /* 0=AAA PBR, 1=Low-Poly, 2=Voxel, 3=Anime Cel-Shading */
static float cam_x = 0.0f, cam_y = 2.4f, cam_z = -7.5f, cam_yaw = 0.0f;
static float anim_t = 0.0f;

static inline uint32_t pack_rgb(int r, int g, int b) {
    if (r < 0) r = 0; if (r > 255) r = 255;
    if (g < 0) g = 0; if (g > 255) g = 255;
    if (b < 0) b = 0; if (b > 255) b = 255;
    return ((uint32_t)r << 16) | ((uint32_t)g << 8) | (uint32_t)b;
}

static float map_scene(float px, float py, float pz, int* mat_id) {
    /* Ground plane */
    float d_ground = py + 1.0f;
    int best_mat = 1;
    float d = d_ground;

    /* Central Hero Object (Rotates/Bobs in real time) */
    float hy = 0.6f + 0.35f * sinf(anim_t * 2.2f);
    float dx = px, dy = py - hy, dz = pz;
    float d_hero;
    if (render_style == 2) {
        /* Voxel Cube SDF */
        float qx = fabsf(dx) - 1.15f, qy = fabsf(dy) - 1.15f, qz = fabsf(dz) - 1.15f;
        float out = sqrtf(fmaxf(qx,0)*fmaxf(qx,0) + fmaxf(qy,0)*fmaxf(qy,0) + fmaxf(qz,0)*fmaxf(qz,0));
        d_hero = out + fminf(fmaxf(qx, fmaxf(qy, qz)), 0.0f);
    } else if (render_style == 1) {
        /* Low-Poly Octahedron Crystal SDF */
        float s = (fabsf(dx) + fabsf(dy) + fabsf(dz) - 1.65f) * 0.57735f;
        d_hero = s;
    } else {
        /* AAA PBR & Anime Sphere + Orbiting Satellites */
        d_hero = sqrtf(dx*dx + dy*dy + dz*dz) - 1.25f;
    }
    if (d_hero < d) { d = d_hero; best_mat = 2; }

    /* Orbiting Ternary AI Drone */
    float ox = cosf(anim_t * 1.7f) * 2.8f;
    float oz = sinf(anim_t * 1.7f) * 2.8f;
    float d_drone = sqrtf((px-ox)*(px-ox) + (py-1.1f)*(py-1.1f) + (pz-oz)*(pz-oz)) - 0.55f;
    if (d_drone < d) { d = d_drone; best_mat = 3; }

    *mat_id = best_mat;
    return d;
}

static void calc_normal(float x, float y, float z, float* nx, float* ny, float* nz) {
    int m;
    const float e = 0.015f;
    *nx = map_scene(x+e, y, z, &m) - map_scene(x-e, y, z, &m);
    *ny = map_scene(x, y+e, z, &m) - map_scene(x, y-e, z, &m);
    *nz = map_scene(x, y, z+e, &m) - map_scene(x, y, z-e, &m);
    float len = sqrtf((*nx)*(*nx) + (*ny)*(*ny) + (*nz)*(*nz)) + 1e-6f;
    *nx /= len; *ny /= len; *nz /= len;
}

static void render_frame(void) {
    float cy = cosf(cam_yaw), sy = sinf(cam_yaw);
    float lx = 0.577f, ly = 0.577f, lz = -0.577f;

    for (int y = 0; y < H; ++y) {
        float v = (1.0f - 2.0f * ((float)y / (float)H)) * 0.65f;
        for (int x = 0; x < W; ++x) {
            float u = (2.0f * ((float)x / (float)W) - 1.0f) * ((float)W / (float)H) * 0.65f;
            float rdx = u * cy + 1.0f * sy;
            float rdy = v - 0.22f;
            float rdz = -u * sy + 1.0f * cy;
            float rlen = sqrtf(rdx*rdx + rdy*rdy + rdz*rdz);
            rdx /= rlen; rdy /= rlen; rdz /= rlen;

            float t = 0.0f, min_edge = 100.0f;
            int mat = 0;
            bool hit = false;
            for (int step = 0; step < 56; ++step) {
                float px = cam_x + rdx * t;
                float py = cam_y + rdy * t;
                float pz = cam_z + rdz * t;
                float d = map_scene(px, py, pz, &mat);
                if (mat != 1 && d < min_edge) min_edge = d;
                if (d < 0.015f) { hit = true; break; }
                t += d;
                if (t > 32.0f) break;
            }

            if (!hit) {
                /* Sky Gradient tailored per style */
                float sky = 1.0f - (float)y / (float)H;
                if (render_style == 3) fb[y*W + x] = pack_rgb((int)(90 + sky*80), (int)(170 + sky*75), 255);
                else if (render_style == 1) fb[y*W + x] = pack_rgb((int)(45 + sky*70), (int)(35 + sky*60), (int)(90 + sky*110));
                else fb[y*W + x] = pack_rgb((int)(20 + sky*55), (int)(35 + sky*85), (int)(65 + sky*135));
                continue;
            }

            float hx = cam_x + rdx * t, hy = cam_y + rdy * t, hz = cam_z + rdz * t;
            float nx, ny, nz;
            calc_normal(hx, hy, hz, &nx, &ny, &nz);

            float ndotl = fmaxf(0.0f, nx*lx + ny*ly + nz*lz);
            float br = 120.0f, bg = 130.0f, bb = 145.0f;
            if (mat == 1) {
                int checker = (((int)floorf(hx) + (int)floorf(hz)) & 1);
                br = checker ? 75.0f : 110.0f;
                bg = checker ? 95.0f : 135.0f;
                bb = checker ? 85.0f : 115.0f;
            } else if (mat == 2) {
                br = 60.0f; bg = 175.0f; bb = 255.0f;
            } else if (mat == 3) {
                br = 255.0f; bg = 95.0f; bb = 110.0f;
            }

            float shade = 0.22f + 0.78f * ndotl;
            if (render_style == 0) {
                /* AAA PBR Specular Highlight */
                float spec = powf(fmaxf(0.0f, ny * 0.7f - rdz * 0.5f), 16.0f) * 0.65f;
                shade += spec;
            } else if (render_style == 1) {
                /* Low-Poly Quantized Facet Shading */
                shade = floorf(shade * 5.0f) / 5.0f + 0.15f;
            } else if (render_style == 2) {
                /* Voxel Crisp Grid Edges */
                float gx = fabsf(hx - roundf(hx));
                float gz = fabsf(hz - roundf(hz));
                if (gx < 0.04f || gz < 0.04f) shade *= 0.68f;
            } else if (render_style == 3) {
                /* Anime Cel-Shading Bands + Black Ink Outline */
                float rim = fabsf(nx*rdx + ny*rdy + nz*rdz);
                if (mat != 1 && rim < 0.28f) { fb[y*W + x] = pack_rgb(15, 15, 25); continue; }
                shade = (ndotl > 0.55f) ? 1.15f : ((ndotl > 0.18f) ? 0.72f : 0.42f);
            }

            float fog = fminf(1.0f, t / 32.0f);
            int fr = (int)((br * shade) * (1.0f - fog) + 30.0f * fog);
            int fg = (int)((bg * shade) * (1.0f - fog) + 45.0f * fog);
            int fb_c = (int)((bb * shade) * (1.0f - fog) + 70.0f * fog);
            fb[y*W + x] = pack_rgb(fr, fg, fb_c);
        }
    }
}

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY) { PostQuitMessage(0); return 0; }
    if (msg == WM_KEYDOWN) {
        if (wp == '1') render_style = 0;
        else if (wp == '2') render_style = 1;
        else if (wp == '3') render_style = 2;
        else if (wp == '4') render_style = 3;
        else if (wp == 'W') { cam_z += cosf(cam_yaw)*0.45f; cam_x += sinf(cam_yaw)*0.45f; }
        else if (wp == 'S') { cam_z -= cosf(cam_yaw)*0.45f; cam_x -= sinf(cam_yaw)*0.45f; }
        else if (wp == 'A') cam_yaw -= 0.12f;
        else if (wp == 'D') cam_yaw += 0.12f;
        else if (wp == VK_ESCAPE) PostQuitMessage(0);
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int WINAPI WinMain(HINSTANCE hInst, HINSTANCE hPrev, LPSTR cmd, int show) {
    WNDCLASSA wc = {0};
    wc.lpfnWndProc = WndProc;
    wc.hInstance = hInst;
    wc.lpszClassName = "Spark3DStudioWnd";
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    RegisterClassA(&wc);

    HWND hwnd = CreateWindowA("Spark3DStudioWnd", "Spark3D Studio v2.0 ? [1] AAA PBR | [2] Low-Poly | [3] Voxel | [4] Anime Cel-Shading | WASD Move",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, hInst, NULL);

    BITMAPINFO bmi = {0};
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = W;
    bmi.bmiHeader.biHeight = -H;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    MSG msg;
    HDC hdc = GetDC(hwnd);
    const char* mode_names[4] = { "MODE: AAA PBR REALISTIC", "MODE: LOW-POLY GEOMETRIC", "MODE: VOXEL BLOCK WORLD", "MODE: ANIME CEL-SHADING" };

    while (1) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        anim_t += 0.035f;
        render_frame();
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, RGB(255, 255, 180));
        TextOutA(hdc, 16, 14, mode_names[render_style], (int)strlen(mode_names[render_style]));
        TextOutA(hdc, 16, 36, "Press [1] AAA PBR  [2] Low-Poly  [3] Voxel  [4] Anime Toon  |  [W/A/S/D] Camera", 78);
        Sleep(16);
    }
    return 0;
}
