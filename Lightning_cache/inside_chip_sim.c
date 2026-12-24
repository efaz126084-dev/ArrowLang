
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdint.h>
#include <math.h>

static int g_op = 0;       /* 0:ADD(+), 1:SUB(-), 2:MUL(*), 3:DIV(/), 4:XOR(^), 5:SHL(<<) */
static int g_focus = 0, g_fresh = 1;    /* 0: INPUT A, 1: INPUT B */
static int64_t g_a = 48, g_b = 12;
static float g_pulse = 0.0f;

static int64_t eval_alu(int op, int64_t a, int64_t b) {
    if (op == 0) return a + b;
    if (op == 1) return a - b;
    if (op == 2) return a * b;
    if (op == 3) return (b != 0) ? (a / b) : 0;
    if (op == 4) return a ^ b;
    return a << 1;
}

static LRESULT CALLBACK InsideChipProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY || (msg == WM_KEYDOWN && wp == VK_ESCAPE)) { PostQuitMessage(0); return 0; }
    if (msg == WM_TIMER) {
        g_pulse += 0.045f;
        if (g_pulse > 1.0f) g_pulse -= 1.0f;
        InvalidateRect(hwnd, NULL, FALSE);
        return 0;
    }
    if (msg == WM_LBUTTONDOWN) {
        int mx = LOWORD(lp), my = HIWORD(lp);
        if (mx >= 25 && mx <= 230 && my >= 115 && my <= 170) { g_focus = 0; g_fresh = 1; }
        else if (mx >= 25 && mx <= 230 && my >= 235 && my <= 290) { g_focus = 1; g_fresh = 1; }
        else if (my >= 435 && my <= 480) {
            for (int i = 0; i < 6; ++i) {
                int bx = 180 + i * 105;
                if (mx >= bx && mx <= bx + 92) g_op = i;
            }
        }
        InvalidateRect(hwnd, NULL, FALSE);
    }
    if (msg == WM_KEYDOWN) {
        if (wp == VK_TAB || wp == VK_UP || wp == VK_DOWN) { g_focus = !g_focus; g_fresh = 1; }
        else if (wp == VK_ADD || wp == VK_OEM_PLUS) g_op = 0;
        else if (wp == VK_SUBTRACT || wp == VK_OEM_MINUS) g_op = 1;
        else if (wp == VK_MULTIPLY || wp == 'X') g_op = 2;
        else if (wp == VK_DIVIDE || wp == VK_OEM_2) g_op = 3;
        else if (wp == 'R') g_op = 4;
        else if (wp == 'S') g_op = 5;
        else if (wp == VK_BACK) { if (g_focus == 0) g_a /= 10; else g_b /= 10; }
        else if (wp == 'C') { g_a = 0; g_b = 0; }
        else if ((wp >= '0' && wp <= '9') || (wp >= VK_NUMPAD0 && wp <= VK_NUMPAD9)) {
            int d = (wp >= VK_NUMPAD0) ? (int)(wp - VK_NUMPAD0) : (int)(wp - '0');
            if (g_focus == 0) { g_a = g_fresh ? d : (g_a < 10000000LL ? g_a * 10 + d : g_a); g_fresh = 0; }
            if (g_focus == 1) { g_b = g_fresh ? d : (g_b < 10000000LL ? g_b * 10 + d : g_b); g_fresh = 0; }
        }
        InvalidateRect(hwnd, NULL, FALSE);
    }

    if (msg == WM_PAINT) {
        PAINTSTRUCT ps;
        HDC hdc = BeginPaint(hwnd, &ps);
        RECT rc; GetClientRect(hwnd, &rc);

        /* Double-buffer to prevent any screen flicker */
        HDC mem = CreateCompatibleDC(hdc);
        HBITMAP bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
        SelectObject(mem, bmp);

        HBRUSH bg = CreateSolidBrush(RGB(10, 16, 28));
        FillRect(mem, &rc, bg); DeleteObject(bg);

        int64_t out = eval_alu(g_op, g_a, g_b);
        const char* op_labels[6] = { "ADD (+)", "SUB (-)", "MUL (*)", "DIV (/)", "XOR (^)", "SHL (<<)" };
        COLORREF op_cols[6] = {
            RGB(34, 197, 94), RGB(245, 158, 11), RGB(56, 189, 248),
            RGB(244, 63, 94), RGB(168, 85, 247), RGB(20, 184, 166)
        };
        COLORREF act_col = op_cols[g_op];

        /* Open Silicon Chip Transparent Glass Package */
        HBRUSH chip_bg = CreateSolidBrush(RGB(18, 28, 46));
        HPEN chip_bd = CreatePen(PS_SOLID, 3, RGB(250, 204, 21));
        SelectObject(mem, chip_bg); SelectObject(mem, chip_bd);
        RoundRect(mem, 290, 65, 690, 395, 18, 18);
        DeleteObject(chip_bg); DeleteObject(chip_bd);

        /* Input Wires from A & B into Chip Internal Bus */
        HPEN bus_pen = CreatePen(PS_SOLID, 4, RGB(51, 65, 85));
        SelectObject(mem, bus_pen);
        MoveToEx(mem, 230, 142, NULL); LineTo(mem, 330, 142); LineTo(mem, 330, 355);
        MoveToEx(mem, 230, 262, NULL); LineTo(mem, 350, 262); LineTo(mem, 350, 355);
        LineTo(mem, 350, 105);
        MoveToEx(mem, 645, 105, NULL); LineTo(mem, 645, 355);
        MoveToEx(mem, 645, 225, NULL); LineTo(mem, 745, 225);
        DeleteObject(bus_pen);

        /* Draw all 6 Internal ALU Circuit Units inside the Chip */
        SetBkMode(mem, TRANSPARENT);
        HFONT sm_fnt = CreateFontA(18, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, "Segoe UI");
        SelectObject(mem, sm_fnt);

        for (int i = 0; i < 6; ++i) {
            int col_idx = i % 2, row_idx = i / 2;
            int ux0 = 385 + col_idx * 130, uy0 = 95 + row_idx * 95;
            int ux1 = ux0 + 108, uy1 = uy0 + 68;
            int active = (i == g_op);

            /* Trace wires from bus to unit and unit to output bus */
            HPEN wpen = CreatePen(PS_SOLID, active ? 4 : 2, active ? act_col : RGB(51, 65, 85));
            SelectObject(mem, wpen);
            MoveToEx(mem, 330, uy0 + 22, NULL); LineTo(mem, ux0, uy0 + 22);
            MoveToEx(mem, 350, uy0 + 46, NULL); LineTo(mem, ux0, uy0 + 46);
            MoveToEx(mem, ux1, uy0 + 34, NULL); LineTo(mem, 645, uy0 + 34);
            DeleteObject(wpen);

            /* Unit Silicon Gate Box */
            HBRUSH ubr = CreateSolidBrush(active ? RGB(30, 58, 95) : RGB(24, 34, 52));
            HPEN upen = CreatePen(PS_SOLID, active ? 3 : 1, active ? act_col : RGB(71, 85, 105));
            SelectObject(mem, ubr); SelectObject(mem, upen);
            Rectangle(mem, ux0, uy0, ux1, uy1);
            DeleteObject(ubr); DeleteObject(upen);

            SetTextColor(mem, active ? RGB(255, 255, 255) : RGB(148, 163, 184));
            TextOutA(mem, ux0 + 14, uy0 + 10, op_labels[i], (int)strlen(op_labels[i]));
            if (active) {
                char uval[64];
                if (g_op == 3 && g_b != 0) sprintf(uval, "= %.2f", (double)g_a / (double)g_b); else sprintf(uval, "= %lld", (long long)out);
                SetTextColor(mem, act_col);
                TextOutA(mem, ux0 + 14, uy0 + 36, uval, (int)strlen(uval));
            }
        }

        /* Animated Glowing Electric Pulses travelling along active circuit path */
        int act_col_idx = g_op % 2, act_row_idx = g_op / 2;
        int target_x = 385 + act_col_idx * 130, target_y = 95 + act_row_idx * 95 + 34;
        int px1 = 230 + (int)(g_pulse * (float)(target_x - 230));
        int py1 = 142 + (int)(g_pulse * (float)(target_y - 142));
        int px2 = target_x + 108 + (int)(g_pulse * (float)(745 - (target_x + 108)));
        int py2 = target_y + (int)(g_pulse * (float)(225 - target_y));

        HBRUSH pbr = CreateSolidBrush(act_col);
        SelectObject(mem, pbr);
        Ellipse(mem, px1 - 7, py1 - 7, px1 + 7, py1 + 7);
        Ellipse(mem, px2 - 7, py2 - 7, px2 + 7, py2 + 7);
        DeleteObject(pbr);

        /* Input Boxes A & B */
        for (int idx = 0; idx < 2; ++idx) {
            int y0 = (idx == 0) ? 115 : 235;
            HBRUSH ib = CreateSolidBrush(RGB(22, 33, 52));
            HPEN ip = CreatePen(PS_SOLID, (g_focus == idx) ? 3 : 1, (g_focus == idx) ? RGB(56, 189, 248) : RGB(71, 85, 105));
            SelectObject(mem, ib); SelectObject(mem, ip);
            Rectangle(mem, 25, y0, 230, y0 + 55);
            DeleteObject(ib); DeleteObject(ip);
        }

        /* Clickable Operation Buttons at Bottom */
        for (int i = 0; i < 6; ++i) {
            int bx = 180 + i * 105, act = (i == g_op);
            HBRUSH bbr = CreateSolidBrush(act ? op_cols[i] : RGB(30, 41, 59));
            SelectObject(mem, bbr);
            RoundRect(mem, bx, 435, bx + 92, 478, 8, 8);
            DeleteObject(bbr);
            SetTextColor(mem, act ? RGB(10, 16, 28) : RGB(226, 232, 240));
            TextOutA(mem, bx + 14, 447, op_labels[i], (int)strlen(op_labels[i]));
        }

        HFONT lg_fnt = CreateFontA(23, 0, 0, 0, FW_BOLD, 0, 0, 0, DEFAULT_CHARSET, 0, 0, CLEARTYPE_QUALITY, 0, "Segoe UI");
        SelectObject(mem, lg_fnt);
        SetTextColor(mem, RGB(148, 163, 184));
        TextOutA(mem, 25, 20, "Inside ArrowLang Silicon Chip ? Type Numbers | Click Box A/B or Operation Buttons Below", 87);

        char buf[128];
        SetTextColor(mem, (g_focus == 0) ? RGB(125, 211, 252) : RGB(148, 163, 184));
        sprintf(buf, "INPUT A: %lld%s", (long long)g_a, (g_focus == 0) ? " _" : "");
        TextOutA(mem, 38, 130, buf, (int)strlen(buf));

        SetTextColor(mem, (g_focus == 1) ? RGB(125, 211, 252) : RGB(148, 163, 184));
        sprintf(buf, "INPUT B: %lld%s", (long long)g_b, (g_focus == 1) ? " _" : "");
        TextOutA(mem, 38, 250, buf, (int)strlen(buf));

        SetTextColor(mem, act_col);
        if (g_op == 3 && g_b != 0) sprintf(buf, "OUT = %.4f", (double)g_a / (double)g_b); else sprintf(buf, "OUT = %lld", (long long)out);
        TextOutA(mem, 755, 212, buf, (int)strlen(buf));

        BitBlt(hdc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
        DeleteObject(sm_fnt); DeleteObject(lg_fnt); DeleteObject(bmp); DeleteDC(mem);
        EndPaint(hwnd, &ps);
        return 0;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int main(void) {
    WNDCLASSA wc = {0}; wc.lpfnWndProc = InsideChipProc; wc.hInstance = GetModuleHandleA(NULL); wc.lpszClassName = "ArrowInsideChip";
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowExA(0, wc.lpszClassName, "ArrowLang Live Inside-The-Chip ALU Circuit Simulator",
        WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, 950, 540, NULL, NULL, wc.hInstance, NULL);
    SetTimer(hwnd, 1, 25, NULL);
    MSG msg;
    while (GetMessageA(&msg, NULL, 0, 0)) { TranslateMessage(&msg); DispatchMessageA(&msg); }
    return 0;
}
