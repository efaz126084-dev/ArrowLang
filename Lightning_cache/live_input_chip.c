
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdint.h>

static int g_op = 0;        /* 0: ADD (+), 1: SUB (-), 2: MUL (*) */
static int g_focus = 0;     /* 0: Editing INPUT A, 1: Editing INPUT B */
static int64_t g_a = 42, g_b = 58;

static LRESULT CALLBACK LiveChipProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_LBUTTONDOWN) {
        int my = HIWORD(lp);
        g_focus = (my > 205) ? 1 : 0;
        InvalidateRect(hwnd, NULL, FALSE);
    }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_TAB || wp == VK_UP || wp == VK_DOWN) g_focus = !g_focus;
        else if (wp == VK_ADD || wp == VK_OEM_PLUS) g_op = 0;
        else if (wp == VK_SUBTRACT || wp == VK_OEM_MINUS) g_op = 1;
        else if (wp == VK_MULTIPLY || wp == 'X') g_op = 2;
        else if (wp == VK_BACK) {
            if (g_focus == 0) g_a /= 10; else g_b /= 10;
        } else if (wp == 'C') {
            g_a = 0; g_b = 0;
        } else if ((wp >= '0' && wp <= '9') || (wp >= VK_NUMPAD0 && wp <= VK_NUMPAD9)) {
            int d = (wp >= VK_NUMPAD0) ? (int)(wp - VK_NUMPAD0) : (int)(wp - '0');
            if (g_focus == 0 && g_a < 100000000LL) g_a = g_a * 10 + d;
            if (g_focus == 1 && g_b < 100000000LL) g_b = g_b * 10 + d;
        }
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

        /* Copper Wires */
        HPEN wire = CreatePen(PS_SOLID, 5, RGB(56, 189, 248));
        SelectObject(hdc, wire);
        MoveToEx(hdc, 260, 145, NULL); LineTo(hdc, 350, 180);
        MoveToEx(hdc, 260, 245, NULL); LineTo(hdc, 350, 220);
        MoveToEx(hdc, 530, 200, NULL); LineTo(hdc, 610, 200);
        DeleteObject(wire);

        /* Input Boxes (Highlighted border for active box) */
        for (int idx = 0; idx < 2; ++idx) {
            int y0 = (idx == 0) ? 115 : 215;
            HBRUSH ib = CreateSolidBrush(RGB(22, 33, 52));
            HPEN ip = CreatePen(PS_SOLID, (g_focus == idx) ? 3 : 1, (g_focus == idx) ? RGB(56, 189, 248) : RGB(71, 85, 105));
            SelectObject(hdc, ib); SelectObject(hdc, ip);
            Rectangle(hdc, 30, y0, 260, y0 + 55);
            DeleteObject(ib); DeleteObject(ip);
        }

        /* Center Silicon Chip */
        HBRUSH chip_br = CreateSolidBrush(RGB(30, 41, 59));
        HPEN chip_pen = CreatePen(PS_SOLID, 3, RGB(250, 204, 21));
        SelectObject(hdc, chip_br); SelectObject(hdc, chip_pen);
        Rectangle(hdc, 350, 130, 530, 270);
        DeleteObject(chip_br); DeleteObject(chip_pen);

        /* 8-Bit Binary LEDs */
        for (int i = 0; i < 8; ++i) {
            int bit_on = (int)((out >> (7 - i)) & 1);
            HBRUSH led = CreateSolidBrush(bit_on ? RGB(34, 197, 94) : RGB(71, 85, 105));
            SelectObject(hdc, led);
            Ellipse(hdc, 250 + i * 42, 330, 280 + i * 42, 360);
            DeleteObject(led);
        }

        SetBkMode(hdc, TRANSPARENT);
        HFONT fnt = CreateFontA(23, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, "Segoe UI");
        SelectObject(hdc, fnt);

        SetTextColor(hdc, RGB(148, 163, 184));
        TextOutA(hdc, 30, 25, "Type numbers directly! | Tab/Click: Switch Box | + / - / *: Mode | Backspace | C: Clear", 85);

        char buf[128];
        SetTextColor(hdc, (g_focus == 0) ? RGB(125, 211, 252) : RGB(148, 163, 184));
        sprintf(buf, "INPUT A: %lld%s", (long long)g_a, (g_focus == 0) ? " _" : "");
        TextOutA(hdc, 45, 130, buf, (int)strlen(buf));

        SetTextColor(hdc, (g_focus == 1) ? RGB(125, 211, 252) : RGB(148, 163, 184));
        sprintf(buf, "INPUT B: %lld%s", (long long)g_b, (g_focus == 1) ? " _" : "");
        TextOutA(hdc, 45, 230, buf, (int)strlen(buf));

        SetTextColor(hdc, RGB(250, 204, 21));
        TextOutA(hdc, 385, 165, "ARROW CHIP", 10);
        TextOutA(hdc, 395, 205, op_name, (int)strlen(op_name));

        SetTextColor(hdc, RGB(34, 197, 94));
        sprintf(buf, "OUTPUT = %lld", (long long)out);
        TextOutA(hdc, 620, 188, buf, (int)strlen(buf));

        SetTextColor(hdc, RGB(203, 213, 225));
        TextOutA(hdc, 250, 370, "8-Bit Binary LED Output (Green = 1, Gray = 0)", 45);

        DeleteObject(fnt);
        EndPaint(hwnd, &ps);
        return 0;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = LiveChipProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowLiveInputChip";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Live Input Silicon Chip Calculator",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, 860, 460, NULL, NULL, wc.hInstance, NULL);
    MSG msg;
    while (GetMessageA(&msg, NULL, 0, 0)) { TranslateMessage(&msg); DispatchMessageA(&msg); }
    return 0;
}
