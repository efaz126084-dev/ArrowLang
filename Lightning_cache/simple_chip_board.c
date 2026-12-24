
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdint.h>

static int g_op = 0;
static int64_t g_a = 42, g_b = 58;

static LRESULT CALLBACK SimpleChipProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_KEYDOWN) {
        if (wp == '1') g_op = 0;
        if (wp == '2') g_op = 1;
        if (wp == '3') g_op = 2;
        if (wp == VK_UP) g_a += 5;
        if (wp == VK_DOWN) g_a -= 5;
        InvalidateRect(hwnd, NULL, FALSE);
    }
    if (msg == WM_PAINT) {
        PAINTSTRUCT ps;
        HDC hdc = BeginPaint(hwnd, &ps);
        RECT rc; GetClientRect(hwnd, &rc);

        HBRUSH bg = CreateSolidBrush(RGB(12, 20, 35));
        FillRect(hdc, &rc, bg); DeleteObject(bg);

        int64_t out = (g_op == 0) ? (g_a + g_b) : ((g_op == 1) ? (g_a - g_b) : (g_a * g_b));
        const char* op_name = (g_op == 0) ? "ADD (+)" : ((g_op == 1) ? "SUB (-)" : "MUL (*)");

        /* Draw Copper Wires */
        HPEN wire = CreatePen(PS_SOLID, 5, RGB(56, 189, 248));
        SelectObject(hdc, wire);
        MoveToEx(hdc, 180, 150, NULL); LineTo(hdc, 310, 180);
        MoveToEx(hdc, 180, 250, NULL); LineTo(hdc, 310, 220);
        MoveToEx(hdc, 490, 200, NULL); LineTo(hdc, 600, 200);
        DeleteObject(wire);

        /* Draw Silicon Chip Box in Center */
        HBRUSH chip_br = CreateSolidBrush(RGB(30, 41, 59));
        HPEN chip_pen = CreatePen(PS_SOLID, 3, RGB(250, 204, 21));
        SelectObject(hdc, chip_br); SelectObject(hdc, chip_pen);
        Rectangle(hdc, 310, 130, 490, 270);
        DeleteObject(chip_br); DeleteObject(chip_pen);

        /* Draw 8 Glowing Green/Red Output LED Bulbs at Bottom */
        for (int i = 0; i < 8; ++i) {
            int bit_on = (int)((out >> (7 - i)) & 1);
            HBRUSH led = CreateSolidBrush(bit_on ? RGB(34, 197, 94) : RGB(71, 85, 105));
            SelectObject(hdc, led);
            Ellipse(hdc, 240 + i * 42, 330, 270 + i * 42, 360);
            DeleteObject(led);
        }

        /* Crisp Large Text Labels */
        SetBkMode(hdc, TRANSPARENT);
        HFONT fnt = CreateFontA(24, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, "Segoe UI");
        SelectObject(hdc, fnt);

        SetTextColor(hdc, RGB(148, 163, 184));
        TextOutA(hdc, 40, 25, "ArrowLang Silicon Chip Simulator (1: ADD | 2: SUB | 3: MUL | Up/Down: Change A)", 79);

        char buf[128];
        SetTextColor(hdc, RGB(56, 189, 248));
        sprintf(buf, "INPUT A = %lld", (long long)g_a);
        TextOutA(hdc, 40, 138, buf, (int)strlen(buf));

        sprintf(buf, "INPUT B = %lld", (long long)g_b);
        TextOutA(hdc, 40, 238, buf, (int)strlen(buf));

        SetTextColor(hdc, RGB(250, 204, 21));
        TextOutA(hdc, 345, 165, "ARROW CHIP", 10);
        TextOutA(hdc, 355, 205, op_name, (int)strlen(op_name));

        SetTextColor(hdc, RGB(34, 197, 94));
        sprintf(buf, "OUTPUT = %lld", (long long)out);
        TextOutA(hdc, 610, 188, buf, (int)strlen(buf));

        SetTextColor(hdc, RGB(203, 213, 225));
        TextOutA(hdc, 240, 370, "8-Bit Binary Output LEDs (Green = 1, Gray = 0)", 46);

        DeleteObject(fnt);
        EndPaint(hwnd, &ps);
        return 0;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = SimpleChipProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowSimpleChip";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Simple Interactive Silicon Chip",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, 820, 460, NULL, NULL, wc.hInstance, NULL);
    MSG msg;
    while (GetMessageA(&msg, NULL, 0, 0)) { TranslateMessage(&msg); DispatchMessageA(&msg); }
    return 0;
}
