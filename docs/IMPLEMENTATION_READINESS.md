# M0 Architecture and Feasibility Review

Reviewed 3 December 2026. The design is feasible as a Windows monitoring MVP with partial telemetry. The M0 review and decision proposals are ready for approval. A Tauri build and live frame capture remain unverified. Approval is required before M1. The recommendations in this report are proposed decisions.

M0 was subsequently approved. This report retains the original review findings. The [implementation plan](../IMPLEMENTATION_PLAN.md#2-milestones) records the approved sequence, including the separate M1.1 gate.

## Product and MVP boundaries

**อย่าพึ่งโดนเน็ต** helps Windows players diagnose gameplay performance by combining available frame timing, CPU, memory, GPU, and network evidence in a local session timeline and report. Attach & Monitor works with a manually selected running process and requires no library profile. The optional Game Library supports a configured Launch & Monitor flow. Sessions can be stopped, reopened, diagnosed, and deleted locally. Collector status, missing data, the time range behind each finding, and confidence are visible in the UI.

The proposed Rust, Tauri 2, and TypeScript modular monolith fits that workflow. Rust owns process operations, collection, correlation, and persistence. TypeScript implements the monitoring-first Dashboard, Game Library, Sessions, and Settings, preserving the warm cream, terracotta, muted gold, and Thai typography direction. The core remains game-agnostic. Minecraft Java Edition is the first end-to-end validation target. Valorant is an external-telemetry compatibility test. Steam and another graphics/presentation path broaden validation. Mods, comparisons and snapshot galleries, cloud features, custom launcher authentication, and optimization remain deferred. The monitoring path uses documented OS and vendor interfaces and preserves ordinary gameplay and anti-cheat operation.

## Repository and host evidence

- `git status --short --branch`, `git ls-files`, `git log -1 --format='%h %s'`, `rg --files --hidden -g '!.git' -g '!.git/**'`, and `Get-ChildItem -Force -Name` showed `main` tracking `origin/main` at `1c43841` (`Initial commit`). The tracked `README.md` contains one heading. The five specifications were the only untracked files before the review. There was no frontend, Rust crate, Tauri project, build configuration, fixture, or documentation directory to migrate.
- `Get-Command` and standard installation-path checks found Node.js, npm, and a WebView2 runtime directory for version `158.0.4370.45`. `node --version` returned `v26.13.0` and `npm.cmd --version` returned `12.2.3`. The host reported x64 Windows, build `26300`, and registry display version `26H2`. `Get-CimInstance Win32_OperatingSystem` returned an access error. `rustc`, `cargo`, and `rustup` were absent from command lookup, the usual user Cargo location had no `rustc.exe`, and the common Visual Studio Build Tools and Windows SDK paths checked were absent. A build using stable `x86_64-pc-windows-msvc` remains an M1 prerequisite. Pin the tested Rust and frontend dependencies there. [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/)
- `nvidia-smi.exe --query-gpu=name,driver_version,utilization.gpu,memory.total,memory.used,temperature.gpu,power.draw --format=csv` exited `0` and returned all requested fields for an NVIDIA GeForce RTX 4060 Laptop GPU on driver `621.40`. This establishes a working vendor CLI on this host. Rust bindings, driver DLL loading, hybrid adapter mapping, and in-game capture still need verification. [NVIDIA NVML reference](https://docs.nvidia.com/deploy/nvml-api/latest/)
- `typeperf.exe -q` for `GPU Engine`, `GPU Adapter Memory`, and `GPU Process Memory` returned exit `-1073738824` and a message about Performance Log Users or elevation for each set. `Get-Counter -ListSet 'GPU Engine'` failed with `c0000bc8`. `Get-Counter -Counter '\Processor(_Total)\% Processor Time'` also failed, with `c0000bb8`. These are observations for this execution context. Native PDH access still needs testing under an ordinary interactive user. `PresentMon.exe` and `PresentMonService.exe` did not resolve via `Get-Command`. No capture or game compatibility test was run.

## Architecture assessment

Keep the modular monolith. The application layer owns session transitions, the collector supervisor manages independent workers, one writer owns session files, and analysis can run from the flushed session. This gives normal stop, process exit, and app close a common completion path. Keep game and launch identity at the application boundary so collectors can operate with a verified process identity even when the selected application has no profile.

Validate the collector contract before making it uniform. Short OS queries, blocking trace consumption, vendor library calls, and periodic network probes have different cancellation behavior. Put blocking work off the UI thread, give each worker a lifecycle and bounded queue, and define which operations can time out. Capture and file-writer failures need separate transitions. A Rust task boundary handles a returned collector error but offers limited protection from a native provider crash or an uninterruptible call. Assess vendor calls in M4 and revisit isolation only if testing establishes a need.

Make compatibility an input and output of a session. Discovery can report known prerequisites and past test evidence. Runtime collection measures current coverage and saves why a source failed or degraded. Persist those reasons so history and reports can still explain unavailable telemetry after a driver or configuration change.

## Consistency across the five specifications

| Requirement or discrepancy | Proposed resolution and milestone |
| --- | --- |
| The brief, design, architecture, plan, and AGENTS agree on a game-agnostic, monitoring-first app, optional profiles, external collection, honest missing data, and an approval gate. | Preserve these as acceptance criteria for all milestones. Use the design's wording and status labels. |
| Architecture §6.1 refers to a frame proof of concept in M0/M4. The plan assigns frame integration to M5 and assumes prior M0 validation. The current task authorizes review only. | M0 delivers the test design and prerequisite observations. After approval, run the standalone PresentMon check early alongside M1 tooling verification, with a hard integration decision before M5. Keep M4 focused on system/GPU. Record the actual validation outcome and reconcile the schedule in the plan after approval. |
| The brief targets Windows 10/11. Neither architecture nor release criteria name builds, processor architectures, or support tiers. | Use a stable Windows 11 x64 build for the first acceptance environment and retain Windows 10 x64 in the validation matrix. Decide the supported Windows 10 build/edition and servicing expectation before making a release support claim. Microsoft lists 14 October 2025 as the end of general Windows 10 Home and Pro support and describes separate LTSC lifecycles. [Microsoft Windows 10 lifecycle](https://learn.microsoft.com/en-us/lifecycle/products/windows-10-home-and-pro) |
| The brief and design describe detection without profiles, while the architecture's high-confidence example relies on a profile. The plan has no named Auto Capture milestone. | M2 scopes confidence to evidence and always provides manual selection. Default Auto Capture to off. Assign an opt-in confirmation flow to M7 if included in MVP. Decide unattended start separately since it needs eligibility and a session conflict policy. See ADR 0003. |
| The brief permits a launcher URI/command, the design calls for exact launch preview and testing, and the architecture rejects arbitrary shell execution. Launch confirmation, existing target handling, and launcher-to-game handoff remain unspecified. | M3 uses a validated direct executable or explicitly configured launcher executable with structured arguments, or an approved launcher URI form. Preview before launch. A launcher opening or a matching process name alone cannot complete attachment. Clarify what the configuration test validates and when it actually launches something. See ADR 0003. |
| Design promises an availability preview and distinguishes partial data and collector degradation. Architecture only defines session states and a list of events. | Separate session lifecycle, collector health, per-metric availability, and prior compatibility evidence. The preview can report prerequisites and prior results while untried sources remain `not_tested`. Map pending, failed, stopped, recovered, and partial results in M3 and the UI in M7. |
| Architecture lists basic IPC but the design requires timelines, history search and deletion, settings, and marks. Report export appears in Settings and is expressly optional in the diagnosis screen. | Define bounded history/timeline requests, deletion and retention actions, and settings contracts by M7. The deletion action gets confirmation. Decide the MVP status of interactive marks, arbitrary session-folder selection, export, and optional General/Advanced controls before M7. Keep export deferred unless confirmed. |
| The brief and plan require null or empty values with reasons. Architecture gives CSV values and session metadata but lacks a way to represent time-varying gaps, loss, and schema changes. | M3 documents file-level schema versions centrally in the manifest and persists failure/coverage intervals. Define atomic metadata updates, stop ordering, and recovery. M4 adds dropped-sample accounting and M7 uses gaps and nulls in charts. See ADR 0004. |
| The brief and architecture allow storage hypotheses when supported by evidence, but MVP has no storage collector. The brief needs interface throughput, while M5 details only active probes. | Exclude storage from ranked hypotheses until a real storage signal exists. Explicitly add per-interface throughput to M5 acceptance. Keep process network attribution optional and game-server latency unavailable until there is an independently reliable endpoint and an appropriate measurement method. |
| Spike thresholds agree, but the degradation metric, baseline window, confidence rules, and test ground truth are unspecified. The design has no numerical contrast target or full mapping of backend states. | M6 defines degraded performance against one primary metric with warm-up, coverage, recovery, and gap rules. A 30% FPS drop and a 30% frame-time rise are different events. Validate with known workloads and record the threshold/config version. M7 records tokens, state mapping, keyboard behavior, chart gaps, and contrast criteria. |
| M8 asks for acceptable overhead without a target, a long session without duration, and a release checklist without OS coverage or recovery tolerance. | Set CPU/RAM/disk and capture-overhead budgets against the M4/M5 baselines. Before M8 agree on soak duration, storage headroom, recovery tolerance, target machines, and release packaging. Include the brief's different graphics API or presentation path where available. Report false positives and missed detections against the controlled test conditions. |

## Windows feasibility

| Area | Feasibility, boundaries, and fallback |
| --- | --- |
| Process discovery and identity | High for same-user desktop targets. Start with Tool Help process snapshots, `GetForegroundWindow` and `GetWindowThreadProcessId`, limited-query handles, `QueryFullProcessImageNameW`, and `GetProcessTimes`. Revalidate PID plus creation time at the start and stop of observation to detect PID reuse. Parent PID, window class, and profile hints aid discovery. Treat inaccessible fields as unknown and show a manual selection flow for ambiguous or unverified targets. [Tool Help snapshots](https://learn.microsoft.com/en-us/windows/win32/api/tlhelp32/nf-tlhelp32-createtoolhelp32snapshot) · [GetProcessTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes) |
| CPU and RAM | High for host metrics via `GetSystemTimes` and `GlobalMemoryStatusEx`. Process CPU can use time deltas and process memory can use `GetProcessMemoryInfo` with minimal query access. Specify which denominator process CPU uses, how processor groups affect totals, and that working set and private bytes describe different things. Treat warm-up, stale data, terminated processes, and denied access explicitly. Add per-core PDH only where tested. [GetSystemTimes](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getsystemtimes) · [GetProcessMemoryInfo](https://learn.microsoft.com/en-us/windows/win32/api/psapi/nf-psapi-getprocessmemoryinfo) |
| Frame timing | Feasible for some Windows presentation paths. Standard-user permission and Minecraft/OpenGL coverage are the main uncertainties. Start by testing a pinned PresentMon standalone console release with an explicit PID. A controlled Direct3D target is the first positive control. PresentMon documents lower timing fidelity for some OpenGL/Vulkan metrics. Pick the semantic definition for present cadence versus displayed-frame intervals and FPS, and preserve provider labels, dropped/repeated-frame policy, stream identity, and loss. If unavailable, keep system/GPU/network collectors and render gaps. See ADR 0001. [PresentMon limitations](https://github.com/GameTechDev/PresentMon#known-issues) · [Console fields](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md) |
| GPU identity and generic counters | DXGI adapter enumeration is a strong first path. WDDM 2.x provides the basis for engine and memory measurements, with PDH availability to verify by OS, locale, driver, and permissions. Label busiest-engine or per-engine utilization without summing percentages across unrelated engines. Use separate identity, utilization, budget, and memory scopes. `IDXGIAdapter3::QueryVideoMemoryInfo` describes the calling application's usage and budget, so it cannot provide a selected game's VRAM directly. If PDH is unavailable, retain adapter identity and any usable vendor sensors. See ADR 0002. [Microsoft GPU telemetry](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/) · [DXGI memory API](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-queryvideomemoryinfo) |
| Network | Feasible for per-interface throughput from `GetIfEntry2` byte deltas and independent active probes using route selection such as `GetBestRoute2` and Windows ICMP APIs. Label the interface, target, address family, and measurement window. VPN/route change, missing gateway, timeouts, and blocked ICMP need clear states. A timeout informs that probe's loss estimate. Target RTT is missing for that attempt. Public probing requires an explicit, documented user-controlled target policy. Leave game-server latency and process attribution out of the default path. [GetIfEntry2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getifentry2) · [GetBestRoute2](https://learn.microsoft.com/en-us/windows/win32/api/netioapi/nf-netioapi-getbestroute2) · [Windows ICMP](https://learn.microsoft.com/en-us/windows/win32/api/icmpapi/nf-icmpapi-icmpsendecho2ex) |
| Tauri and Windows permissions | Feasible with a bundled local WebView, a single explicitly scoped app window, minimal plugin permissions, and typed Rust commands. Tauri's default allows app commands registered with `invoke_handler` from all app windows/webviews unless command permissions are declared in the application manifest. Explicitly scope commands as well as plugin access and test denial. Keep file, process, and network operations behind typed Rust use cases. OS authorization applies independently of Tauri capabilities. [Tauri capabilities](https://v2.tauri.app/security/capabilities/) · [Tauri permissions](https://v2.tauri.app/security/permissions/) |

## Highest technical risks

- **Frame capture under ordinary user permissions.** ETW session control is permission-gated and provider constraints vary. Degrade to an independently instrumented session with an explicit frame-capture reason. M5 still requires frame data on at least one validated game. If a standard-user launch cannot meet that criterion, bring the capture packaging choice or the milestone acceptance criterion back for approval. [ETW StartTrace permissions](https://learn.microsoft.com/en-us/windows/win32/api/evntrace/nf-evntrace-starttracew)
- **Misattribution on hybrid GPUs and launcher handoffs.** A machine can report valid metrics from an unrelated GPU or similarly named process. Test adapter mapping and process lifetime identity before interpreting these metrics as evidence about the selected game.
- **False diagnosis after sparse, delayed, or dropped samples.** Use coverage thresholds, timestamp alignment, and explicit loss accounting before correlating sources. Probe loss alone supports a hypothesis about the measured network path. Frame degradation requires frame evidence.
- **Incomplete sessions after writer failure or abrupt closure.** Define stop, atomic publish, and recovery before introducing high-rate telemetry. Test bounded writer pressure, interrupted files, and repeated stop before using session history as the release acceptance signal.

## Proposed repository structure

Add directories only as their milestones need them. Keep one frontend package and one Rust application crate. Provider wrappers live with their collectors. Runtime sessions and profiles live in per-user application data so development and packaged builds share the same storage model.

```text
docs/
  IMPLEMENTATION_READINESS.md
  ADR/
  DATA_CONTRACT.md                 # M3 onward
  TEST_PLAN.md                     # after approval, as validation begins
src/                              # M1 onward
  app/                            # routing and shell
  screens/
  components/
  services/                       # typed command and event client
  types/
  styles/                         # design tokens and shared styles
src-tauri/                        # M1 onward
  capabilities/
  src/
    commands/
    application/
    detection/
    launch/
    session/
    collectors/                   # system, gpu, frame, network as each lands
    analysis/
    storage/
    models/
  tests/                          # Rust integration fixtures and scenarios
```

Keep versioned threshold defaults with the Rust-owned configuration when M6 adds them. Use sanitized deterministic fixtures for testing and document how they differ from captured sessions.

## Proof-of-concept checks proposed in M0

| Check | Method and decision criterion |
| --- | --- |
| Tauri and Rust | In M1 check `rustc -Vv`, `cargo -V`, `rustup show active-toolchain`, MSVC and Windows SDK discovery, and the WebView2 runtime on a supported Windows test machine. Build and launch a minimal window with an ordinary user account. Verify an allowed typed command and a denied unauthorised command/window. Record exact versions and errors. |
| Frame permissions and fidelity | On approved test machines use a pinned standalone PresentMon binary with ordinary user permissions and capture by PID for a short controlled Direct3D workload, then Minecraft Java Edition. Record OS build, game/runtime version, driver, API, PresentMon version, exit/result, output coverage and columns, frame stream selection, and timing jumps or drops. Check clean start/stop, app exit, and denied or no-event paths. Mark restricted targets explicitly. Use Valorant only for permitted external telemetry validation on the M8 matrix. |
| Process access and launch identity | Compare ordinary same-user and inaccessible targets using standard process metadata on test applications. Exercise process exit, stale selection/PID reuse, two identically named targets, a launcher that exits or hands off, and a preexisting game. The selected identity is verified or the user gets a specific reason and selection path. |
| GPU sources | Check DXGI enumeration, native PDH and driver-supplied read-only provider queries on available NVIDIA, AMD, and Intel hardware, ideally including hybrid graphics. Record metric source and scope, adapter mapping, driver/WDDM versions, standard-user failures and cleanup. Compare a known workload against Task Manager and the vendor CLI where available. One absent vendor DLL or a denied counter leaves the remaining metrics usable. |
| Network labels and clock alignment | Compare the selected route and interface counters against known traffic, including a VPN or route change. On a controlled lab link, check probe timeout, no gateway, and impaired path semantics. Verify QPC-to-UTC alignment, frame interval precision, and behavior during a wall-clock change or suspend/resume using fixture inputs. |
| Failure isolation and storage | With synthetic high-rate frames and a slow writer, measure queue bounds, drops, and UI snapshot rate. Inject a collector failure and a storage failure separately. Check user stop, process exit, repeated stop, and abnormal app closure. Completed data remains readable, incomplete coverage is visible, and unrelated collectors continue after an isolated collector failure. |

## Implementation sequence after approval

| Milestone | Scope and first acceptance signal |
| --- | --- |
| M1 | Establish the Windows toolchain, app shell and routes, Rust app state and errors, logging, and explicit command permissions. An ordinary user can build and open the app and invoke a permitted command. Record the standalone frame PoC result when the test environment is available. |
| M2 | Add process discovery, stable target identity and manual selection, then optional versioned profile CRUD and capability placeholders. Ambiguous and inaccessible targets produce intelligible outcomes. |
| M3 | Add the session state machine, Attach and configured Launch flows, then metadata, lifecycle marks, cancellation, and recovery semantics. Launch timeout, manual stop, and game exit leave coherent session records. |
| M4 | Add host/process CPU and RAM, DXGI and best-effort GPU metrics, collector supervision and bounded buffered writes. Show provider failure isolation and measure overhead. |
| M5 | Confirm the frame approach from the PoC and integrate the selected provider. Add interface throughput and labelled gateway/internet probes. Validate frame data for a game and exercise unavailable capture with other collectors running. Revisit the milestone gate if that game capture criterion is unmet. |
| M6 | Align timelines, implement configurable thresholds and hypotheses with measured coverage, and write versioned evidence reports. Verify sparse input, missing sources, and threshold boundaries. |
| M7 | Complete the specified screens, history and data management, bounded timeline loading, gap rendering, and accessible states. Connect the approved Auto Capture scope here. |
| M8 | Run Windows, game, and graphics-path validation, controlled load cases, and soak/recovery tests. Check permissions and packaged prerequisites, and publish collector-specific compatibility with test context. |

## Approval gate and decision proposals

There are no questions blocking the M0 review itself. M1 is pending user approval and will start with toolchain verification. Frame hardware coverage, redistribution of selected binaries, GPU access under a standard interactive user, release target builds, and performance budgets remain open at their stated milestones. No packages were installed, no ETW sessions were started, and no application builds or tests were run.

- [ADR 0001: PresentMon capture and Windows trace permissions](ADR/0001-frame-capture.md)
- [ADR 0002: GPU telemetry sources and vendor runtimes](ADR/0002-gpu-providers.md)
- [ADR 0003: Process identity, launch, and Auto Capture](ADR/0003-process-identity-and-launch.md)
- [ADR 0004: Session persistence, sampling, and Tauri IPC](ADR/0004-session-data-and-ipc.md)
