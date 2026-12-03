# อย่าพึ่งโดนเน็ต — Architecture

**Platform:** Windows 11 x64 primary validation, Windows 10 best-effort compatibility  
**Stack:** Rust + Tauri 2 + TypeScript  
**Architecture style:** Modular monolith  
**Status:** Proposed architecture; validate feasibility during M0

---

## 1. Architectural Goals

- Keep universal telemetry independent from game identity.
- Isolate collectors so one failure does not stop other collectors.
- Use external, documented telemetry sources only.
- Keep high-frequency collection and persistence in Rust.
- Send compact UI snapshots/events rather than raw frame-by-frame streams.
- Version all persisted contracts.
- Make capabilities and limitations explicit.

## 2. High-Level Architecture

```mermaid
flowchart TD
    UI["Tauri UI (TypeScript)"]
    Commands["Tauri Commands / Events"]
    App["Application Services"]
    Detection["Game & Process Detection"]
    Library["Game Library / Profiles"]
    Launch["Launch Coordinator"]
    Session["Session Manager"]
    Collectors["Collector Supervisor"]
    Frame["Frame Collector (PresentMon / ETW)"]
    System["System / Process Collector"]
    GPU["GPU Provider Manager"]
    Network["Network Collector"]
    Analysis["Timeline & Diagnosis Engine"]
    Storage["Session Storage"]
    Report["Report Builder"]

    UI <--> Commands
    Commands <--> App
    App <--> Detection
    App <--> Library
    App <--> Launch
    App <--> Session
    Session --> Collectors
    Collectors --> Frame
    Collectors --> System
    Collectors --> GPU
    Collectors --> Network
    Collectors --> Storage
    Storage --> Analysis
    Analysis --> Report
    Report --> Storage
    Report --> UI
```

## 3. Layer Responsibilities

### Presentation
- Tauri 2 frontend.
- TypeScript UI state and charts.
- No direct OS collection logic.
- No diagnosis calculations duplicated in the frontend.

### Application
- Commands/use cases.
- Session lifecycle orchestration.
- Game profile management.
- Launch workflow.
- Compatibility aggregation.
- UI event publishing.

### Detection and Launch
- Process enumeration and metadata.
- Foreground window association.
- Parent/child process relationship.
- Manual process selection.
- Configured launcher/executable invocation.
- Process start/exit observation.
- Never inspect process memory.

### Collection
- Independent collectors for frame, system, GPU, and network.
- Shared timestamp conventions.
- Health reporting and capability reporting.
- Cancellation and graceful shutdown.

### Analysis
- Timeline alignment.
- Spike/stutter detection.
- Correlation with system/GPU/network telemetry.
- Root-cause hypotheses and confidence.
- Report generation.

### Storage
- Session directory management.
- Per-user application data for local-first profiles and sessions.
- Buffered CSV/JSON writers.
- Schema versioning and migration strategy.
- Recovery and integrity checks.

## 4. Suggested Repository Structure

```text
/
├─ AGENTS.md
├─ PROJECT_BRIEF.md
├─ PROJECT_DESIGN.md
├─ ARCHITECTURE.md
├─ IMPLEMENTATION_PLAN.md
├─ docs/
│  ├─ DATA_CONTRACT.md
│  ├─ TEST_PLAN.md
│  └─ ADR/
├─ src/
│  ├─ app/
│  ├─ components/
│  ├─ screens/
│  ├─ services/
│  ├─ types/
│  └─ styles/
├─ src-tauri/
│  ├─ src/
│  │  ├─ commands/
│  │  ├─ application/
│  │  ├─ detection/
│  │  ├─ launch/
│  │  ├─ session/
│  │  ├─ collectors/
│  │  │  ├─ frame/
│  │  │  ├─ system/
│  │  │  ├─ gpu/
│  │  │  │  ├─ provider/
│  │  │  │  ├─ nvidia/
│  │  │  │  ├─ amd/
│  │  │  │  └─ intel/
│  │  │  └─ network/
│  │  ├─ analysis/
│  │  ├─ storage/
│  │  ├─ models/
│  │  └─ config/
│  └─ capabilities/
├─ config/
│  └─ thresholds.json
└─ tests/
```

Codex may refine the structure after inspecting the repository, but must document significant deviations.

## 5. Runtime Model

The MVP supports a single active monitoring session. Auto Capture defaults to disabled. Windows starts the app under the invoking user's privileges, without automatic administrator elevation.

### Collector interface

Use a common conceptual contract:

```rust
trait Collector {
    fn id(&self) -> &'static str;
    async fn start(&mut self, context: CollectorContext) -> Result<()>;
    async fn stop(&mut self) -> Result<()>;
    fn health(&self) -> CollectorHealth;
    fn capabilities(&self) -> Vec<MetricCapability>;
}
```

This is illustrative; adapt to the selected async trait approach and Rust version.

Requirements:
- Each collector has independent lifecycle and health.
- Use cancellation tokens or equivalent cooperative shutdown.
- Use bounded channels to prevent unbounded memory growth.
- Define overflow behavior (drop, aggregate, or backpressure) per data type.
- Buffer writes and flush on stop.
- Report collector errors to the session without crashing the app.
- Do not block the UI thread.
- Start system telemetry at approximately 1 Hz. Frame events arrive as the provider makes them available. Set an initial average overhead target around 3% of host CPU capacity, subject to measurement with the methodology in the [implementation plan](IMPLEMENTATION_PLAN.md#m11--telemetry-feasibility-proof-of-concept).

## 6. Telemetry Providers

### 6.0 Foundation and feasibility gates

**M1 — Application Foundation.** Verify the Windows toolchain with a disposable Tauri 2 build and launch before scaffolding. The repository foundation establishes the typed command boundary, scoped permissions, app state, logging, and the TypeScript navigation shell. Local storage and collector contracts guide the design. Runtime session handling and Windows collectors arrive in their later milestones.

**M1.1 — Telemetry Feasibility Proof of Concept.** Run after M1 and after explicit approval. Use a standalone test harness. Attempt standard-user PresentMon/ETW on a controlled Direct3D workload and Minecraft Java, compare PDH with documented Windows system and process APIs, and verify DXGI adapter detection and NVIDIA telemetry on the development machine. Record AMD ADLX and Intel IGCL feasibility and fallback paths separately. Exercise failure isolation using independent collector lifecycles and bounded buffers. Document supported alternatives when a provider is denied, unsupported or absent. Use the evidence in M4 and M5. See the [M1.1 execution plan](IMPLEMENTATION_PLAN.md#m11--telemetry-feasibility-proof-of-concept).

M1.1 found PresentMon and native ETW session startup unavailable on the ordinary user token tested. System and process sampling continued through both capture failures. DXGI and native system APIs worked. PDH succeeded in the desktop context and failed in the sandbox. NVML and ADLX returned actual device metrics with provider-specific limitations. Intel IGCL remains untested. See the [M1.1 evidence and provider recommendations](docs/TELEMETRY_FEASIBILITY_REPORT.md).

M2 uses a Windows process snapshot, minimal query handles, and PID plus creation time for identity. A separate detection function scores profile path/name matches and visible-window evidence. It does not grant a game label to an arbitrary foreground window. Profiles persist as schema-versioned JSON in per-user application data with serialized mutations and a write-through file replacement. The main WebView alone has explicit permissions for discovery, identity validation, profile CRUD and compatibility queries.

M2 confidence is deterministic: an exact configured path plus a visible window and verified creation time is `high`; an exact path or a configured name with a visible window and verified creation time is `medium`; a configured name without a visible window or missing creation time is `low`. Multiple matching profiles or `javaw.exe` matched only by executable name are `ambiguous`. Foreground and parent PID are displayed as evidence but do not independently classify a process as a game. Any process can be selected manually after PID and creation time are revalidated. The process list contains nullable path, creation time, window title, and Windows error codes; it does not persist unrelated window titles. Profiles use v1 JSON with UUID identifiers, structured arguments, launch method, detection rules, `auto_capture: false`, and UTC epoch millisecond timestamps. Launcher execution, URI policy, and session persistence remain M3 decisions.

Future collectors use a shared telemetry validation layer. It will normalize units, reject non-finite or implausible values, verify timestamps and freshness, retain PID plus creation time and adapter LUID attribution, and preserve provider provenance and missing-data reasons. Quality states are `valid`, `missing`, `invalid`, `stale`, `unsupported`, and `unverified`. M4 begins implementation alongside actual collectors. M4.1 resolves frame permission and provider questions before M5.

### 6.1 Frame Capture
- Evaluate PresentMon SDK/service and ETW integration.
- Use M1.1 to verify capture permissions and output before selecting the M5 integration path.
- The tested standard-user configuration requires an explicit unavailable frame state. Capture coverage, renderer-specific fidelity, and relative frame timing remain acceptance checks on a configuration where trace startup is supported.
- Capture presentation/frame timing only through supported external tracing.
- Do not use injected hooks or in-process instrumentation.
- Treat unsupported games/APIs/permissions as limited or unavailable.
- Record source/provider version and capture coverage.

### 6.2 System and Process
Use documented Windows performance and process APIs for:
- CPU usage (system and process where feasible).
- Physical memory and process memory counters.
- Process identity, PID, executable path, start/exit time.
- Process tree metadata.
Do not read process memory contents.

Use `GetSystemTimes`, `GlobalMemoryStatusEx`, `GetProcessTimes` and `GetProcessMemoryInfo` as the initial CPU/RAM sources. Limited-query process handles and lifetime identity were sufficient for the two M1.1 targets. Gate optional PDH data on successful query and valid samples in the current context.

### 6.3 GPU Provider Abstraction
Define a provider interface and normalize metrics into a common model:
- Adapter identity and vendor.
- GPU utilization.
- Dedicated/shared memory where available.
- Temperature, clock, power, throttling where available.

Potential providers:
- NVIDIA: NVML where supported.
- AMD: ADLX where supported.
- Intel: Windows GPU Engine counters and supported Intel/vendor interfaces.
- Generic fallback: Windows-supported counters when vendor APIs are absent.

Do not promise identical metrics across vendors or hardware. Separate adapter detection from sensor availability. Validate SDK licensing, packaging, driver compatibility, and Rust FFI safety before selecting final bindings.

The M1.1 host exposed duplicate AMD vendor/device IDs with distinct DXGI LUIDs. Keep provider-to-adapter attribution explicit and withhold ambiguous mappings. Validate NVML power values before use, and treat AMD ADLX shutdown as unresolved until repeated read/terminate checks pass. DXGI and validated PDH counters provide the fallback for those paths.

### 6.4 Network
- Measure local gateway latency only when a gateway can be identified.
- Measure internet probe latency to a configured/reliable public target.
- Measure packet loss only for the specific probe and time window.
- Process-level network attribution only when supported by documented OS tracing/interfaces.
- Game-server latency only when a reliable endpoint is known and probing is appropriate.
- Never label router ping as game-server ping.
- Do not intercept, decrypt, or modify game traffic.

## 7. Game Detection and Identity

Detection evidence may include:
- Executable path and file metadata.
- Process name.
- Foreground window title/class.
- Parent/child process relationships.
- User-created profile matching rules.

Use a confidence model:
- High: multiple independent signals match a configured profile.
- Medium: one strong signal or multiple weak signals.
- Low/ambiguous: insufficient or conflicting signals.

The exact scoring model must be documented and tested. Always allow manual selection. Do not assume a process name uniquely identifies a game (e.g., `javaw.exe`).

## 8. Game Profiles and Launching

Persist user profiles separately from session data. Example schema:

```json
{
  "schema_version": 1,
  "id": "user-defined-id",
  "display_name": "Example Game",
  "launch": {
    "method": "direct_executable",
    "executable": "C:/Games/Example/game.exe",
    "arguments": []
  },
  "detection": {
    "process_names": ["game.exe"],
    "executable_path": null
  },
  "monitoring": {
    "auto_capture": false
  }
}
```

Rules:
- Validate path and launch method.
- Show user what will be launched.
- Do not store credentials.
- Do not silently execute arbitrary commands.
- Manual launch and Attach & Monitor must remain available.
- Launching a launcher does not prove the game has started; wait for target process detection.
- Confirm that the actual game process matches the expected identity before beginning gameplay capture. Request manual selection if a handoff remains ambiguous.
- Use a configurable timeout and report launch failure clearly.

## 9. Session Lifecycle

States:
- `idle`
- `preparing`
- `waiting_for_process`
- `monitoring`
- `stopping`
- `analyzing`
- `completed`
- `failed`
- `interrupted`

Lifecycle:
1. Validate request and target.
2. Create session metadata.
3. Initialize collectors and record capabilities.
4. For Launch & Monitor, launch configured target and wait for process.
5. Start/confirm collection when target is identified.
6. Publish compact snapshots to UI.
7. Stop on user request or configured process exit behavior.
8. Stop collectors and flush writers.
9. Run analysis and create report.
10. Mark session completed or failed with an explicit reason.

A failed launch is recorded as failed. On restart after an unclean stop, preserve recoverable samples and explicitly mark the session as `interrupted`, with a reason and the observed coverage where known.

## 10. Tauri IPC

Implemented through M2 (each permission scoped to the bundled `main` WebView):
- `get_app_status`
- `list_running_processes`
- `discover_game_processes`
- `validate_process_identity`
- `get_game_profiles`
- `get_game_profile`
- `validate_game_profile`
- `create_game_profile`
- `update_game_profile`
- `delete_game_profile`
- `get_compatibility_status`

Planned for later milestones:
- `start_attach_session`
- `start_launch_session`
- `stop_session`
- `get_session_status`
- `get_session_history`
- `get_session_report`

Use events for low-rate state updates:
- `session:state_changed`
- `telemetry:snapshot`
- `collector:status_changed`
- `game:detected`
- `analysis:completed`
- `app:error`

Aggregate telemetry snapshots at approximately 1 Hz initially and keep raw frame data in Rust/storage. Tune the update rate based on profiling. Scope application commands explicitly in the app manifest and grant access to the intended local window through Tauri capabilities.

The M1 implementation exposes `get_app_status` to the local `main` WebView. Its payload carries `app_version`, `session_state` (initially `idle`) and `auto_capture_enabled`. Typed errors carry `code` and `message`, which also define the future `app:error` payload. M1 reports startup and command errors through the request/response path. Rust logs foundation startup to the per-user Tauri log directory and console. The frontend renders connection state and routes locally and has no diagnostic or operating-system collection logic.

## 11. Data Contracts

All persisted files include a schema version where applicable. Common timestamp:
- `ts_ms`: UTC Unix epoch milliseconds (integer).

Suggested session directory:

```text
sessions/
└─ <session_id>/
   ├─ session.json
   ├─ frames.csv
   ├─ system.csv
   ├─ gpu.csv
   ├─ network.csv
   ├─ marks.csv
   └─ report.json
```

`mods.json` is optional and deferred.

### session.json
Include:
- schema_version
- session_id
- app_version
- start_ts_ms / end_ts_ms
- session_state
- game identity (nullable)
- target process metadata (nullable)
- launch mode
- OS and hardware summary
- collector capabilities and versions
- sampling configuration
- failure/degradation notes

### CSV records
- Every row includes `ts_ms`.
- Use stable column names and documented units.
- Missing values are empty/null, never zero.
- Include source/provider metadata in session metadata.
- Document sampling interval and aggregation.

### report.json
Include:
- schema_version
- session_id
- summary
- telemetry coverage
- detected events
- hypotheses (category, confidence, evidence, caveats)
- missing-data notes
- threshold/config version

### Network labels
Use explicit fields such as:
- `gateway_rtt_ms`
- `internet_probe_rtt_ms`
- `probe_packet_loss_pct`
- `process_network_bytes_sent`
- `process_network_bytes_received`
Never use a generic `ping_ms` without target identity.

## 12. Analysis Design

### Spike detection
Use configurable thresholds and robust rolling baseline. Initial heuristic from brief:
- frame time > 2× rolling baseline and >20 ms.
- recurring stutter >=3 spikes/minute.
- sustained degradation >=30% for >5 seconds.

Record:
- baseline window and calculation.
- event start/end.
- peak frame time.
- count and severity.
- associated system/GPU/network evidence.

### Root-cause hypotheses
Possible categories:
- CPU limitation/contention.
- GPU saturation.
- Memory pressure.
- Network instability.
- Storage/asset loading (only when evidence exists).
- Unknown/insufficient evidence.

Do not infer CPU bottleneck from low GPU utilization alone. Compare frame time, GPU busy/presentation metrics where available, CPU load, and context. Use confidence labels and explain uncertainty.

## 13. Security and Privacy

- Tauri capabilities must follow least privilege.
- Do not request Administrator privileges by default.
- No game memory access, injection, hooks, overlays, process tampering, or anti-cheat bypass.
- Do not collect credentials or chat.
- Validate user-controlled paths and arguments.
- Avoid shell command concatenation; use structured process invocation.
- Protect session files from path traversal.
- Keep local storage as default.
- Log errors without secrets or unnecessary personal data.

## 14. Testing Strategy

Unit tests:
- Session state transitions.
- Game profile validation.
- Detection confidence.
- Timestamp and schema serialization.
- Spike detection.
- Diagnosis confidence and insufficient-data behavior.

Integration tests:
- Collector start/stop.
- Collector failure isolation.
- Session flush and reopen.
- Launch timeout and process exit.
- Tauri command validation.

Manual test matrix:
- Minecraft Java.
- Valorant (non-invasive compatibility test only).
- Steam-launched game.
- Normal gameplay.
- CPU contention.
- Memory pressure.
- GPU load.
- Controlled network impairment.
- Collector unavailable / ETW failure.
- App closed during session (recovery behavior).

## 15. Architecture Decision Records

Create `docs/ADR/` and record decisions for:
- PresentMon integration method.
- GPU provider strategy and SDK licensing.
- Process identity confidence.
- Session storage format.
- Sampling and buffering strategy.
- Tauri event update frequency.
- Auto Capture defaults.
