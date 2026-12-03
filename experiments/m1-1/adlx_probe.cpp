#include "SDK/ADLXHelper/Windows/Cpp/ADLXHelper.h"
#include "SDK/Include/IPerformanceMonitoring.h"

#include <iomanip>
#include <iostream>
#include <string_view>

using namespace adlx;

static void sample(IADLXSystem* system) {
    IADLXGPUListPtr gpus;
    IADLXPerformanceMonitoringServicesPtr performance;
    const auto enumerated = system->GetGPUs(&gpus);
    const auto service = system->GetPerformanceMonitoringServices(&performance);
    std::cout << "{\"kind\":\"adlx_service\",\"gpu_list_status\":" << enumerated
        << ",\"monitoring_status\":" << service << "}\n";
    if (ADLX_FAILED(enumerated) || ADLX_FAILED(service) || !gpus || !performance) return;

    for (auto index = gpus->Begin(); index < gpus->End(); ++index) {
        IADLXGPUPtr gpu;
        const auto found = gpus->At(index, &gpu);
        if (ADLX_FAILED(found) || !gpu) {
            std::cout << "{\"kind\":\"adlx_device\",\"name\":null,\"status\":" << found << "}\n";
            continue;
        }
        const char* name = nullptr;
        const auto named = gpu->Name(&name);
        IADLXGPUMetricsSupportPtr support;
        IADLXGPUMetricsPtr metrics;
        const auto support_status = performance->GetSupportedGPUMetrics(gpu, &support);
        const auto metric_status = performance->GetCurrentGPUMetrics(gpu, &metrics);
        std::cout << "{\"kind\":\"adlx_device\",\"name\":";
        if (ADLX_SUCCEEDED(named) && name) std::cout << std::quoted(name);
        else std::cout << "null,\"name_status\":" << named;
        std::cout << ",\"support_status\":" << support_status << ",\"metrics_status\":" << metric_status;
        if (ADLX_SUCCEEDED(support_status) && ADLX_SUCCEEDED(metric_status) && support && metrics) {
            auto field = [&](const char* key, auto supported_method, auto read_method, auto value) {
                adlx_bool supported = false;
                const auto supported_status = (support.operator->()->*supported_method)(&supported);
                std::cout << ",\"" << key << "\":";
                if (ADLX_FAILED(supported_status)) {
                    std::cout << "null,\"" << key << "_support_status\":" << supported_status
                        << ",\"" << key << "_supported\":null";
                    return;
                }
                if (!supported) {
                    std::cout << "null,\"" << key << "_support_status\":" << supported_status
                        << ",\"" << key << "_supported\":false";
                    return;
                }
                const auto read_status = (metrics.operator->()->*read_method)(&value);
                if (ADLX_SUCCEEDED(read_status)) std::cout << value;
                else std::cout << "null,\"" << key << "_status\":" << read_status;
            };
            field("gpu_pct", &IADLXGPUMetricsSupport::IsSupportedGPUUsage, &IADLXGPUMetrics::GPUUsage, adlx_double{});
            field("temperature_c", &IADLXGPUMetricsSupport::IsSupportedGPUTemperature, &IADLXGPUMetrics::GPUTemperature, adlx_double{});
            field("vram_mb", &IADLXGPUMetricsSupport::IsSupportedGPUVRAM, &IADLXGPUMetrics::GPUVRAM, adlx_int{});
        } else {
            std::cout << ",\"gpu_pct\":null,\"temperature_c\":null,\"vram_mb\":null";
        }
        std::cout << "}\n";
    }
}

int main(int argc, char** argv) {
    const bool init_only = argc == 2 && std::string_view(argv[1]) == "init-only";
    if (argc != 1 && !init_only) return 1;
    ADLXHelper helper;
    const auto status = helper.Initialize();
    std::cout << "{\"kind\":\"adlx_init\",\"status\":" << status << "}\n";
    if (ADLX_FAILED(status) || !helper.GetSystemServices()) return 2;
    if (!init_only) sample(helper.GetSystemServices());
    const auto terminated = helper.Terminate();
    std::cout << "{\"kind\":\"adlx_terminate\",\"status\":" << terminated << "}\n";
    return ADLX_FAILED(terminated) ? 3 : 0;
}
