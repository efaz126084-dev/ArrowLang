#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdint.h>
#include <stdbool.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

#define WIN_W 1240
#define WIN_H 740
#define TOP_H 48
#define LEFT_W 240
#define RIGHT_W 280
#define VP_X LEFT_W
#define VP_Y TOP_H
#define VP_W (WIN_W - LEFT_W - RIGHT_W)
#define VP_H (WIN_H - TOP_H)

typedef struct {
    char name[32];
    int shape; /* 0=Sphere, 1=VoxelCube, 2=LowPolyCrystal, 3=TorusRing */
    float x, y, z, scale;
    int r, g, b;
    bool has_ai, has_physics;
    float vy;
} GameObject;

#define MAX_OBJS 24
static GameObject objs[MAX_OBJS];
static int obj_count = 0, selected_idx = 0, render_style = 0, last_mx = 0;
static uint32_t vp_fb[VP_W * VP_H];
static bool is_playing = true, dragging = false;
static float cam_x = 0.0f, cam_y = 2.6f, cam_z = -8.5f, cam_yaw = 0.0f, sim_time = 0.0f;
static char status_msg[96] = "Ready | Hot-Reload Active (scene_live.cfg)";
static FILETIME last_cfg_time = {0};

static inline uint32_t pack_rgb(int r, int g, int b) {
    r = r < 0 ? 0 : (r > 255 ? 255 : r);
    g = g < 0 ? 0 : (g > 255 ? 255 : g);
    b = b < 0 ? 0 : (b > 255 ? 255 : b);
    return ((uint32_t)r << 16) | ((uint32_t)g << 8) | (uint32_t)b;
}

static void save_hot_reload_cfg(void) {
    FILE* f = fopen("packages\\spark3d\\scene_live.cfg", "w");
    if (!f) return;
    fprintf(f, "style=%d\n", render_style);
    for (int i = 0; i < obj_count; ++i) {
        fprintf(f, "obj=%s,%d,%.2f,%.2f,%.2f,%.2f,%d,%d,%d,%d,%d\n",
            objs[i].name, objs[i].shape, objs[i].x, objs[i].y, objs[i].z, objs[i].scale,
            objs[i].r, objs[i].g, objs[i].b, objs[i].has_ai ? 1 : 0, objs[i].has_physics ? 1 : 0);
    }
    fclose(f);
    WIN32_FILE_ATTRIBUTE_DATA fad;
    if (GetFileAttributesExA("packages\\spark3d\\scene_live.cfg", GetFileExInfoStandard, &fad))
        last_cfg_time = fad.ftLastWriteTime;
}

static void check_hot_reload(void) {
    WIN32_FILE_ATTRIBUTE_DATA fad;
    if (!GetFileAttributesExA("packages\\spark3d\\scene_live.cfg", GetFileExInfoStandard, &fad)) return;
    if (CompareFileTime(&fad.ftLastWriteTime, &last_cfg_time) != 0) {
        last_cfg_time = fad.ftLastWriteTime;
        FILE* f = fopen("packages\\spark3d\\scene_live.cfg", "r");
        if (!f) return;
        char line[256];
        int cnt = 0;
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "style=", 6) == 0) render_style = atoi(line + 6);
            else if (strncmp(line, "obj=", 4) == 0 && cnt < MAX_OBJS) {
                int ai = 0, ph = 0;
                if (sscanf(line + 4, "%31[^,],%d,%f,%f,%f,%f,%d,%d,%d,%d,%d",
                    objs[cnt].name, &objs[cnt].shape, &objs[cnt].x, &objs[cnt].y, &objs[cnt].z, &objs[cnt].scale,
                    &objs[cnt].r, &objs[cnt].g, &objs[cnt].b, &ai, &ph) == 11) {
                    objs[cnt].has_ai = (ai != 0);
                    objs[cnt].has_physics = (ph != 0);
                    objs[cnt].vy = 0.0f;
                    cnt++;
                }
            }
        }
        fclose(f);
        if (cnt > 0) { obj_count = cnt; if (selected_idx >= obj_count) selected_idx = obj_count - 1; }
        strcpy(status_msg, "HOT RELOADED scene_live.cfg!");
    }
}

static void export_lightning_game_code(void) {
    FILE* f = fopen("packages\\spark3d\\exported_game.lt", "w");
    if (!f) return;
    fprintf(f, "// Auto-Generated Game Script by Spark3D Editor v4.0\n");
    fprintf(f, "// Run with: lightning run packages/spark3d/exported_game.lt\n\n");
    fprintf(f, "@pure @determinism\nfunc step_physics(y: i64, vy: i64) -> i64 {\n    let ny = y + vy - 1;\n    if ny < 0 { return 0; } else { return ny; }\n}\n\n");
    fprintf(f, "func main() {\n    region exported_game_arena {\n        let total_entities = %d;\n        let render_mode = %d;\n", obj_count, render_style);
    for (int i = 0; i < obj_count; ++i) {
        fprintf(f, "        let obj_%d_x = %d;\n        let obj_%d_y = %d;\n", i, (int)(objs[i].x * 100), i, (int)(objs[i].y * 100));
    }
    fprintf(f, "        println!(total_entities);\n        println!(render_mode);\n    }\n}\n");
    fclose(f);
    strcpy(status_msg, "EXPORTED -> packages/spark3d/exported_game.lt!");
}

static void init_default_scene(void) {
    obj_count = 3; selected_idx = 0;
    strcpy(objs[0].name, "Hero Core"); objs[0].shape = 0; objs[0].x = 0.0f; objs[0].y = 0.8f; objs[0].z = 0.0f; objs[0].scale = 1.1f; objs[0].r = 60; objs[0].g = 180; objs[0].b = 255; objs[0].has_ai = false; objs[0].has_physics = true; objs[0].vy = 0.0f;
    strcpy(objs[1].name, "Ternary AI Drone"); objs[1].shape = 2; objs[1].x = 2.6f; objs[1].y = 1.2f; objs[1].z = 1.0f; objs[1].scale = 0.75f; objs[1].r = 255; objs[1].g = 90; objs[1].b = 110; objs[1].has_ai = true; objs[1].has_physics = false; objs[1].vy = 0.0f;
    strcpy(objs[2].name, "Voxel Pillar"); objs[2].shape = 1; objs[2].x = -2.5f; objs[2].y = 0.2f; objs[2].z = 1.8f; objs[2].scale = 1.1f; objs[2].r = 95; objs[2].g = 225; objs[2].b = 135; objs[2].has_ai = false; objs[2].has_physics = false; objs[2].vy = 0.0f;
    save_hot_reload_cfg();
}

static void add_new_object(int shape) {
    if (obj_count >= MAX_OBJS) return;
    const char* pfx = (shape == 1) ? "VoxelCube" : ((shape == 3) ? "TorusRing" : "Sphere");
    sprintf(objs[obj_count].name, "%s_%d", pfx, obj_count + 1);
    objs[obj_count].shape = shape;
    objs[obj_count].x = (float)((obj_count % 5) - 2) * 1.4f;
    objs[obj_count].y = 1.8f; objs[obj_count].z = 1.2f; objs[obj_count].scale = 0.85f;
    objs[obj_count].r = 245; objs[obj_count].g = 190; objs[obj_count].b = 65;
    objs[obj_count].has_ai = false; objs[obj_count].has_physics = true; objs[obj_count].vy = 0.0f;
    selected_idx = obj_count++;
    save_hot_reload_cfg();
}

static void duplicate_selected(void) {
    if (selected_idx < 0 || selected_idx >= obj_count || obj_count >= MAX_OBJS) return;
    objs[obj_count] = objs[selected_idx];
    sprintf(objs[obj_count].name, "Copy_%d", obj_count + 1);
    objs[obj_count].x += 1.2f;
    selected_idx = obj_count++;
    save_hot_reload_cfg();
}

static void delete_selected(void) {
    if (obj_count <= 1 || selected_idx < 0 || selected_idx >= obj_count) return;
    for (int i = selected_idx; i < obj_count - 1; ++i) objs[i] = objs[i + 1];
    obj_count--;
    if (selected_idx >= obj_count) selected_idx = obj_count - 1;
    save_hot_reload_cfg();
}

static float eval_obj_sdf(const GameObject* o, float px, float py, float pz) {
    float dx = px - o->x, dy = py - o->y, dz = pz - o->z, s = o->scale;
    int eff = (render_style == 2) ? 1 : ((render_style == 1 && o->shape == 0) ? 2 : o->shape);
    if (eff == 1) {
        float qx = fabsf(dx) - s, qy = fabsf(dy) - s, qz = fabsf(dz) - s;
        return sqrtf(fmaxf(qx,0)*fmaxf(qx,0) + fmaxf(qy,0)*fmaxf(qy,0) + fmaxf(qz,0)*fmaxf(qz,0)) + fminf(fmaxf(qx, fmaxf(qy, qz)), 0.0f);
    } else if (eff == 2) {
        return (fabsf(dx) + fabsf(dy) + fabsf(dz) - s * 1.45f) * 0.57735f;
    } else if (eff == 3) {
        float qx = sqrtf(dx*dx + dz*dz) - s * 0.85f;
        return sqrtf(qx*qx + dy*dy) - s * 0.30f;
    }
    return sqrtf(dx*dx + dy*dy + dz*dz) - s;
}

static float map_scene(float px, float py, float pz, int* hit_obj) {
    float d = py + 1.0f; *hit_obj = -1;
    for (int i = 0; i < obj_count; ++i) {
        float di = eval_obj_sdf(&objs[i], px, py, pz);
        if (di < d) { d = di; *hit_obj = i; }
    }
    return d;
}

static void calc_normal(float x, float y, float z, float* nx, float* ny, float* nz) {
    int m; const float e = 0.016f;
    *nx = map_scene(x+e, y, z, &m) - map_scene(x-e, y, z, &m);
    *ny = map_scene(x, y+e, z, &m) - map_scene(x, y-e, z, &m);
    *nz = map_scene(x, y, z+e, &m) - map_scene(x, y, z-e, &m);
    float len = sqrtf((*nx)*(*nx) + (*ny)*(*ny) + (*nz)*(*nz)) + 1e-6f;
    *nx /= len; *ny /= len; *nz /= len;
}

static void render_viewport(void) {
    float cy = cosf(cam_yaw), sy = sinf(cam_yaw), lx = 0.577f, ly = 0.577f, lz = -0.577f;
    for (int y = 0; y < VP_H; ++y) {
        float v = (1.0f - 2.0f * ((float)y / (float)VP_H)) * 0.62f;
        for (int x = 0; x < VP_W; ++x) {
            float u = (2.0f * ((float)x / (float)VP_W) - 1.0f) * ((float)VP_W / (float)VP_H) * 0.62f;
            float rdx = u * cy + sy, rdy = v - 0.20f, rdz = -u * sy + cy;
            float rlen = sqrtf(rdx*rdx + rdy*rdy + rdz*rdz);
            rdx /= rlen; rdy /= rlen; rdz /= rlen;
            float t = 0.0f; int hit_obj = -1; bool hit = false;
            for (int step = 0; step < 46; ++step) {
                float d = map_scene(cam_x + rdx*t, cam_y + rdy*t, cam_z + rdz*t, &hit_obj);
                if (d < 0.018f) { hit = true; break; }
                t += d; if (t > 32.0f) break;
            }
            if (!hit) {
                float sky = 1.0f - (float)y / (float)VP_H;
                vp_fb[y*VP_W + x] = (render_style == 3) ? pack_rgb((int)(95+sky*75), (int)(175+sky*75), 255) : pack_rgb((int)(25+sky*45), (int)(32+sky*65), (int)(55+sky*110));
                continue;
            }
            float hx = cam_x + rdx*t, hy = cam_y + rdy*t, hz = cam_z + rdz*t, nx, ny, nz;
            calc_normal(hx, hy, hz, &nx, &ny, &nz);
            float ndotl = fmaxf(0.0f, nx*lx + ny*ly + nz*lz);
            float br = 80.0f, bg = 90.0f, bb = 105.0f;
            if (hit_obj == -1) {
                int chk = (((int)floorf(hx) + (int)floorf(hz)) & 1);
                br = chk ? 62.0f : 86.0f; bg = chk ? 68.0f : 94.0f; bb = chk ? 78.0f : 108.0f;
            } else { br = (float)objs[hit_obj].r; bg = (float)objs[hit_obj].g; bb = (float)objs[hit_obj].b; }
            float shade = 0.25f + 0.75f * ndotl;
            if (render_style == 0) shade += powf(fmaxf(0.0f, ny*0.7f - rdz*0.5f), 16.0f) * 0.60f;
            else if (render_style == 1) shade = floorf(shade * 4.0f) / 4.0f + 0.18f;
            else if (render_style == 2 && (fabsf(hx - roundf(hx)) < 0.04f || fabsf(hz - roundf(hz)) < 0.04f)) shade *= 0.65f;
            else if (render_style == 3) {
                float rim = fabsf(nx*rdx + ny*rdy + nz*rdz);
                if (hit_obj != -1 && rim < 0.28f) { vp_fb[y*VP_W + x] = pack_rgb(15, 15, 20); continue; }
                shade = (ndotl > 0.52f) ? 1.15f : ((ndotl > 0.18f) ? 0.72f : 0.42f);
            }
            if (hit_obj == selected_idx && fabsf(nx*rdx + ny*rdy + nz*rdz) < 0.34f) { vp_fb[y*VP_W + x] = pack_rgb(255, 165, 20); continue; }
            float fog = fminf(1.0f, t / 32.0f);
            vp_fb[y*VP_W + x] = pack_rgb((int)((br*shade)*(1.0f-fog)+32.0f*fog), (int)((bg*shade)*(1.0f-fog)+38.0f*fog), (int)((bb*shade)*(1.0f-fog)+52.0f*fog));
        }
    }
}

static void draw_rect(HDC hdc, int x, int y, int w, int h, COLORREF col) {
    HBRUSH br = CreateSolidBrush(col); RECT rc = { x, y, x + w, y + h }; FillRect(hdc, &rc, br); DeleteObject(br);
}
static void draw_btn(HDC hdc, int x, int y, int w, int h, const char* lbl, COLORREF bg) {
    draw_rect(hdc, x, y, w, h, bg);
    SetBkMode(hdc, TRANSPARENT); SetTextColor(hdc, RGB(245, 245, 250));
    RECT rc = { x, y, x + w, y + h }; DrawTextA(hdc, lbl, -1, &rc, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
}

static void draw_editor_ui(HDC hdc) {
    COLORREF def_b = RGB(62, 62, 66), act_b = RGB(58, 121, 187), grn_b = RGB(46, 139, 87);
    draw_rect(hdc, 0, 0, WIN_W, TOP_H, RGB(34, 34, 37));
    draw_btn(hdc, 10, 10, 82, 28, "+ Cube", def_b);
    draw_btn(hdc, 98, 10, 82, 28, "+ Sphere", def_b);
    draw_btn(hdc, 186, 10, 82, 28, "+ Torus", def_b);
    draw_btn(hdc, 350, 10, 76, 28, is_playing ? "PAUSE" : "PLAY", is_playing ? act_b : def_b);
    draw_btn(hdc, 432, 10, 118, 28, "Export .lt Game", grn_b);
    draw_btn(hdc, 556, 10, 84, 28, "Reset", def_b);
    draw_btn(hdc, 780, 10, 96, 28, "AAA PBR", render_style == 0 ? act_b : def_b);
    draw_btn(hdc, 882, 10, 96, 28, "Low-Poly", render_style == 1 ? act_b : def_b);
    draw_btn(hdc, 984, 10, 96, 28, "Voxel", render_style == 2 ? act_b : def_b);
    draw_btn(hdc, 1086, 10, 116, 28, "Anime Toon", render_style == 3 ? act_b : def_b);

    draw_rect(hdc, 0, TOP_H, LEFT_W, VP_H, RGB(42, 42, 45));
    SetBkMode(hdc, TRANSPARENT); SetTextColor(hdc, RGB(190, 195, 205));
    TextOutA(hdc, 14, TOP_H + 10, "HIERARCHY (SCENE)", 17);
    for (int i = 0; i < obj_count; ++i) {
        int iy = TOP_H + 36 + i * 28;
        draw_rect(hdc, 8, iy, LEFT_W - 16, 24, (i == selected_idx) ? act_b : RGB(50, 50, 54));
        SetTextColor(hdc, RGB(240, 240, 245));
        TextOutA(hdc, 16, iy + 4, objs[i].name, (int)strlen(objs[i].name));
    }

    int rx = WIN_W - RIGHT_W;
    draw_rect(hdc, rx, TOP_H, RIGHT_W, VP_H, RGB(42, 42, 45));
    SetTextColor(hdc, RGB(190, 195, 205)); TextOutA(hdc, rx + 14, TOP_H + 10, "INSPECTOR", 9);
    if (selected_idx >= 0 && selected_idx < obj_count) {
        GameObject* o = &objs[selected_idx]; char buf[64];
        SetTextColor(hdc, RGB(255, 210, 110)); TextOutA(hdc, rx + 14, TOP_H + 36, o->name, (int)strlen(o->name));
        draw_btn(hdc, rx + 14, TOP_H + 62, 116, 25, "Duplicate", def_b);
        draw_btn(hdc, rx + 138, TOP_H + 62, 116, 25, "Delete", RGB(165, 55, 65));

        SetTextColor(hdc, RGB(220, 225, 230));
        sprintf(buf, "Pos X: %.2f", o->x); TextOutA(hdc, rx + 14, TOP_H + 102, buf, (int)strlen(buf));
        draw_btn(hdc, rx + 158, TOP_H + 98, 44, 24, "-X", def_b); draw_btn(hdc, rx + 208, TOP_H + 98, 44, 24, "+X", def_b);
        sprintf(buf, "Pos Y: %.2f", o->y); TextOutA(hdc, rx + 14, TOP_H + 134, buf, (int)strlen(buf));
        draw_btn(hdc, rx + 158, TOP_H + 130, 44, 24, "-Y", def_b); draw_btn(hdc, rx + 208, TOP_H + 130, 44, 24, "+Y", def_b);
        sprintf(buf, "Pos Z: %.2f", o->z); TextOutA(hdc, rx + 14, TOP_H + 166, buf, (int)strlen(buf));
        draw_btn(hdc, rx + 158, TOP_H + 162, 44, 24, "-Z", def_b); draw_btn(hdc, rx + 208, TOP_H + 162, 44, 24, "+Z", def_b);
        sprintf(buf, "Scale: %.2f", o->scale); TextOutA(hdc, rx + 14, TOP_H + 198, buf, (int)strlen(buf));
        draw_btn(hdc, rx + 158, TOP_H + 194, 44, 24, "-", def_b); draw_btn(hdc, rx + 208, TOP_H + 194, 44, 24, "+", def_b);

        TextOutA(hdc, rx + 14, TOP_H + 236, "Material Colors:", 16);
        draw_btn(hdc, rx + 14, TOP_H + 260, 74, 26, "CyberBlue", def_b);
        draw_btn(hdc, rx + 96, TOP_H + 260, 74, 26, "Crimson", def_b);
        draw_btn(hdc, rx + 178, TOP_H + 260, 74, 26, "Emerald", def_b);

        TextOutA(hdc, rx + 14, TOP_H + 302, "Components:", 11);
        draw_btn(hdc, rx + 14, TOP_H + 326, 116, 28, "Gravity Physics", o->has_physics ? act_b : def_b);
        draw_btn(hdc, rx + 138, TOP_H + 326, 116, 28, "Ternary AI", o->has_ai ? act_b : def_b);

        SetTextColor(hdc, RGB(140, 235, 175));
        TextOutA(hdc, rx + 14, TOP_H + 375, status_msg, (int)strlen(status_msg));
        SetTextColor(hdc, RGB(180, 185, 195));
        TextOutA(hdc, rx + 14, TOP_H + 405, "Drag: Orbit | Wheel: Zoom", 25);
        TextOutA(hdc, rx + 14, TOP_H + 425, "WASD: Move | 1-4: Style", 23);
    }
}

static bool hit_rc(int mx, int my, int x, int y, int w, int h) { return mx >= x && mx <= x+w && my >= y && my <= y+h; }

static LRESULT CALLBACK WndProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    if (msg == WM_DESTROY) { PostQuitMessage(0); return 0; }
    if (msg == WM_MOUSEWHEEL) {
        int delta = GET_WHEEL_DELTA_WPARAM(wp);
        cam_z += (delta > 0 ? 0.65f : -0.65f) * cosf(cam_yaw);
        cam_x += (delta > 0 ? 0.65f : -0.65f) * sinf(cam_yaw);
    } else if (msg == WM_LBUTTONDOWN) {
        int mx = LOWORD(lp), my = HIWORD(lp), rx = WIN_W - RIGHT_W;
        if (hit_rc(mx, my, 10, 10, 82, 28)) add_new_object(1);
        else if (hit_rc(mx, my, 98, 10, 82, 28)) add_new_object(0);
        else if (hit_rc(mx, my, 186, 10, 82, 28)) add_new_object(3);
        else if (hit_rc(mx, my, 350, 10, 76, 28)) is_playing = !is_playing;
        else if (hit_rc(mx, my, 432, 10, 118, 28)) export_lightning_game_code();
        else if (hit_rc(mx, my, 556, 10, 84, 28)) init_default_scene();
        else if (hit_rc(mx, my, 780, 10, 96, 28)) { render_style = 0; save_hot_reload_cfg(); }
        else if (hit_rc(mx, my, 882, 10, 96, 28)) { render_style = 1; save_hot_reload_cfg(); }
        else if (hit_rc(mx, my, 984, 10, 96, 28)) { render_style = 2; save_hot_reload_cfg(); }
        else if (hit_rc(mx, my, 1086, 10, 116, 28)) { render_style = 3; save_hot_reload_cfg(); }
        else if (mx < LEFT_W && my > TOP_H) { int idx = (my - (TOP_H + 36)) / 28; if (idx >= 0 && idx < obj_count) selected_idx = idx; }
        else if (mx > rx && my > TOP_H && selected_idx >= 0 && selected_idx < obj_count) {
            GameObject* o = &objs[selected_idx];
            if (hit_rc(mx, my, rx + 14, TOP_H + 62, 116, 25)) duplicate_selected();
            else if (hit_rc(mx, my, rx + 138, TOP_H + 62, 116, 25)) delete_selected();
            else if (hit_rc(mx, my, rx + 158, TOP_H + 98, 44, 24)) { o->x -= 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 208, TOP_H + 98, 44, 24)) { o->x += 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 158, TOP_H + 130, 44, 24)) { o->y -= 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 208, TOP_H + 130, 44, 24)) { o->y += 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 158, TOP_H + 162, 44, 24)) { o->z -= 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 208, TOP_H + 162, 44, 24)) { o->z += 0.4f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 158, TOP_H + 194, 44, 24)) { o->scale = fmaxf(0.3f, o->scale - 0.15f); save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 208, TOP_H + 194, 44, 24)) { o->scale += 0.15f; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 14, TOP_H + 260, 74, 26)) { o->r = 60; o->g = 180; o->b = 255; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 96, TOP_H + 260, 74, 26)) { o->r = 255; o->g = 85; o->b = 105; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 178, TOP_H + 260, 74, 26)) { o->r = 85; o->g = 225; o->b = 135; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 14, TOP_H + 326, 116, 28)) { o->has_physics = !o->has_physics; save_hot_reload_cfg(); }
            else if (hit_rc(mx, my, rx + 138, TOP_H + 326, 116, 28)) { o->has_ai = !o->has_ai; save_hot_reload_cfg(); }
        } else if (mx >= VP_X && mx <= VP_X + VP_W && my >= VP_Y) { dragging = true; last_mx = mx; }
    } else if (msg == WM_LBUTTONUP) dragging = false;
    else if (msg == WM_MOUSEMOVE && dragging) { int mx = LOWORD(lp); cam_yaw += (float)(mx - last_mx) * 0.008f; last_mx = mx; }
    else if (msg == WM_KEYDOWN) {
        if (wp == '1') render_style = 0; else if (wp == '2') render_style = 1;
        else if (wp == '3') render_style = 2; else if (wp == '4') render_style = 3;
        else if (wp == 'W') { cam_z += cosf(cam_yaw)*0.45f; cam_x += sinf(cam_yaw)*0.45f; }
        else if (wp == 'S') { cam_z -= cosf(cam_yaw)*0.45f; cam_x -= sinf(cam_yaw)*0.45f; }
        else if (wp == 'A') cam_yaw -= 0.10f; else if (wp == 'D') cam_yaw += 0.10f;
    }
    return DefWindowProcA(hwnd, msg, wp, lp);
}

int WINAPI WinMain(HINSTANCE hInst, HINSTANCE hPrev, LPSTR cmd, int show) {
    init_default_scene();
    WNDCLASSA wc = {0}; wc.lpfnWndProc = WndProc; wc.hInstance = hInst; wc.lpszClassName = "Spark3DProEditor"; wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    RegisterClassA(&wc);
    HWND hwnd = CreateWindowA("Spark3DProEditor", "Spark3D Engine Editor v4.0 Pro ? Double-Buffered | Hot-Reload | .lt Game Exporter", WS_OVERLAPPEDWINDOW | WS_VISIBLE, CW_USEDEFAULT, CW_USEDEFAULT, WIN_W + 16, WIN_H + 39, NULL, NULL, hInst, NULL);
    BITMAPINFO bmi = {0}; bmi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER); bmi.bmiHeader.biWidth = VP_W; bmi.bmiHeader.biHeight = -VP_H; bmi.bmiHeader.biPlanes = 1; bmi.bmiHeader.biBitCount = 32; bmi.bmiHeader.biCompression = BI_RGB;
    HDC hdc = GetDC(hwnd);
    HDC mem_dc = CreateCompatibleDC(hdc);
    HBITMAP mem_bmp = CreateCompatibleBitmap(hdc, WIN_W, WIN_H);
    SelectObject(mem_dc, mem_bmp);
    MSG msg; int tick_chk = 0;
    while (1) {
        while (PeekMessageA(&msg, NULL, 0, 0, PM_REMOVE)) { if (msg.message == WM_QUIT) return 0; TranslateMessage(&msg); DispatchMessageA(&msg); }
        if (++tick_chk >= 20) { tick_chk = 0; check_hot_reload(); }
        if (is_playing) {
            sim_time += 0.04f;
            for (int i = 0; i < obj_count; ++i) {
                if (objs[i].has_ai) { objs[i].x = cosf(sim_time * 1.5f) * 2.8f; objs[i].z = sinf(sim_time * 1.5f) * 2.8f; }
                if (objs[i].has_physics) {
                    objs[i].vy -= 0.015f; objs[i].y += objs[i].vy;
                    float fl = -1.0f + objs[i].scale;
                    if (objs[i].y < fl) { objs[i].y = fl; objs[i].vy = 0.24f; }
                }
            }
        }
        render_viewport();
        draw_editor_ui(mem_dc);
        StretchDIBits(mem_dc, VP_X, VP_Y, VP_W, VP_H, 0, 0, VP_W, VP_H, vp_fb, &bmi, DIB_RGB_COLORS, SRCCOPY);
        BitBlt(hdc, 0, 0, WIN_W, WIN_H, mem_dc, 0, 0, SRCCOPY);
        Sleep(12);
    }
    return 0;
}
