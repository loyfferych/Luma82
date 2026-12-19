#include <windows.h>
#include <windowsx.h>
#include <commdlg.h>
#include <shellapi.h>
#include <dwmapi.h>
#include <algorithm>
using std::max;
using std::min;
#include <gdiplus.h>
#include <string>
#include <vector>
#include <deque>
#include <map>
#include <cmath>
#include <algorithm>
#include <memory>
#include <cstdio>
using namespace Gdiplus;
using namespace std;
struct Event {
    int type, x, y;
    ULONGLONG ms;
};
static deque<Event> events;
static HWND window;
static NOTIFYICONDATAW tray = {sizeof(tray)};
static UINT restart;
static HANDLE shortTimer;
static ULONGLONG monotonic_ms() {
    LARGE_INTEGER now, hz;
    QueryPerformanceCounter(&now);
    QueryPerformanceFrequency(&hz);
    return now.QuadPart / hz.QuadPart * 1000 + now.QuadPart % hz.QuadPart * 1000 / hz.QuadPart;
}
static bool hasTray, checking;
static int tries;
static bool ru = true, visible, raw_on = false, global_stats = false;
static int W = 1160, H = 790;
static float scale = 1, ox = 0, oy = 0;
static ULONG_PTR token;
static HDC dc;
static HBITMAP buffer;
static HGDIOBJ original;
static unique_ptr<Bitmap> surface;
static unique_ptr<Graphics> g;
static map<int, unique_ptr<Font>> fonts;
static HHOOK hook;
static int locks[4] = {};
static UINT trayMsg = WM_APP + 10;
static HANDLE lastRaw = nullptr;
static bool correct = false;
static DWORD lastRawCheck;
static void emit(int t, int x = 0, int y = 0) {
    if (t == 1 && !events.empty() && events.back().type == 1)
        events.pop_back();
    events.push_back({t, x, y, monotonic_ms()});
}
static void freebuf() {
    g.reset();
    surface.reset();
    if (dc) {
        SelectObject(dc, original);
        DeleteObject(buffer);
        DeleteDC(dc);
        dc = nullptr;
    }
}
static void allocbuf() {
    freebuf();
    HDC screen = GetDC(nullptr);
    dc = CreateCompatibleDC(screen);
    BITMAPINFO bi = {};
    bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth = W;
    bi.bmiHeader.biHeight = -H;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    void *bits = nullptr;
    buffer = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
    original = SelectObject(dc, buffer);
    ReleaseDC(nullptr, screen);
    surface = make_unique<Bitmap>(W, H, W * 4, PixelFormat32bppPARGB, (BYTE *)bits);
    g = make_unique<Graphics>(surface.get());
    g->SetSmoothingMode(SmoothingModeAntiAlias);
    g->SetTextRenderingHint(TextRenderingHintClearTypeGridFit);
    g->TranslateTransform(ox, oy);
    g->ScaleTransform(scale, scale);
}
static wstring wide(const char *x, int n) {
    int l = MultiByteToWideChar(CP_UTF8, 0, x, n, nullptr, 0);
    wstring w(l, 0);
    if (l)
        MultiByteToWideChar(CP_UTF8, 0, x, n, w.data(), l);
    return w;
}
static Color color(unsigned c) { return Color(0xff000000 | c); }
extern "C" void start_frame(unsigned c) {
    if (!g)
        allocbuf();
    g->Clear(color(c));
}
extern "C" void box(float x, float y, float w, float h, float r, unsigned c) {
    if (w <= 0 || h <= 0)
        return;
    SolidBrush b(color(c));
    float d = min(min(w, h), r * 2);
    if (d < 1) {
        g->FillRectangle(&b, x, y, w, h);
        return;
    }
    if (d == w && d == h) {
        g->FillEllipse(&b, x, y, w, h);
        return;
    }
    GraphicsPath p;
    p.AddArc(x, y, d, d, 180.f, 90.f);
    p.AddArc(x + w - d, y, d, d, 270.f, 90.f);
    p.AddArc(x + w - d, y + h - d, d, d, 0.f, 90.f);
    p.AddArc(x, y + h - d, d, d, 90.f, 90.f);
    p.CloseFigure();
    g->FillPath(&b, &p);
}
extern "C" void line(float x, float y, float u, float v, float width, unsigned c) {
    Pen p(color(c), width);
    p.SetLineCap(LineCapRound, LineCapRound, DashCapRound);
    g->DrawLine(&p, x, y, u, v);
}
extern "C" void label(float x, float y, float w, float h, int size, int style, unsigned c, const char *text,
                      int n) {
    if (!n || w <= 0)
        return;
    int face = style >> 2;
    auto &f = fonts[face * 200 + size];
    if (!f)
        f = make_unique<Font>(face == 1   ? L"Segoe UI Semibold"
                              : face == 2 ? L"Consolas"
                              : face == 3 ? L"Segoe MDL2 Assets"
                                          : L"Segoe UI",
                              (float)size, FontStyleRegular, UnitPixel);
    StringFormat fmt(StringFormat::GenericTypographic());
    fmt.SetAlignment(static_cast<StringAlignment>(style & 3));
    fmt.SetLineAlignment(StringAlignmentCenter);
    fmt.SetFormatFlags(StringFormatFlagsNoWrap | StringFormatFlagsNoClip);
    fmt.SetTrimming(StringTrimmingEllipsisCharacter);
    SolidBrush pen(color(c));
    auto s = wide(text, n);
    g->DrawString(s.data(), (int)s.size(), f.get(), RectF(x, y, w, h), &fmt, &pen);
}
extern "C" void present() {
    g->Flush(FlushIntentionSync);
    if (visible) {
        auto h = GetDC(window);
        BitBlt(h, 0, 0, W, H, dc, 0, 0, SRCCOPY);
        ReleaseDC(window, h);
    }
}
extern "C" void snapshot(const wchar_t *path) {
    g->Flush(FlushIntentionSync);
    CLSID png = {0x557cf406, 0x1a04, 0x11d3, {0x9a, 0x73, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e}};
    surface->Save(path, &png, nullptr);
}
static void show(bool on) {
    visible = on;
    ShowWindow(window, on ? SW_RESTORE : SW_HIDE);
    if (on) {
        if (!IsWindowVisible(window))
            ShowWindow(window, SW_SHOW);
        SetForegroundWindow(window);
        emit(4, 1);
    } else {
        freebuf();
        emit(4, 0);
    }
}
static void add_tray() {
    tray.hWnd = window;
    tray.uID = 1;
    tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    tray.uCallbackMessage = trayMsg;
    tray.hIcon = LoadIconW(GetModuleHandleW(nullptr), MAKEINTRESOURCEW(1));
    wcscpy_s(tray.szTip, L"Luma 82   /   AJAZZ AK820");
    hasTray = Shell_NotifyIconW(NIM_ADD, &tray) != FALSE || Shell_NotifyIconW(NIM_MODIFY, &tray) != FALSE;
    if (hasTray) {
        tries = 0;
        KillTimer(window, 1);
    } else if (++tries <= 3) {
        SetTimer(window, 1, 1000 * tries, nullptr);
    } else {
        KillTimer(window, 1);
        if (!visible && !checking)
            show(true);
    }
    emit(5);
}
static void menu() {
    HMENU m = CreatePopupMenu();
    AppendMenuW(m, MF_STRING, 1, ru ? L"Открыть Luma 82" : L"Open Luma 82");
    AppendMenuW(m, MF_STRING, 2, ru ? L"Музыка · вкл / выкл" : L"Toggle music");
    AppendMenuW(m, MF_STRING, 3, ru ? L"Следующий профиль" : L"Next profile");
    AppendMenuW(m, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(m, MF_STRING, 4, ru ? L"Выйти" : L"Quit");
    POINT p;
    GetCursorPos(&p);
    SetForegroundWindow(window);
    int cmd = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, window, nullptr);
    DestroyMenu(m);
    PostMessageW(window, WM_NULL, 0, 0);
    if (cmd == 1)
        show(true);
    else if (cmd)
        emit(cmd == 4 ? 9 : 10, cmd);
}
extern "C" int raw_mode(int mode) {
    RAWINPUTDEVICE d = {1, 6,
                        (DWORD)(mode == 0   ? RIDEV_REMOVE
                                : mode == 2 ? RIDEV_INPUTSINK
                                            : 0),
                        mode ? window : nullptr};
    if (!RegisterRawInputDevices(&d, 1, sizeof(d)))
        return 0;
    raw_on = mode != 0;
    global_stats = mode == 2;
    lastRaw = nullptr;
    return 1;
}
static void raw_msg(LPARAM l) {
    RAWINPUT r = {};
    UINT n = sizeof(r);
    if (!raw_on || (!global_stats && window != GetForegroundWindow()) ||
        GetRawInputData((HRAWINPUT)l, RID_INPUT, &r, &n, sizeof(RAWINPUTHEADER)) == (UINT)-1 ||
        r.header.dwType != RIM_TYPEKEYBOARD)
        return;
    if (!r.header.hDevice)
        return;
    if (lastRaw != r.header.hDevice || GetTickCount() - lastRawCheck > 5000) {
        lastRaw = r.header.hDevice;
        lastRawCheck = GetTickCount();
        wchar_t name[512] = {};
        n = 511;
        correct = GetRawInputDeviceInfoW(lastRaw, RIDI_DEVICENAME, name, &n) != (UINT)-1 &&
                  (wcsstr(_wcsupr(name), L"VID_1A2C&PID_9605") != nullptr);
    }
    if (!correct)
        return;
    auto k = r.data.keyboard;
    if (k.MakeCode > 127 || k.MakeCode == 0)
        return;
    emit(window == GetForegroundWindow() ? 6 : 12, (int)k.MakeCode + ((k.Flags & RI_KEY_E0) ? 128 : 0),
         (k.Flags & RI_KEY_BREAK) ? 0 : 1);
}
// Only consume Windows and audio-control keys explicitly assigned by the user.
static LRESULT CALLBACK media_hook(int code, WPARAM wp, LPARAM lp) {
    if (code == HC_ACTION) {
        auto k = (KBDLLHOOKSTRUCT *)lp;
        if (!(k->flags & LLKHF_INJECTED)) {
            int vk = k->vkCode;
            if (locks[0] && (vk == VK_LWIN || vk == VK_RWIN))
                return 1;
            if (vk >= VK_VOLUME_MUTE && vk <= VK_VOLUME_UP && locks[vk - VK_VOLUME_MUTE + 1]) {
                if (!(k->flags & LLKHF_UP))
                    PostMessageW(window, WM_APP + 5, locks[vk - VK_VOLUME_MUTE + 1], 0);
                return 1;
            }
        }
    }
    return CallNextHookEx(hook, code, wp, lp);
}
extern "C" int media(int win, int mute, int down, int up) {
    locks[0] = win;
    locks[1] = mute;
    locks[2] = down;
    locks[3] = up;
    if (win || mute || down || up) {
        if (!hook)
            hook = SetWindowsHookExW(WH_KEYBOARD_LL, media_hook, GetModuleHandleW(nullptr), 0);
        return hook != nullptr;
    }
    if (hook) {
        UnhookWindowsHookEx(hook);
        hook = nullptr;
    }
    return 1;
}
static LRESULT CALLBACK proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if (m == restart && restart) {
        add_tray();
        return 0;
    }
    if (m == trayMsg) {
        if (l == WM_LBUTTONUP)
            show(true);
        else if (l == WM_RBUTTONUP)
            menu();
        return 0;
    }
    switch (m) {
    case WM_TIMER:
        if (w == 1) {
            KillTimer(window, 1);
            add_tray();
        }
        return 0;
    case WM_APP + 5: {
        const WORD keys[] = {0,
                             VK_MEDIA_PLAY_PAUSE,
                             VK_MEDIA_PREV_TRACK,
                             VK_MEDIA_NEXT_TRACK,
                             VK_VOLUME_MUTE,
                             VK_VOLUME_DOWN,
                             VK_VOLUME_UP};
        if (w > 0 && w < 7) {
            INPUT inp[2] = {};
            for (int i = 0; i < 2; ++i) {
                inp[i].type = INPUT_KEYBOARD;
                inp[i].ki.wVk = keys[w];
                inp[i].ki.dwFlags = KEYEVENTF_EXTENDEDKEY | (i ? KEYEVENTF_KEYUP : 0);
            }
            SendInput(2, inp, sizeof(INPUT));
        } else if (w == 7 || w == 8)
            emit(10, w == 7 ? 2 : 3);
        return 0;
    }
    case WM_APP + 8:
        show(true);
        return 0;
    case WM_APP + 9:
        emit(13);
        return 0;
    case WM_PAINT: {
        PAINTSTRUCT ps;
        auto p = BeginPaint(h, &ps);
        if (dc)
            BitBlt(p, 0, 0, W, H, dc, 0, 0, SRCCOPY);
        EndPaint(h, &ps);
        return 0;
    }
    case WM_ERASEBKGND:
        return 1;
    case WM_SIZE:
        if (w == SIZE_MINIMIZED) {
            if (hasTray)
                show(false);
            else {
                visible = false;
                freebuf();
                emit(4, 0);
            }
            return 0;
        }
        if (!visible && IsWindowVisible(h)) {
            visible = true;
            emit(4, 1);
        }
        if (LOWORD(l) && HIWORD(l)) {
            W = LOWORD(l);
            H = HIWORD(l);
            scale = min(W / 1160.f, H / 790.f);
            ox = (W - scale * 1160) / 2;
            oy = (H - scale * 790) / 2;
            freebuf();
            emit(5);
        }
        return 0;
    case WM_GETMINMAXINFO:
        ((MINMAXINFO *)l)->ptMinTrackSize = {850, 620};
        return 0;
    case WM_CLOSE:
        if (hasTray)
            show(false);
        else
            emit(9);
        return 0;
    case WM_ENDSESSION:
        if (w)
            emit(9);
        return 0;
    case WM_DEVICECHANGE:
        if (w == 7) {
            lastRaw = nullptr;
            emit(7);
        }
        break;
    case WM_POWERBROADCAST:
        if (w == PBT_APMRESUMEAUTOMATIC)
            emit(7);
        break;
    case WM_INPUT:
        raw_msg(l);
        break;
    case WM_KILLFOCUS:
        emit(8);
        break;
    case WM_CHAR:
        emit(11, (int)w);
        return 0;
    case WM_KEYDOWN:
        if (w == VK_ESCAPE)
            emit(11, 27);
        return 0;
    case WM_LBUTTONDOWN:
    case WM_MOUSEMOVE:
    case WM_LBUTTONUP: {
        if (m == WM_LBUTTONDOWN)
            SetCapture(h);
        if (m == WM_LBUTTONUP)
            ReleaseCapture();
        emit(m == WM_MOUSEMOVE     ? 1
             : m == WM_LBUTTONDOWN ? 2
                                   : 3,
             int(floor((GET_X_LPARAM(l) - ox) / scale)), int(floor((GET_Y_LPARAM(l) - oy) / scale)));
        return 0;
    }
    }
    return DefWindowProcW(h, m, w, l);
}
extern "C" int notify_running() {
    auto other = FindWindowW(L"Luma82.Native", nullptr);
    return other && PostMessageW(other, WM_APP + 9, 0, 0);
}
extern "C" int tray_ready() { return hasTray; }
extern "C" int host(int how) {
    checking = how == 3;
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    GdiplusStartupInput input;
    GdiplusStartup(&token, &input, nullptr);
    if (how == 2)
        return 1;
    auto inst = GetModuleHandleW(nullptr);
    HANDLE single = CreateMutexW(nullptr, FALSE, L"Local\\Luma82.1");
    if (single && GetLastError() == ERROR_ALREADY_EXISTS) {
        auto old = FindWindowW(L"Luma82.Native", nullptr);
        if (old)
            PostMessageW(old, WM_APP + 8, 0, 0);
        return 0;
    }
    shortTimer = CreateWaitableTimerExW(
        nullptr, nullptr, 0x2,
        TIMER_MODIFY_STATE | SYNCHRONIZE); // High resolution on Win10 1803+, no global timer changes.
    restart = RegisterWindowMessageW(L"TaskbarCreated");
    WNDCLASSW c = {};
    c.lpfnWndProc = proc;
    c.hInstance = inst;
    c.hIcon = LoadIconW(inst, MAKEINTRESOURCEW(1));
    c.hCursor = LoadCursorW(nullptr, IDC_ARROW);
    c.lpszClassName = L"Luma82.Native";
    RegisterClassW(&c);
    RECT r;
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &r, 0);
    float s =
        min(min((r.right - r.left - 32) / 1160.f, (r.bottom - r.top - 65) / 790.f), GetDpiForSystem() / 96.f);
    RECT sz = {0, 0, LONG(1160 * s), LONG(790 * s)};
    AdjustWindowRect(&sz, WS_OVERLAPPEDWINDOW, FALSE);
    int w = sz.right - sz.left, h = sz.bottom - sz.top;
    window = CreateWindowW(c.lpszClassName, L"Luma 82    /    AJAZZ AK820", WS_OVERLAPPEDWINDOW,
                           (r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2, w, h, 0, 0, inst, 0);
    if (!window)
        return 0;
    add_tray();
    if (!how)
        show(true);
    return 1;
}
extern "C" void appearance(int russian, int dark) {
    ru = russian;
    BOOL v = dark;
    DwmSetWindowAttribute(window, 20, &v, sizeof(v));
}
extern "C" void finish() {
    media(0, 0, 0, 0);
    if (window) {
        Shell_NotifyIconW(NIM_DELETE, &tray);
        DestroyWindow(window);
    }
    if (shortTimer) {
        CloseHandle(shortTimer);
        shortTimer = nullptr;
    }
    freebuf();
    fonts.clear();
    GdiplusShutdown(token);
}
extern "C" int next_event(Event *out, int wait) {
    if (events.empty() && wait > 0) {
        LARGE_INTEGER due;
        due.QuadPart = -10000LL * wait;
        if (shortTimer && wait <= 50 && SetWaitableTimer(shortTimer, &due, 0, nullptr, nullptr, FALSE))
            MsgWaitForMultipleObjectsEx(1, &shortTimer, wait + 10, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        else
            MsgWaitForMultipleObjectsEx(0, nullptr, (DWORD)wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
    }
    MSG m;
    while (events.empty() && PeekMessageW(&m, 0, 0, 0, PM_REMOVE)) {
        if (m.message == WM_QUIT)
            emit(9);
        else {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
    if (events.empty())
        return 0;
    *out = events.front();
    events.pop_front();
    return 1;
}
extern "C" int dialog(int save, wchar_t *path) {
    OPENFILENAMEW x = {sizeof(x)};
    x.hwndOwner = window;
    x.lpstrFilter = L"JSON\0*.json\0\0";
    x.lpstrFile = path;
    x.nMaxFile = 1024;
    x.lpstrDefExt = L"json";
    x.Flags =
        OFN_NOCHANGEDIR | OFN_EXPLORER | OFN_PATHMUSTEXIST | (save ? OFN_OVERWRITEPROMPT : OFN_FILEMUSTEXIST);
    if (save)
        wcscpy_s(path, 1024, L"Luma82.json");
    return save ? GetSaveFileNameW(&x) : GetOpenFileNameW(&x);
}
extern "C" int autorun(int value) {
    const wchar_t *key = L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    if (value < 0)
        return RegGetValueW(HKEY_CURRENT_USER, key, L"Luma82", RRF_RT_REG_SZ, nullptr, nullptr, nullptr) ==
               ERROR_SUCCESS;
    if (!value)
        return RegDeleteKeyValueW(HKEY_CURRENT_USER, key, L"Luma82") == ERROR_SUCCESS;
    wchar_t path[1024] = {};
    if (GetModuleFileNameW(0, path, 1024) >= 1024)
        return 0;
    auto name = wstring(L"\"") + path + L"\" --tray";
    return RegSetKeyValueW(HKEY_CURRENT_USER, key, L"Luma82", REG_SZ, name.c_str(),
                           DWORD((name.size() + 1) * 2)) == ERROR_SUCCESS;
}
extern "C" int foreground(wchar_t *name) {
    DWORD pid = 0;
    GetWindowThreadProcessId(GetForegroundWindow(), &pid);
    if (!pid || pid == GetCurrentProcessId())
        return 0;
    auto p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
    if (!p)
        return 0;
    DWORD n = 1023;
    auto ok = QueryFullProcessImageNameW(p, 0, name, &n);
    CloseHandle(p);
    return ok;
}
extern "C" int hour() {
    SYSTEMTIME s;
    GetLocalTime(&s);
    return s.wHour;
}
extern "C" unsigned idle_ms() {
    LASTINPUTINFO info = {sizeof(info)};
    return GetLastInputInfo(&info) ? GetTickCount() - info.dwTime : 0;
}
extern "C" int load_cpu() {
    static ULONGLONG last_i, last_t;
    FILETIME i, k, u;
    auto v = [](FILETIME f) { return ((ULONGLONG)f.dwHighDateTime << 32) | f.dwLowDateTime; };
    if (!GetSystemTimes(&i, &k, &u))
        return -1;
    auto t = v(k) + v(u), dt = t - last_t, di = v(i) - last_i;
    if (!dt)
        return -1;
    last_t = t;
    last_i = v(i);
    return int(100 - 100 * min(di, dt) / dt);
}
extern "C" int temperature() {
    struct Data {
        unsigned load[256], maxT[128], cores, cpus;
        float temp[256], info[4];
        char name[100];
        unsigned char fahr, delta;
    };
    auto h = OpenFileMappingW(FILE_MAP_READ, FALSE, L"CoreTempMappingObjectEx");
    if (!h)
        h = OpenFileMappingW(FILE_MAP_READ, FALSE, L"CoreTempMappingObject");
    if (!h)
        return -1;
    auto p = (const Data *)MapViewOfFile(h, FILE_MAP_READ, 0, 0, sizeof(Data));
    int peak = -1;
    if (p) {
        if (p->cores <= 256 && p->cpus <= 128)
            for (unsigned j = 0; j < min(256u, p->cores * p->cpus); j++) {
                float t = p->temp[j];
                if (p->fahr)
                    t = (t - (p->delta ? 0 : 32)) * 5 / 9;
                if (p->delta)
                    t = p->maxT[j / p->cores] - t;
                if (t > 0 && t < 130)
                    peak = max(peak, int(t + .5f));
            }
        UnmapViewOfFile(p);
    }
    CloseHandle(h);
    return peak;
}
