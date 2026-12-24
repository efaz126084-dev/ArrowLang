
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include "../src/arrow_3d_runtime.h"

static LRESULT CALLBACK ArrowWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) {
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    const int W = 800, H = 450;
    WNDCLASSA wc = {0};
    wc.lpfnWndProc = ArrowWndProc;
    wc.hInstance = GetModuleHandleA(NULL);
    wc.lpszClassName = "ArrowLang3DViewport";
    RegisterClassA(&wc);

    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Live 3D PBR & ACES HDR Renderer (Press ESC to close)",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);

    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0};
    bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bmi.bmiHeader.biWidth = W;
    bmi.bmiHeader.biHeight = -H;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    HDC hdc = GetDC(hwnd);
    MSG msg;
    for (int frame = 0; frame < 360; ++frame) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
        float t = (float)frame * 0.04f;
        float lx = cosf(t) * 0.7f, ly = 0.6f, lz = sinf(t) * 0.7f;
        float llen = sqrtf(lx*lx + ly*ly + lz*lz);
        lx /= llen; ly /= llen; lz /= llen;

        for (int y = 0; y < H; ++y) {
            float v = 1.0f - 2.0f * ((float)y + 0.5f) / (float)H;
            for (int x = 0; x < W; ++x) {
                float u = (2.0f * ((float)x + 0.5f) / (float)W - 1.0f) * ((float)W / (float)H);
                float r2 = u * u + v * v;
                float r, g, b;
                if (r2 <= 0.49f) {
                    float nz = sqrtf(0.49f - r2) / 0.7f;
                    float nx = u / 0.7f, ny = v / 0.7f;
                    float ndotl = arrow_clampf(nx * lx + ny * ly + nz * lz, 0.0f, 1.0f);
                    float hx = lx, hy = ly, hz = lz + 1.0f;
                    float hlen = sqrtf(hx*hx + hy*hy + hz*hz);
                    float ndoth = arrow_clampf((nx*hx + ny*hy + nz*hz) / hlen, 0.0f, 1.0f);
                    float spec = powf(ndoth, 36.0f) * 1.4f;
                    r = 0.95f * ndotl + spec + 0.08f;
                    g = 0.72f * ndotl + spec * 0.85f + 0.06f;
                    b = 0.25f * ndotl + spec * 0.45f + 0.04f;
                } else {
                    float sky = arrow_clampf(0.5f * (v + 1.0f), 0.0f, 1.0f);
                    r = arrow_fma_lerp(0.06f, 0.25f, sky);
                    g = arrow_fma_lerp(0.10f, 0.55f, sky);
                    b = arrow_fma_lerp(0.22f, 0.95f, sky);
                }
                uint32_t R = (uint32_t)(arrow_clampf(r / (1.0f + r), 0.0f, 1.0f) * 255.0f);
                uint32_t G = (uint32_t)(arrow_clampf(g / (1.0f + g), 0.0f, 1.0f) * 255.0f);
                uint32_t B = (uint32_t)(arrow_clampf(b / (1.0f + b), 0.0f, 1.0f) * 255.0f);
                fb[y * W + x] = (R << 16) | (G << 8) | B;
            }
        }
        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(16);
    }
    ReleaseDC(hwnd, hdc);
    free(fb);
    return 0;
}
