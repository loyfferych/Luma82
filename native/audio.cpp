#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <ks.h>
#include <ksmedia.h>
#include <wrl/client.h>
#include <cmath>
#include <vector>
#include <string>
using Microsoft::WRL::ComPtr;
extern "C" int samples(const float *x, unsigned n, unsigned rate, void *context);

// Own all COM objects and buffers on the capture thread. Never pass a system buffer to the UI.
struct Stream {
    ComPtr<IMMDeviceEnumerator> devices;
    ComPtr<IMMDevice> out;
    ComPtr<IAudioClient> client;
    ComPtr<IAudioCaptureClient> capture;
    WAVEFORMATEX *mix = nullptr;
    HANDLE ready = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    ~Stream() {
        if (client)
            client->Stop();
        if (mix)
            CoTaskMemFree(mix);
        if (ready)
            CloseHandle(ready);
    }
    HRESULT run(void *ctx) {
#define CHECK(x)                                                                                             \
    do {                                                                                                     \
        auto hr = (x);                                                                                       \
        if (FAILED(hr))                                                                                      \
            return hr;                                                                                       \
    } while (0)
        CHECK(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&devices)));
        CHECK(devices->GetDefaultAudioEndpoint(eRender, eMultimedia, &out));
        CHECK(out->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr, (void **)client.GetAddressOf()));
        CHECK(client->GetMixFormat(&mix));
        bool fp = mix->wFormatTag == WAVE_FORMAT_IEEE_FLOAT;
        bool pcm = mix->wFormatTag == WAVE_FORMAT_PCM;
        if (mix->wFormatTag == WAVE_FORMAT_EXTENSIBLE && mix->cbSize >= 22) {
            auto sub = ((WAVEFORMATEXTENSIBLE *)mix)->SubFormat;
            fp = sub == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT;
            pcm = sub == KSDATAFORMAT_SUBTYPE_PCM;
        }
        int stride = mix->wBitsPerSample / 8, channels = mix->nChannels;
        auto rate = mix->nSamplesPerSec;
        if (!(fp && stride == 4) && !(pcm && stride >= 2 && stride <= 4))
            return AUDCLNT_E_UNSUPPORTED_FORMAT;
        if (!channels || rate < 8000 || rate > 384000 || mix->nBlockAlign < channels * stride)
            return E_INVALIDARG;
        CHECK(client->Initialize(AUDCLNT_SHAREMODE_SHARED,
                                 AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK, 0, 0, mix,
                                 nullptr));
        CHECK(client->SetEventHandle(ready));
        CHECK(client->GetService(IID_PPV_ARGS(&capture)));
        CHECK(client->Start());
        std::vector<float> mono;
        mono.reserve(rate / 8);
        auto next = GetTickCount64() + 2000;
        while (samples(nullptr, 0, rate, ctx)) {
            auto wait = WaitForSingleObject(ready, 45);
            if (wait == WAIT_FAILED)
                return E_FAIL;
            if (GetTickCount64() >= next) {
                ComPtr<IMMDevice> fresh;
                CHECK(devices->GetDefaultAudioEndpoint(eRender, eMultimedia, &fresh));
                LPWSTR a = nullptr, b = nullptr;
                auto changed = FAILED(fresh->GetId(&a)) || FAILED(out->GetId(&b)) || wcscmp(a, b);
                CoTaskMemFree(a);
                CoTaskMemFree(b);
                if (changed)
                    return AUDCLNT_E_DEVICE_INVALIDATED;
                next = GetTickCount64() + 2000;
            }
            UINT32 n = 0;
            CHECK(capture->GetNextPacketSize(&n));
            while (n) {
                BYTE *p = nullptr;
                DWORD flags = 0;
                CHECK(capture->GetBuffer(&p, &n, &flags, nullptr, nullptr));
                mono.resize(n);
                for (UINT32 i = 0; i < n; ++i) {
                    float sum = 0;
                    if (p && !(flags & AUDCLNT_BUFFERFLAGS_SILENT))
                        for (int j = 0; j < channels; ++j) {
                            BYTE *v = p + i * mix->nBlockAlign + j * stride;
                            if (fp) {
                                float value;
                                memcpy(&value, v, 4);
                                if (std::isfinite(value))
                                    sum += value;
                            } else {
                                int x = 0;
                                memcpy((BYTE *)&x + 4 - stride, v, stride);
                                sum += x / 2147483648.f;
                            }
                        }
                    mono[i] = sum / channels;
                }
                CHECK(capture->ReleaseBuffer(n));
                if (!samples(mono.data(), n, rate, ctx))
                    return S_OK;
                CHECK(capture->GetNextPacketSize(&n));
            }
        }
        return S_OK;
    }
};
extern "C" int capture_audio(void *ctx) {
    HRESULT e = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    if (FAILED(e))
        return e;
    {
        Stream stream;
        e = stream.run(ctx);
    }
    CoUninitialize();
    return e;
}
