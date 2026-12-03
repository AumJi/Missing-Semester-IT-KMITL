#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <dxgi1_2.h>
#include <evntrace.h>
#include <pdh.h>
#include <pdhmsg.h>
#include <psapi.h>
#include <wrl/client.h>

#include <atomic>
#include <chrono>
#include <condition_variable>
#include <cstddef>
#include <deque>
#include <iomanip>
#include <iostream>
#include <mutex>
#include <optional>
#include <stdexcept>
#include <string>
#include <thread>
#include <vector>

using Microsoft::WRL::ComPtr;
using namespace std::chrono_literals;
using U64 = unsigned long long;

U64 ticks(FILETIME time) {
    return (static_cast<U64>(time.dwHighDateTime) << 32) | time.dwLowDateTime;
}

U64 now_ms() {
    FILETIME time{};
    GetSystemTimePreciseAsFileTime(&time);
    return (ticks(time) - 116444736000000000ULL) / 10000;
}

std::string utf8(const wchar_t* text) {
    const int size = WideCharToMultiByte(CP_UTF8, 0, text, -1, nullptr, 0, nullptr, nullptr);
    if (size < 1) return {};
    std::string converted(size, '\0');
    WideCharToMultiByte(CP_UTF8, 0, text, -1, converted.data(), size, nullptr, nullptr);
    converted.pop_back();
    return converted;
}

struct ProcessHandle {
    HANDLE value;
    ~ProcessHandle() { if (value) CloseHandle(value); }
};

void memory_fields(HANDLE process) {
    PROCESS_MEMORY_COUNTERS_EX memory{};
    if (GetProcessMemoryInfo(process, reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&memory), sizeof(memory))) {
        std::cout << ",\"working_set_bytes\":" << memory.WorkingSetSize
            << ",\"private_bytes\":" << memory.PrivateUsage << ",\"peak_working_set_bytes\":" << memory.PeakWorkingSetSize;
    } else {
        std::cout << ",\"working_set_bytes\":null,\"private_bytes\":null,\"memory_error\":" << GetLastError();
    }
}

void system_sample(DWORD target_pid, HANDLE process, DWORD open_error) {
    std::cout << "{\"kind\":\"system\",\"ts_ms\":" << now_ms();
    FILETIME idle{}, kernel{}, user{};
    if (GetSystemTimes(&idle, &kernel, &user)) {
        std::cout << ",\"idle_100ns\":" << ticks(idle) << ",\"kernel_100ns\":" << ticks(kernel)
            << ",\"user_100ns\":" << ticks(user);
    } else {
        std::cout << ",\"idle_100ns\":null,\"kernel_100ns\":null,\"user_100ns\":null,\"system_time_error\":" << GetLastError();
    }
    MEMORYSTATUSEX memory{};
    memory.dwLength = sizeof(memory);
    if (GlobalMemoryStatusEx(&memory)) {
        std::cout << ",\"physical_total_bytes\":" << memory.ullTotalPhys
            << ",\"physical_available_bytes\":" << memory.ullAvailPhys;
    } else {
        std::cout << ",\"physical_total_bytes\":null,\"physical_available_bytes\":null,\"physical_memory_error\":" << GetLastError();
    }
    std::cout << ",\"target_pid\":" << target_pid << ",\"process\":";
    if (!process) {
        std::cout << "null,\"process_open_error\":" << open_error;
    } else {
        FILETIME created{}, exited{}, process_kernel{}, process_user{};
        if (GetProcessTimes(process, &created, &exited, &process_kernel, &process_user) && !ticks(exited)) {
            std::cout << "{\"creation_ts_ms\":" << (ticks(created) - 116444736000000000ULL) / 10000
                << ",\"cpu_100ns\":" << ticks(process_kernel) + ticks(process_user);
            memory_fields(process);
            std::cout << '}';
        } else if (ticks(exited)) {
            std::cout << "null,\"process_reason\":\"process_exited\"";
        } else {
            std::cout << "null,\"process_time_error\":" << GetLastError();
        }
    }
    std::cout << "}\n";
}

void adapters() {
    ComPtr<IDXGIFactory1> factory;
    const HRESULT status = CreateDXGIFactory1(IID_PPV_ARGS(&factory));
    if (FAILED(status)) {
        std::cout << "{\"kind\":\"dxgi\",\"adapter\":null,\"hresult\":" << status << "}\n";
        return;
    }
    for (UINT index = 0;; ++index) {
        ComPtr<IDXGIAdapter1> adapter;
        const auto device_status = factory->EnumAdapters1(index, &adapter);
        if (device_status == DXGI_ERROR_NOT_FOUND) break;
        if (FAILED(device_status)) {
            std::cout << "{\"kind\":\"dxgi\",\"adapter\":null,\"hresult\":" << device_status << "}\n";
            break;
        }
        DXGI_ADAPTER_DESC1 desc{};
        const auto desc_status = adapter->GetDesc1(&desc);
        if (FAILED(desc_status)) {
            std::cout << "{\"kind\":\"dxgi\",\"adapter\":null,\"hresult\":" << desc_status << "}\n";
            continue;
        }
        std::cout << "{\"kind\":\"dxgi\",\"name\":" << std::quoted(utf8(desc.Description))
            << ",\"vendor_id\":" << desc.VendorId << ",\"device_id\":" << desc.DeviceId
            << ",\"luid_high\":" << desc.AdapterLuid.HighPart << ",\"luid_low\":" << desc.AdapterLuid.LowPart
            << ",\"dedicated_capacity_bytes\":" << desc.DedicatedVideoMemory
            << ",\"shared_capacity_bytes\":" << desc.SharedSystemMemory
            << ",\"software\":" << ((desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE) ? "true" : "false") << "}\n";
    }
}

void check_pdh() {
    const wchar_t* paths[] = {L"\\Processor(_Total)\\% Processor Time", L"\\GPU Engine(*)\\Utilization Percentage",
        L"\\GPU Adapter Memory(*)\\Dedicated Usage", L"\\GPU Process Memory(*)\\Dedicated Usage"};
    for (const auto path : paths) {
        PDH_HQUERY query{};
        PDH_HCOUNTER counter{};
        const auto opened = PdhOpenQueryW(nullptr, 0, &query);
        std::cout << "{\"kind\":\"pdh\",\"path\":" << std::quoted(utf8(path)) << ",\"open\":" << opened;
        if (opened == ERROR_SUCCESS) {
            const auto added = PdhAddEnglishCounterW(query, path, 0, &counter);
            std::cout << ",\"add_english\":" << added;
            if (added == ERROR_SUCCESS) {
                const auto first = PdhCollectQueryData(query);
                std::this_thread::sleep_for(1050ms);
                const auto second = PdhCollectQueryData(query);
                DWORD bytes = 0, count = 0;
                auto array_status = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &bytes, &count, nullptr);
                std::optional<DWORD> readable;
                if (array_status == PDH_MORE_DATA && bytes > 0 && bytes <= 4 * 1024 * 1024) {
                    std::vector<std::max_align_t> storage((bytes + sizeof(std::max_align_t) - 1) / sizeof(std::max_align_t));
                    auto items = reinterpret_cast<PDH_FMT_COUNTERVALUE_ITEM_W*>(storage.data());
                    array_status = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &bytes, &count, items);
                    if (array_status == ERROR_SUCCESS) {
                        readable = 0;
                        for (DWORD index = 0; index < count; ++index) {
                            const auto item_status = items[index].FmtValue.CStatus;
                            if (item_status == PDH_CSTATUS_VALID_DATA || item_status == PDH_CSTATUS_NEW_DATA) ++*readable;
                        }
                    }
                }
                std::cout << ",\"collect_first\":" << first << ",\"collect_second\":" << second
                    << ",\"format\":" << array_status << ",\"valid_instances\":";
                if (readable) std::cout << *readable;
                else std::cout << "null";
            } else {
                std::cout << ",\"valid_instances\":null,\"reason\":\"counter_add_failed\"";
            }
            PdhCloseQuery(query);
        } else {
            std::cout << ",\"valid_instances\":null,\"reason\":\"query_open_failed\"";
        }
        std::cout << "}\n";
    }
}

void check_etw() {
    constexpr wchar_t name[] = L"MissingSemester-M11-PermissionProbe";
    struct TraceData { EVENT_TRACE_PROPERTIES properties; wchar_t logger[sizeof(name) / sizeof(wchar_t)]; } data{};
    data.properties.Wnode.BufferSize = sizeof(data);
    data.properties.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
    data.properties.Wnode.ClientContext = 1;
    data.properties.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
    data.properties.LoggerNameOffset = offsetof(TraceData, logger);
    TRACEHANDLE session = 0;
    const ULONG start = StartTraceW(&session, name, &data.properties);
    std::cout << "{\"kind\":\"etw\",\"start\":" << start << ",\"stop\":";
    if (start == ERROR_SUCCESS) {
        std::cout << ControlTraceW(session, name, &data.properties, EVENT_TRACE_CONTROL_STOP);
    } else {
        std::cout << "null,\"reason\":\"trace_not_started\"";
    }
    std::cout << "}\n";
}

// NVML's documented x64 C ABI for the read-only entry points exercised here.
struct NvmlMemory { U64 total, free, used; };
struct NvmlUtilization { unsigned gpu, memory; };

class Nvml {
    HMODULE library_ = LoadLibraryExW(L"nvml.dll", nullptr, LOAD_LIBRARY_SEARCH_SYSTEM32);
    DWORD load_error_ = library_ ? ERROR_SUCCESS : GetLastError();
    int init_status_ = -1;

    template<class Function> Function load(const char* symbol) const {
        if (!library_) return nullptr;
#pragma warning(suppress: 4191) // The NVML API documents the signatures used by this probe.
        return reinterpret_cast<Function>(GetProcAddress(library_, symbol));
    }

public:
    Nvml() {
        if (auto init = load<int(*)()>("nvmlInit_v2")) init_status_ = init();
    }
    Nvml(const Nvml&) = delete;
    Nvml& operator=(const Nvml&) = delete;
    ~Nvml() {
        if (init_status_ == 0) {
            if (auto shutdown = load<int(*)()>("nvmlShutdown")) {
                const int status = shutdown();
                if (status) std::cerr << "NVML shutdown status=" << status << '\n';
            }
        }
        if (library_) FreeLibrary(library_);
    }

    void sample() const {
        std::cout << "{\"kind\":\"nvml_init\",\"ts_ms\":" << now_ms() << ",\"win32_load\":" << load_error_
            << ",\"nvml_init\":" << init_status_ << "}\n";
        if (init_status_ != 0) return;
        const auto count_devices = load<int(*)(unsigned*)>("nvmlDeviceGetCount_v2");
        const auto get_device = load<int(*)(unsigned, void**)>("nvmlDeviceGetHandleByIndex_v2");
        unsigned count = 0;
        const int count_status = count_devices ? count_devices(&count) : -1;
        if (count_status != 0 || !get_device) {
            std::cout << "{\"kind\":\"nvml_devices\",\"count\":null,\"status\":" << count_status << "}\n";
            return;
        }
        for (unsigned device_index = 0; device_index < count; ++device_index) {
            void* device = nullptr;
            const int status = get_device(device_index, &device);
            if (status != 0) {
                std::cout << "{\"kind\":\"nvml_device\",\"device\":null,\"status\":" << status << "}\n";
                continue;
            }
            char name[128]{};
            auto name_fn = load<int(*)(void*, char*, unsigned)>("nvmlDeviceGetName");
            int name_status = name_fn ? name_fn(device, name, sizeof(name)) : -1;
            char driver[96]{};
            auto driver_fn = load<int(*)(char*, unsigned)>("nvmlSystemGetDriverVersion");
            const int driver_status = driver_fn ? driver_fn(driver, sizeof(driver)) : -1;
            std::cout << "{\"kind\":\"nvml_device\",\"ts_ms\":" << now_ms() << ",\"index\":" << device_index << ",\"name\":";
            if (name_status == 0) std::cout << std::quoted(name);
            else std::cout << "null,\"name_status\":" << name_status;
            std::cout << ",\"driver\":";
            if (driver_status == 0) std::cout << std::quoted(driver);
            else std::cout << "null,\"driver_status\":" << driver_status;

            auto append = [](const char* label, U64 value, int result) {
                std::cout << ",\"" << label << "\":";
                if (result == 0) std::cout << value;
                else std::cout << "null,\"" << label << "_status\":" << result;
            };
            NvmlUtilization utilization{};
            auto utilization_fn = load<int(*)(void*, NvmlUtilization*)>("nvmlDeviceGetUtilizationRates");
            const int utilization_status = utilization_fn ? utilization_fn(device, &utilization) : -1;
            append("gpu_pct", utilization.gpu, utilization_status);
            NvmlMemory memory{};
            auto memory_fn = load<int(*)(void*, NvmlMemory*)>("nvmlDeviceGetMemoryInfo");
            const int memory_status = memory_fn ? memory_fn(device, &memory) : -1;
            append("vram_total_bytes", memory.total, memory_status);
            append("vram_used_bytes", memory.used, memory_status);
            unsigned temperature = 0, power = 0, clock = 0;
            auto temperature_fn = load<int(*)(void*, int, unsigned*)>("nvmlDeviceGetTemperature");
            auto power_fn = load<int(*)(void*, unsigned*)>("nvmlDeviceGetPowerUsage");
            auto clock_fn = load<int(*)(void*, int, unsigned*)>("nvmlDeviceGetClockInfo");
            const int temperature_status = temperature_fn ? temperature_fn(device, 0, &temperature) : -1;
            const int power_status = power_fn ? power_fn(device, &power) : -1;
            const int clock_status = clock_fn ? clock_fn(device, 0, &clock) : -1;
            append("temperature_c", temperature, temperature_status);
            append("power_mw", power, power_status);
            append("graphics_clock_mhz", clock, clock_status);
            std::cout << "}\n";
        }
    }
};

int reliability() {
    std::atomic_uint healthy_count = 0;
    std::atomic_bool healthy_stopped = false, stalled_stopped = false;
    std::mutex mutex;
    std::condition_variable_any waiting;
    constexpr size_t queue_capacity = 4;
    std::deque<unsigned> pending;
    unsigned dropped = 0;
    const auto advanced = [&](unsigned previous) {
        for (int attempt = 0; attempt < 50 && healthy_count <= previous; ++attempt) {
            std::this_thread::sleep_for(10ms);
        }
        return healthy_count > previous;
    };
    std::jthread healthy([&](std::stop_token stop) {
        std::unique_lock lock(mutex);
        while (!stop.stop_requested()) {
            const auto sample = ++healthy_count;
            if (pending.size() == queue_capacity) {
                pending.pop_front();
                ++dropped;
            }
            pending.push_back(sample);
            waiting.wait_for(lock, stop, 20ms, [] { return false; });
        }
        healthy_stopped = true;
    });
    const bool started = advanced(0);
    std::jthread failing([] {
        try { throw std::runtime_error("injected startup failure"); }
        catch (const std::exception& error) {
            std::cout << "{\"kind\":\"collector_failure\",\"value\":null,\"reason\":" << std::quoted(error.what()) << "}\n";
        }
    });
    failing.join();
    const bool survived_failure = advanced(healthy_count.load());
    std::jthread stalled([&](std::stop_token stop) {
        std::unique_lock lock(mutex);
        waiting.wait(lock, stop, [] { return false; });
        stalled_stopped = stop.stop_requested();
    });
    auto start = std::chrono::steady_clock::now();
    std::this_thread::sleep_until(start + 120ms);
    const bool reached_timeout = !stalled_stopped;
    stalled.request_stop();
    stalled.join();
    const auto timeout_elapsed = std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - start).count();
    const bool survived_timeout = advanced(healthy_count.load());
    healthy.request_stop();
    healthy.join();
    const bool queue_passed = pending.size() == queue_capacity && dropped > 0 &&
        dropped + pending.size() == healthy_count && pending.back() == healthy_count;
    const bool passed = started && survived_failure && reached_timeout && stalled_stopped && survived_timeout && healthy_stopped && queue_passed;
    std::cout << std::boolalpha << "{\"kind\":\"reliability\",\"startup\":" << started
        << ",\"survived_failure\":" << survived_failure << ",\"reached_timeout\":" << reached_timeout
        << ",\"stalled_cancelled\":" << stalled_stopped.load() << ",\"timeout_elapsed_ms\":" << timeout_elapsed
        << ",\"survived_timeout\":" << survived_timeout << ",\"healthy_cancelled\":" << healthy_stopped.load()
        << ",\"healthy_samples\":" << healthy_count.load() << ",\"queue_capacity\":" << queue_capacity
        << ",\"queue_retained\":" << pending.size() << ",\"queue_dropped\":" << dropped
        << ",\"queue_passed\":" << queue_passed << ",\"passed\":" << passed << "}\n";
    return passed ? 0 : 2;
}

int main(int argc, char** argv) {
    if (argc >= 2 && std::string(argv[1]) == "inventory") {
        adapters();
        Nvml().sample();
        check_pdh();
        check_etw();
        return 0;
    }
    if (argc >= 2 && std::string(argv[1]) == "reliability") return reliability();
    if (argc < 4 || std::string(argv[1]) != "sample") {
        std::cerr << "Usage: telemetry_probe inventory | reliability | sample pid count [nvml]\n";
        return 1;
    }
    const auto pid = static_cast<DWORD>(std::stoul(argv[2]));
    const int count = std::stoi(argv[3]);
    if (count < 1 || count > 90) return 1;
    ProcessHandle process{OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid)};
    const DWORD open_error = process.value ? ERROR_SUCCESS : GetLastError();
    std::optional<Nvml> nvml;
    if (argc == 5 && std::string(argv[4]) == "nvml") nvml.emplace();
    const auto started = std::chrono::steady_clock::now();
    for (int index = 0; index < count; ++index) {
        std::this_thread::sleep_until(started + std::chrono::seconds(index));
        system_sample(pid, process.value, open_error);
        if (nvml) nvml->sample();
    }
    FILETIME created{}, exited{}, kernel{}, user{};
    std::cout << "{\"kind\":\"observer\",\"ts_ms\":" << now_ms() << ",\"cpu_100ns\":";
    if (GetProcessTimes(GetCurrentProcess(), &created, &exited, &kernel, &user)) std::cout << ticks(kernel) + ticks(user);
    else std::cout << "null,\"cpu_error\":" << GetLastError();
    std::cout << ",\"wall_ms\":" << std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::steady_clock::now() - started).count()
        << ",\"logical_processors\":" << GetActiveProcessorCount(ALL_PROCESSOR_GROUPS);
    memory_fields(GetCurrentProcess());
    std::cout << "}\n";
}
