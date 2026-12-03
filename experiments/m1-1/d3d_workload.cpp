#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <d3d11.h>
#include <wrl/client.h>

#include <chrono>
#include <fstream>
#include <iostream>
#include <thread>

using Microsoft::WRL::ComPtr;
using namespace std::chrono_literals;

LRESULT CALLBACK window_proc(HWND window, UINT message, WPARAM wparam, LPARAM lparam) {
    if (message == WM_DESTROY) {
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(window, message, wparam, lparam);
}

int main(int argc, char** argv) {
    if (argc != 3) {
        std::cerr << "Usage: d3d_workload seconds reference.csv\n";
        return 1;
    }
    const int seconds = std::stoi(argv[1]);
    std::ofstream log(argv[2]);
    if (!log || seconds < 2 || seconds > 90) return 1;

    const auto instance = GetModuleHandleW(nullptr);
    WNDCLASSW window_class{};
    window_class.lpfnWndProc = window_proc;
    window_class.hInstance = instance;
    window_class.lpszClassName = L"M11Direct3DWorkload";
    if (!RegisterClassW(&window_class)) return 2;
    auto window = CreateWindowW(window_class.lpszClassName, L"M1.1 Direct3D reference workload",
        WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 640, 400, nullptr, nullptr, instance, nullptr);
    if (!window) return 2;
    ShowWindow(window, SW_SHOWNOACTIVATE);

    DXGI_SWAP_CHAIN_DESC config{};
    config.BufferDesc.Format = DXGI_FORMAT_R8G8B8A8_UNORM;
    config.SampleDesc.Count = 1;
    config.BufferUsage = DXGI_USAGE_RENDER_TARGET_OUTPUT;
    config.BufferCount = 2;
    config.OutputWindow = window;
    config.Windowed = TRUE;
    config.SwapEffect = DXGI_SWAP_EFFECT_FLIP_DISCARD;
    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    ComPtr<IDXGISwapChain> chain;
    const HRESULT created = D3D11CreateDeviceAndSwapChain(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr, 0,
        nullptr, 0, D3D11_SDK_VERSION, &config, &chain, &device, nullptr, &context);
    if (FAILED(created)) {
        std::cerr << "D3D11CreateDeviceAndSwapChain HRESULT=0x" << std::hex << created << '\n';
        return 3;
    }
    ComPtr<ID3D11Texture2D> buffer;
    ComPtr<ID3D11RenderTargetView> target;
    if (FAILED(chain->GetBuffer(0, IID_PPV_ARGS(&buffer))) ||
        FAILED(device->CreateRenderTargetView(buffer.Get(), nullptr, &target))) return 4;

    LARGE_INTEGER frequency{};
    QueryPerformanceFrequency(&frequency);
    log << "pid,ts_ms,qpc_before,qpc_after,qpc_hz,phase_ms,present_hresult\n";
    const auto started = std::chrono::steady_clock::now();
    auto next = started;
    unsigned frame = 0;
    while (std::chrono::steady_clock::now() - started < std::chrono::seconds(seconds)) {
        MSG message{};
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) {
            if (message.message == WM_QUIT) return 0;
            DispatchMessageW(&message);
        }
        const bool fast = std::chrono::steady_clock::now() - started < std::chrono::seconds(seconds) / 2;
        const auto frame_period = fast ? 16'667us : 33'333us;
        const float color[] = {0.18f, (frame++ % 120) / 140.0f, 0.40f, 1.0f};
        context->ClearRenderTargetView(target.Get(), color);
        FILETIME utc{};
        GetSystemTimePreciseAsFileTime(&utc);
        const auto ticks = (static_cast<unsigned long long>(utc.dwHighDateTime) << 32) | utc.dwLowDateTime;
        LARGE_INTEGER before{}, after{};
        QueryPerformanceCounter(&before);
        const HRESULT presented = chain->Present(0, 0);
        QueryPerformanceCounter(&after);
        log << GetCurrentProcessId() << ',' << (ticks - 116444736000000000ULL) / 10000 << ','
            << before.QuadPart << ',' << after.QuadPart << ',' << frequency.QuadPart << ','
            << (fast ? 16.667 : 33.333) << ',' << presented << '\n';
        if (FAILED(presented)) return 5;
        next += frame_period;
        if (next < std::chrono::steady_clock::now()) next = std::chrono::steady_clock::now();
        std::this_thread::sleep_until(next);
    }
    DestroyWindow(window);
}
