
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

static int g_shape = 0; /* 0: Tesseract, 1: 5-Cell Simplex, 2: 16-Cell Orthoplex, 3: 4D Hypersphere Slice */
static float g_w_offset = 0.0f;

static LRESULT CALLBACK Wnd4DProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_KEYDOWN) {
        if (wp == '1') g_shape = 0;
        if (wp == '2') g_shape = 1;
        if (wp == '3') g_shape = 2;
        if (wp == '4') g_shape = 3;
        if (wp == VK_UP) g_w_offset = arrow_clampf(g_w_offset + 0.12f, -1.4f, 1.4f);
        if (wp == VK_DOWN) g_w_offset = arrow_clampf(g_w_offset - 0.12f, -1.4f, 1.4f);
        if (wp == 'R') g_w_offset = 0.0f;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

static void draw_line_2d(HDC hdc, int x0, int y0, int x1, int y1, COLORREF col, int thick) {
    HPEN pen = CreatePen(PS_SOLID, thick, col);
    SelectObject(hdc, pen);
    MoveToEx(hdc, x0, y0, NULL);
    LineTo(hdc, x1, y1);
    DeleteObject(pen);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = Wnd4DProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "Arrow4DReality";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "ArrowLang 4D Reality Explorer ? 1:Tesseract | 2:5-Cell | 3:16-Cell | 4:4D Hypersphere | Up/Down: W-Axis | ESC: Close",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, 920, 560, NULL, NULL, wc.hInstance, NULL);

    ArrowVec4 tess_v[16];
    for (int i = 0; i < 16; ++i)
        tess_v[i] = (ArrowVec4){ (i&1)?1.0f:-1.0f, (i&2)?1.0f:-1.0f, (i&4)?1.0f:-1.0f, (i&8)?1.0f:-1.0f };

    ArrowVec4 simp_v[5] = {
        { 1, 1, 1, -0.5f }, { 1, -1, -1, -0.5f }, { -1, 1, -1, -0.5f }, { -1, -1, 1, -0.5f }, { 0, 0, 0, 1.5f }
    };
    ArrowVec4 ortho_v[8] = {
        {1.4f,0,0,0}, {-1.4f,0,0,0}, {0,1.4f,0,0}, {0,-1.4f,0,0}, {0,0,1.4f,0}, {0,0,-1.4f,0}, {0,0,0,1.4f}, {0,0,0,-1.4f}
    };

    float t = 0.0f;
    MSG msg;
    HDC hdc = GetDC(hwnd);
    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) return 0;
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        t += 0.025f;
        RECT rc; GetClientRect(hwnd, &rc);
        int W = rc.right, H = rc.bottom;
        HDC mem = CreateCompatibleDC(hdc);
        HBITMAP bmp = CreateCompatibleBitmap(hdc, W, H);
        SelectObject(mem, bmp);

        HBRUSH bg = CreateSolidBrush(RGB(8, 12, 24));
        FillRect(mem, &rc, bg); DeleteObject(bg);

        float a_xw = t * 0.9f, a_yw = t * 0.65f, a_xz = t * 0.4f;
        float cz = cosf(a_xz), sz = sinf(a_xz);

        if (g_shape == 0) {
            int sx[16], sy[16]; float w_vals[16];
            for (int i = 0; i < 16; ++i) {
                ArrowVec4 p = tess_v[i]; p.w += g_w_offset * 0.4f;
                ArrowVec4 r = arrow_4d_rotate_xw_yw(p, a_xw, a_yw);
                w_vals[i] = r.w;
                float x3, y3, z3;
                arrow_4d_project_to_3d(r, 3.1f, &x3, &y3, &z3);
                float rx = x3 * cz - z3 * sz;
                sx[i] = W / 2 + (int)(rx * 165.0f);
                sy[i] = H / 2 - (int)(y3 * 165.0f);
            }
            for (int i = 0; i < 16; ++i) {
                for (int bit = 0; bit < 4; ++bit) {
                    int j = i ^ (1 << bit);
                    if (i < j) {
                        COLORREF col = (bit == 3) ? RGB(250, 204, 21) : ((w_vals[i] + w_vals[j] > 0) ? RGB(34, 211, 238) : RGB(168, 85, 247));
                        draw_line_2d(mem, sx[i], sy[i], sx[j], sy[j], col, (bit == 3) ? 3 : 2);
                    }
                }
            }
        } else if (g_shape == 1) {
            int sx[5], sy[5];
            for (int i = 0; i < 5; ++i) {
                ArrowVec4 p = simp_v[i]; p.w += g_w_offset * 0.4f;
                ArrowVec4 r = arrow_4d_rotate_xw_yw(p, a_xw, a_yw);
                float x3, y3, z3;
                arrow_4d_project_to_3d(r, 3.0f, &x3, &y3, &z3);
                sx[i] = W / 2 + (int)((x3 * cz - z3 * sz) * 185.0f);
                sy[i] = H / 2 - (int)(y3 * 185.0f);
            }
            for (int i = 0; i < 5; ++i)
                for (int j = i + 1; j < 5; ++j)
                    draw_line_2d(mem, sx[i], sy[i], sx[j], sy[j], (j == 4) ? RGB(244, 63, 94) : RGB(56, 189, 248), 3);
        } else if (g_shape == 2) {
            int sx[8], sy[8];
            for (int i = 0; i < 8; ++i) {
                ArrowVec4 p = ortho_v[i]; p.w += g_w_offset * 0.4f;
                ArrowVec4 r = arrow_4d_rotate_xw_yw(p, a_xw, a_yw);
                float x3, y3, z3;
                arrow_4d_project_to_3d(r, 3.0f, &x3, &y3, &z3);
                sx[i] = W / 2 + (int)((x3 * cz - z3 * sz) * 185.0f);
                sy[i] = H / 2 - (int)(y3 * 185.0f);
            }
            for (int i = 0; i < 8; ++i)
                for (int j = i + 1; j < 8; ++j)
                    if ((i ^ j) != 1)
                        draw_line_2d(mem, sx[i], sy[i], sx[j], sy[j], (i >= 6 || j >= 6) ? RGB(16, 185, 129) : RGB(168, 85, 247), 2);
        } else {
            /* 4D Hypersphere (Glome) passing through 3D space along W-axis */
            float w_now = sinf(t * 0.8f) * 1.15f + g_w_offset * 0.35f;
            float r3 = arrow_4d_hypersphere_slice_radius(1.35f, w_now);
            int rad_px = (int)(r3 * 135.0f);
            for (int ring = 0; ring < 8; ++ring) {
                float tilt = (float)ring * 0.3927f + t * 0.5f;
                int rx = (int)((float)rad_px * fabsf(cosf(tilt))) + 4;
                int ry = rad_px + 4;
                HPEN spen = CreatePen(PS_SOLID, 2, (ring % 2 == 0) ? RGB(34, 211, 238) : RGB(250, 204, 21));
                HBRUSH nbr = (HBRUSH)GetStockObject(NULL_BRUSH);
                SelectObject(mem, spen); SelectObject(mem, nbr);
                Ellipse(mem, W/2 - rx, H/2 - ry, W/2 + rx, H/2 + ry);
                Ellipse(mem, W/2 - ry, H/2 - rx, W/2 + ry, H/2 + rx);
                DeleteObject(spen);
            }
        }

        SetBkMode(mem, TRANSPARENT);
        HFONT fnt = CreateFontA(21, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, "Segoe UI");
        SelectObject(mem, fnt);
        const char* titles[4] = {
            "1: 4D TESSERACT (8-Cell Hypercube ? 16 Vertices, 32 Edges, SO(4) Rotation)",
            "2: 4D PENTACHORON (5-Cell Simplex ? 4D Pyramid Projection)",
            "3: 4D ORTHOPLEX (16-Cell Cross-Polytope ? 4D Diamond)",
            "4: 4D HYPERSPHERE (Glome) Passing Through 3D Space (Watch it grow & shrink!)"
        };
        SetTextColor(mem, RGB(250, 204, 21));
        TextOutA(mem, 25, 18, titles[g_shape], (int)strlen(titles[g_shape]));

        char info[128];
        sprintf(info, "Controls: [1-4] Switch 4D Object | [Up/Down] Shift 4th-Dimension W-Axis (W = %.2f) | [ESC] Close", g_w_offset);
        SetTextColor(mem, RGB(148, 163, 184));
        TextOutA(mem, 25, H - 38, info, (int)strlen(info));

        BitBlt(hdc, 0, 0, W, H, mem, 0, 0, SRCCOPY);
        DeleteObject(fnt); DeleteObject(bmp); DeleteDC(mem);
        Sleep(16);
    }
    ReleaseDC(hwnd, hdc);
    return 0;
}
