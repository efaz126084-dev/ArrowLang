
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdlib.h>
#include <stdint.h>
#include <math.h>
#include "../src/arrow_3d_runtime.h"

static LRESULT CALLBACK ChipWndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

static void draw_rect(uint32_t* fb, int W, int H, int x0, int y0, int x1, int y1, uint32_t col) {
    if (x0 < 0) x0 = 0; if (y0 < 0) y0 = 0;
    if (x1 > W) x1 = W; if (y1 > H) y1 = H;
    for (int y = y0; y < y1; ++y)
        for (int x = x0; x < x1; ++x)
            fb[y * W + x] = col;
}

int main(void) {
    const int W = 800, H = 450;
    WNDCLASSA wc = {0}; wc.lpfnWndProc = ChipWndProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowVisualChip";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName,
        "ArrowLang Visual Silicon Chip & Logic Waveform Simulator ? Press 1:ADD | 2:SUB | 3:XOR | 4:SHIFT | ESC: Close",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, W + 16, H + 39, NULL, NULL, wc.hInstance, NULL);
    uint32_t* fb = (uint32_t*)malloc((size_t)W * (size_t)H * sizeof(uint32_t));
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = W; bmi.bmiHeader.biHeight = -H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);

    int opcode = 0;
    int64_t a = 42, b = 58;
    float t = 0.0f;
    MSG msg;

    while (IsWindow(hwnd)) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) {
            if (msg.message == WM_QUIT) { free(fb); return 0; }
            TranslateMessage(&msg); DispatchMessageA(&msg);
        }
        if (GetAsyncKeyState('1') & 0x8000) opcode = 0;
        if (GetAsyncKeyState('2') & 0x8000) opcode = 1;
        if (GetAsyncKeyState('3') & 0x8000) opcode = 2;
        if (GetAsyncKeyState('4') & 0x8000) opcode = 3;
        t += 0.06f;

        /* Execute exact ArrowLang `riscv_alu_core` hardware logic */
        int64_t result = (opcode == 0) ? (a + b) : ((opcode == 1) ? (a - b) : ((opcode == 2) ? (a ^ b) : (a << 1)));

        /* Dark PCB Motherboard Background with Circuit Grid */
        for (int y = 0; y < H; ++y) {
            for (int x = 0; x < W; ++x) {
                int grid = ((x % 25 == 0) || (y % 25 == 0));
                fb[y * W + x] = grid ? 0x0D1B2A : 0x060D16;
            }
        }

        /* Left Side: Visual Silicon Chip Package + Gold Pins + Glowing Copper Traces */
        int cx = 210, cy = 225;
        uint32_t op_cols[4] = { 0x22D3EE, 0xF59E0B, 0xA855F7, 0x10B981 };
        uint32_t active_col = op_cols[opcode];

        /* Animated Electric Pulses flowing into Left Pins & out of Right Pins */
        int pulse_x = (int)(fmodf(t * 45.0f, 110.0f));
        for (int p = 0; p < 8; ++p) {
            int py = cy - 70 + p * 20;
            /* Input traces (Left) */
            draw_rect(fb, W, H, 20, py - 2, cx - 85, py + 2, 0x1E3A5F);
            draw_rect(fb, W, H, 20 + pulse_x, py - 3, 34 + pulse_x, py + 3, 0x38BDF8);
            /* Gold Chip Pins */
            draw_rect(fb, W, H, cx - 96, py - 4, cx - 80, py + 4, 0xFBBF24);
            draw_rect(fb, W, H, cx + 80, py - 4, cx + 96, py + 4, 0xFBBF24);
            /* Output traces (Right) */
            draw_rect(fb, W, H, cx + 96, py - 2, 395, py + 2, 0x1E3A5F);
            int bit_high = (int)((result >> p) & 1);
            if (bit_high) draw_rect(fb, W, H, cx + 96 + pulse_x, py - 3, cx + 112 + pulse_x, py + 3, active_col);
        }

        /* Silicon Chip Black Ceramic Body & Glowing Internal Die Core */
        draw_rect(fb, W, H, cx - 80, cy - 85, cx + 80, cy + 85, 0x111827);
        draw_rect(fb, W, H, cx - 76, cy - 81, cx + 76, cy + 81, 0x1E293B);
        int glow = (int)(180.0f + 70.0f * sinf(t * 3.0f));
        draw_rect(fb, W, H, cx - 44, cy - 44, cx + 44, cy + 44, active_col);
        draw_rect(fb, W, H, cx - 34, cy - 34, cx + 34, cy + 34, 0x090F1A);
        /* Internal ALU Core Heartbeat */
        int core_sz = 14 + (int)(6.0f * sinf(t * 4.0f));
        draw_rect(fb, W, H, cx - core_sz, cy - core_sz, cx + core_sz, cy + core_sz, active_col);

        /* Right Side: Real-Time Oscilloscope Digital Logic Waveforms (CLK, IN_A, IN_B, ALU_OUT) */
        draw_rect(fb, W, H, 415, 30, 775, 420, 0x0A121E);
        int64_t signals[4] = { 0x55555555LL, a, b, result };
        uint32_t sig_cols[4] = { 0x94A3B8, 0x38BDF8, 0xFBBF24, active_col };
        int shift_bit = (int)(t * 3.0f);

        for (int s = 0; s < 4; ++s) {
            int base_y = 95 + s * 88;
            draw_rect(fb, W, H, 425, base_y + 18, 765, base_y + 19, 0x1E293B);
            int prev_high = 0;
            for (int bx = 0; bx < 16; ++bx) {
                int bit = (int)((signals[s] >> ((bx + shift_bit) & 15)) & 1);
                int x_start = 430 + bx * 20;
                int y_lvl = bit ? (base_y - 24) : (base_y + 10);
                draw_rect(fb, W, H, x_start, y_lvl, x_start + 20, y_lvl + 3, sig_cols[s]);
                if (bx > 0 && bit != prev_high) {
                    draw_rect(fb, W, H, x_start, base_y - 24, x_start + 3, base_y + 13, sig_cols[s]);
                }
                prev_high = bit;
            }
        }

        StretchDIBits(hdc, 0, 0, W, H, 0, 0, W, H, fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        Sleep(16);
    }
    ReleaseDC(hwnd, hdc); free(fb); return 0;
}
