#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <setupapi.h>
#include <hidsdi.h>
#include <string>
#include <vector>
#include <cstdio>
#pragma comment(lib, "hid.lib")
#pragma comment(lib, "setupapi.lib")
using namespace std;
struct Info {
    unsigned short pid, rev, page, usage, in, out, feature, rid, frid;
    wchar_t name[128], maker[128];
};
static vector<pair<Info, wstring>> inspect() {
    GUID g;
    HidD_GetHidGuid(&g);
    HDEVINFO h = SetupDiGetClassDevsW(&g, 0, 0, DIGCF_DEVICEINTERFACE | DIGCF_PRESENT);
    vector<pair<Info, wstring>> result;
    if (h == INVALID_HANDLE_VALUE)
        return result;
    SP_DEVICE_INTERFACE_DATA di = {sizeof(di)};
    for (DWORD i = 0; SetupDiEnumDeviceInterfaces(h, 0, &g, i, &di); i++) {
        DWORD size = 0;
        SetupDiGetDeviceInterfaceDetailW(h, &di, 0, 0, &size, 0);
        if (!size)
            continue;
        vector<BYTE> storage(size);
        auto path = (PSP_DEVICE_INTERFACE_DETAIL_DATA_W)storage.data();
        path->cbSize = sizeof(*path);
        if (!SetupDiGetDeviceInterfaceDetailW(h, &di, path, size, 0, 0))
            continue;
        wstring s(path->DevicePath);
        if (s.find(L"vid_1a2c&pid_9605") == wstring::npos && s.find(L"vid_1a2c&pid_6e81") == wstring::npos)
            continue;
        HANDLE f = CreateFileW(s.c_str(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, 0, OPEN_EXISTING, 0, 0);
        if (f == INVALID_HANDLE_VALUE)
            continue;
        HIDD_ATTRIBUTES a = {sizeof(a)};
        PHIDP_PREPARSED_DATA pp = nullptr;
        if (HidD_GetAttributes(f, &a) && a.VendorID == 0x1a2c &&
            (a.ProductID == 0x9605 || a.ProductID == 0x6e81) && HidD_GetPreparsedData(f, &pp)) {
            HIDP_CAPS caps = {};
            if (HidP_GetCaps(pp, &caps) == HIDP_STATUS_SUCCESS) {
                Info v = {a.ProductID,
                          a.VersionNumber,
                          caps.UsagePage,
                          caps.Usage,
                          caps.InputReportByteLength,
                          caps.OutputReportByteLength,
                          caps.FeatureReportByteLength,
                          0xffff,
                          0xffff};
                HidD_GetProductString(f, v.name, sizeof(v.name));
                HidD_GetManufacturerString(f, v.maker, sizeof(v.maker));
                for (auto typ : {HidP_Output, HidP_Feature}) {
                    USHORT n = typ == HidP_Output ? caps.NumberOutputValueCaps : caps.NumberFeatureValueCaps;
                    vector<HIDP_VALUE_CAPS> values(n);
                    if (n && HidP_GetValueCaps(typ, values.data(), &n, pp) == HIDP_STATUS_SUCCESS && n == 1)
                        (typ == HidP_Output ? v.rid : v.frid) = values[0].ReportID;
                    USHORT b =
                        typ == HidP_Output ? caps.NumberOutputButtonCaps : caps.NumberFeatureButtonCaps;
                    vector<HIDP_BUTTON_CAPS> bs(b);
                    if (!n && b && HidP_GetButtonCaps(typ, bs.data(), &b, pp) == HIDP_STATUS_SUCCESS &&
                        b == 1)
                        (typ == HidP_Output ? v.rid : v.frid) = bs[0].ReportID;
                }
                for (auto txt : {v.name, v.maker}) {
                    txt[127] = 0;
                    auto len = wcslen(txt);
                    while (len && txt[len - 1] == 32)
                        txt[--len] = 0;
                }
                result.emplace_back(v, s);
            }
            HidD_FreePreparsedData(pp);
        }
        CloseHandle(f);
    }
    SetupDiDestroyDeviceInfoList(h);
    return result;
}
static HANDLE link_handle = INVALID_HANDLE_VALUE;
extern "C" void close_device() {
    if (link_handle != INVALID_HANDLE_VALUE)
        CloseHandle(link_handle);
    link_handle = INVALID_HANDLE_VALUE;
}
extern "C" int connect_device(unsigned char *feature) {
    close_device();
    wstring one;
    for (auto &row : inspect()) {
        auto &d = row.first;
        if (d.pid != 0x9605 || d.rev != 0x0116 || d.page != 0xff01 || d.usage != 1 || d.rid != 7 ||
            d.frid != 7 || d.out != 8 || d.feature != 8 || wcscmp(d.name, L"USB Gaming Keyboard") ||
            wcsncmp(d.maker, L"SEMICO", 6))
            continue;
        if (!one.empty())
            return -2;
        one = row.second;
    }
    if (one.empty())
        return -1;
    link_handle = CreateFileW(one.c_str(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE,
                              0, OPEN_EXISTING, 0, 0);
    if (link_handle == INVALID_HANDLE_VALUE)
        return (int)GetLastError();
    feature[0] = 7;
    if (!HidD_GetFeature(link_handle, feature, 8))
        feature[0] = 0;
    return 0;
}
extern "C" int put_report(const unsigned char *packet) {
    if (link_handle == INVALID_HANDLE_VALUE || packet[0] != 7)
        return -1;
    unsigned char data[64];
    memcpy(data, packet, 64);
    if (HidD_SetFeature(link_handle, data, sizeof data))
        return 0;
    auto err = GetLastError();
    close_device();
    return err ? int(err) : -1;
}
