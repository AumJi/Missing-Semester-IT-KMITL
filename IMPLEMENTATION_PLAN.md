# อย่าพึ่งโดนเน็ต — Implementation Plan

**Goal:** Deliver a safe, useful Windows MVP before expanding game-specific features.  
**Stack:** Rust + Tauri 2 + TypeScript  
**Method:** Milestone-based implementation with user approval gates.

---

## 1. Delivery Strategy

Build a modular monolith. Validate uncertain Windows telemetry sources early. Do not build every feature at once. Each milestone must end with:
- Working build.
- Automated tests appropriate to the milestone.
- Manual verification notes.
- Updated documentation.
- Known limitations and next-step proposal.

Do not claim a feature is supported until it has been tested.

## 2. Milestones

### M0 — Repository and Feasibility Review (No product implementation)
Status: Approved. See the [M0 readiness report](docs/IMPLEMENTATION_READINESS.md) for historical findings.

Tasks:
- Inspect repository and current files.
- Read `AGENTS.md`, `PROJECT_BRIEF.md`, `PROJECT_DESIGN.md`, and `ARCHITECTURE.md`.
- Identify existing code, constraints, inconsistencies, and missing decisions.
- Confirm Tauri 2 and Rust toolchain compatibility.
- Investigate PresentMon/ETW integration options and licensing.
- Investigate NVML, ADLX, and Intel telemetry packaging/FFI requirements.
- Define a small proof-of-concept plan for uncertain APIs.
- Produce `docs/IMPLEMENTATION_READINESS.md` and ADR proposals.

Exit criteria:
- Architecture and risks reviewed.
- Proposed repository structure agreed.
- Telemetry feasibility and fallback plan documented.
- User approval received before implementation.

### M1 — Application Foundation
Status: Complete. The pre-scaffolding smoke test and standalone application both passed on the primary Windows x64 validation host. M1.1 awaits explicit approval.

Tasks:
- Verify Rust, Cargo, MSVC x64/x86 Build Tools, Windows SDK, Node.js and WebView2. Report any missing prerequisites with installation instructions. Obtain approval before agent-driven system installation or configuration changes.
- Once the tools are available, successfully build and open a disposable minimal Tauri 2 application on Windows x64 with an ordinary user account before scaffolding in the repository.
- Establish the Rust, Tauri 2 and TypeScript shell. Add keyboard-accessible navigation for Dashboard, Game Library, Sessions and Settings using the visual direction in `PROJECT_DESIGN.md`.
- Add Rust application state and error model.
- Configure tracing/logging.
- Define typed command/event contracts.
- Scope app command permissions to the intended bundled local window, with minimal Tauri capabilities and plugins.
- Add CI/local scripts and formatting/linting.

Exit criteria:
- The prerequisite smoke app and the repository application both build and launch on Windows 11 x64. Windows 10 is best-effort compatibility.
- The shell routes work and the intended frontend can invoke a typed Rust test command. Rust errors are surfaced cleanly and UI states display genuine data availability.
- Command access is explicitly scoped, and the app runs without automatic administrator elevation.
- Relevant formatting, lint, type checks, tests, builds and launch outcomes are recorded. Stop for user approval before M1.1.

#### M1 verification record

- The x64 host reported Windows build `26300`. Rust and Cargo `1.100.1` used `stable-x86_64-pc-windows-msvc`. VS Build Tools `18.12.1` supplied MSVC toolset `14.52.37025` and the Windows SDK `10.0.26100.0` resource compiler and x64 import libraries. The installed versions were Node.js `26.13.0`, npm `12.2.3`, and WebView2 `158.0.4370.45`.
- The official `create-tauri-app` `4.7.5` Vanilla TypeScript template ran outside the repository with Tauri `2.13.0`. `npm.cmd run tauri dev` and `npm.cmd run tauri build -- --no-bundle` succeeded. Native accessibility inspection found “Welcome to Tauri” in both WebViews, and both Windows process tokens reported `elevated=False`.
- The repository passed the frontend lint, type check and production asset build. `cargo fmt --check` and Clippy with `-D warnings` passed. Both Rust tests passed. They covered the typed local-data error and the real application manifest allowing the local main WebView while denying another window and a remote origin.
- The repository's `npm.cmd run tauri build -- --no-bundle` succeeded. Native accessibility inspection confirmed the four screen routes, the idle Dashboard state, `Not Tested` telemetry, the disabled Start Monitoring action, and Settings showing the connected backend, app version `0.1.0`, and Auto Capture Off. The application process reported `elevated=False` and exited with code `0` after its window closed. The Dashboard screenshot was captured from that executable.
- Windows 10 and installer bundles remain unverified. The Windows CI workflow is defined and the checks were run locally. Hosted CI results are pending a repository run. The next approval gate is M1.1.

### M1.1 — Telemetry Feasibility Proof of Concept

Status: Completed and accepted. The [telemetry feasibility report](docs/TELEMETRY_FEASIBILITY_REPORT.md) records measured results and capability blockers. The PoC is isolated under `experiments/m1-1`. M2 was subsequently approved and implemented.

| Check | Procedure and evidence |
| --- | --- |
| PresentMon and ETW permissions | Use a pinned official PresentMon release in an ordinary user session with elevation options disabled. Record OS and driver builds, collector version, effective privilege and existing group context, outcome, and cleanup. An access denial is a measured result. Keep unrelated collectors available and record frame availability with its reason. |
| Controlled Direct3D capture | Target the PID of an approved workload with an identifiable presentation stream. Compare start/stop activity to the source output and record frame coverage, timestamp units, stream selection, dropped or lost events, and permission/no-event behavior. |
| Minecraft Java capture | Confirm the actual Java game PID, record game and Java versions, driver and presentation path, and repeat the live capture test. Record timing fidelity, available metrics and limitations independently of the Direct3D result. |
| Windows system sources | Check Windows Performance Counters through PDH in the same ordinary user context. Compare the result with documented `GetSystemTimes`, `GetProcessTimes`, `GlobalMemoryStatusEx` and `GetProcessMemoryInfo` queries using minimum access. Report sample cadence, units, warm-up, and the supported fallback for a denied or absent counter. |
| GPU adapter detection | Enumerate adapters with DXGI. Record adapter identity, driver, WDDM, and mapping to an available Windows counter or vendor device, including a hybrid configuration where available. Keep adapter identity visible if utilization or sensor data is missing. |
| NVIDIA on the development machine | Record the current GPU and driver, then confirm the supported read-only NVML queries in addition to the prior NVIDIA CLI observation. Record availability independently per sensor and test behavior when the runtime is absent or a query is unsupported. |
| AMD and Intel feasibility | Review driver-supplied AMD ADLX and Intel IGCL requirements, SDK terms, FFI constraints and available hardware. Exercise vendors on matching hardware if available. Use Windows adapter identity and validated Windows counters where possible, leave unsupported sensors unavailable, and mark any hardware path without a test as `not_tested`. |
| Collector failure isolation | In the isolated harness, make a collector deny access, return an error or produce no samples while another collector continues. Verify bounded buffering, continued sampling, independent health status, and clean cancellation and flush. |

Exit criteria:
- Each check has an observed result or a recorded blocker and a supported fallback. AMD and Intel results are recorded independently of NVIDIA.
- The Direct3D and Minecraft attempts document coverage, permission status and capture output separately. Capture under normal permissions remains the target. Document restrictions and advance the M5 integration choice for approval if evidence warrants a change.
- Document a baseline for the initial CPU budget using repeated paired measurements with the same workload and capture settings. Compare workload alone with workload plus monitor and include desktop WebView and any capture helper. Measure summed process CPU-time delta divided by wall time and the logical CPU count as a share of host capacity. Record duration, warm-up, hardware, OS/driver, settings, mean and run-to-run range. Use the result to assess the initial target of around 3% average host CPU.

#### M1.1 verification record

- PresentMon console `2.3.1` failed before capture for the controlled Direct3D workload and for Minecraft Java `26.3` under the non-elevated desktop token. Native `StartTraceW` independently returned `ERROR_ACCESS_DENIED`. The D3D reference stream and independent CPU/RAM samples were saved. PresentMon frame metrics and runtime OpenGL confirmation remain unverified.
- Native CPU/RAM and process metrics, DXGI enumeration, desktop PDH, and selected NVML and ADLX metrics were observed. PDH failed in the sandbox when the same desktop checks succeeded. NVML power plausibility and ADLX metrics shutdown remain open. Intel IGCL is `not_tested`.
- The PoC passed the independent collector startup, simulated failure, timeout, cooperative cancellation, and four-slot overflow accounting tests. Two monitored D3D11 runs measured mean probe CPU at approximately `0.033%` of host capacity and peak working set `30.83 MiB`. The full WebView/capture/persistence budget remains open.

### M2 — Process Discovery and Game Library
Status: Implemented; see [M2 implementation report](docs/M2_IMPLEMENTATION_REPORT.md) for build, test, runtime evidence, and limitations. Process identity uses PID plus creation time. Profile CRUD, capability statuses, and manual selection belong to this milestone. M3 remains gated.
Tasks:
- Implement process enumeration using documented Windows APIs.
- Capture safe process metadata (PID, name, executable path where permitted, start time).
- Implement foreground window association.
- Implement process-tree metadata where supported.
- Build candidate detection and confidence model.
- Add manual process selection.
- Add Game Library CRUD and versioned profile storage.
- Add compatibility UI skeleton.

Exit criteria:
- Detect running test applications.
- User can manually select a process.
- User can add/edit/remove a game profile.
- Ambiguous detection is not silently treated as certain.
- No process memory access.

### M2.1B — Figma UI Redesign Implementation
Status: Implemented; see [M2.1B implementation report](docs/M2_1B_REDESIGN_IMPLEMENTATION_REPORT.md). This milestone changes the frontend visual shell only. Rust commands, Tauri capabilities, process identity, Game Library persistence, compatibility evidence, and M3-disabled behavior remain unchanged.
Tasks:
- Implement the Figma-derived horizontal application header and semantic CSS tokens.
- Keep the four approved functional routes and redesign Dashboard, Game Library, Sessions, and Settings states.
- Add responsive layouts for the validated Windows viewport sizes, keyboard focus treatment, live status semantics, and reduced-motion support.
- Preserve honest unavailable, historical, loading, empty, and error states without copying Figma sample telemetry.

Exit criteria:
- TypeScript lint/typecheck/build and Tauri release build pass.
- Rust formatting, clippy, and tests remain green; no backend contract changes are required.
- Runtime launch remains non-elevated and M3 monitoring/launch actions remain disabled.

### M3 — Session Manager and Launch Workflows
Tasks:
- Implement session state machine.
- Implement Attach & Monitor session creation.
- Implement configured direct executable launch.
- Add configurable launcher invocation only through explicit user configuration.
- Wait for target process detection after launch.
- Handle launch timeout, process exit, cancellation, and manual stop.
- Persist session metadata and lifecycle events.

Exit criteria:
- Attach session starts and stops correctly.
- Launch session detects target process before claiming gameplay capture.
- Failed launch is marked failed, not completed.
- User can stop safely.

### M4 — Universal System and GPU Telemetry
Tasks:
- Implement CPU and memory collector.
- Implement process CPU/memory metrics where supported.
- Implement GPU adapter detection.
- Add provider abstraction.
- Prototype NVIDIA NVML, AMD ADLX, and Intel/Windows GPU Engine telemetry.
- Record per-metric capability and provider health.
- Add bounded channels and buffered persistence.

Exit criteria:
- System metrics collected and timestamped.
- GPU adapter identified.
- Available GPU metrics collected; unavailable metrics explicitly null with reasons.
- Collector failure does not stop other collectors.
- Sampling overhead measured and documented.

### M4.1 — Frame Capture Permission and Provider Validation
Status: Planned. Requires separate approval after M4.

Tasks:
- Review documented ETW permission requirements and the applicability of Performance Log Users without changing Windows settings during this planning stage.
- Evaluate PresentMon service architecture, least-privilege deployment, and supported external frame capture alternatives.
- Re-test Direct3D 11 and Minecraft Java under an approved permission model. Confirm the Minecraft graphics backend through F3 `system_specs`.
- Validate PID and swap-chain attribution, timestamp meaning, frame coverage, and graceful fallback when capture is unavailable.

Exit criteria:
- A documented provider and permission decision precedes M5 integration.
- Capture claims include measured coverage and the test environment. Unavailable frame data has an explicit reason while other collectors continue.
- Any permission or service change receives separate explicit approval.

### M5 — Frame and Network Telemetry
M4.1 provides the permission and provider decision before this integration.
Tasks:
- Integrate the PresentMon/ETW approach selected after the M1.1 checks.
- Capture frame timing where supported.
- Implement graceful unavailable/limited state when capture fails.
- Implement per-interface throughput and gateway and internet probe measurements.
- Add optional process-level network attribution only if supported by documented interfaces.
- Use explicit target labels for all latency measurements.

Exit criteria:
- Frame data saved for at least one validated game.
- Unsupported capture path degrades gracefully.
- Network report distinguishes gateway and internet probe.
- No game traffic interception or false game-server ping.

### M6 — Analysis and Diagnosis
Tasks:
- Implement timeline alignment.
- Implement configurable rolling baseline and spike detection.
- Implement recurring stutter and sustained degradation detection.
- Implement evidence-based root-cause hypotheses.
- Add confidence and insufficient-data handling.
- Generate versioned `report.json`.

Exit criteria:
- Unit tests cover thresholds and edge cases.
- Report includes evidence and missing-data notes.
- No unsupported causal claims.
- Threshold configuration is versioned.

### M7 — UI Integration and Session History
Tasks:
- Complete Dashboard.
- Complete Game Library.
- Complete Live Monitor.
- Complete Diagnosis Report.
- Complete Session History.
- Complete Settings and compatibility detail.
- Connect charts to real session data.
- Add loading, empty, partial-data, and error states.

Exit criteria:
- Primary user flows work end-to-end.
- UI clearly distinguishes unavailable metrics from zero.
- Charts show gaps for missing samples.
- Session history can reopen reports.

### M8 — Validation, Performance, and Release Candidate
Tasks:
- Run test matrix.
- Validate Minecraft Java workflow.
- Validate Valorant non-invasive compatibility behavior without bypassing or altering anti-cheat.
- Test a Steam-launched title.
- Measure app CPU/RAM overhead.
- Test long sessions and storage recovery.
- Review permissions, privacy, and packaging.
- Document known compatibility limitations.

Exit criteria:
- No prohibited techniques.
- No critical data corruption in tested stop/recovery paths.
- Collector failures isolated.
- Performance overhead measured and acceptable against an agreed target.
- Known limitations published.
- Release checklist completed.

## 3. Initial Test Matrix

| Scenario | Expected result |
|---|---|
| Normal gameplay | Stable telemetry; no false diagnosis |
| Frame-time spike | Spike event detected when capture data exists |
| CPU contention | CPU evidence correlated with frame-time degradation |
| Memory pressure | Memory pressure evidence shown when supported |
| GPU saturation | GPU load correlated with frame-time changes |
| Network impairment | Probe latency/loss reported with correct target label |
| Frame capture unavailable | Other collectors continue; frame capture marked unavailable |
| GPU provider unavailable | System and other collectors continue |
| Game exits | Session stops or enters configured completion flow |
| Launch fails | Session marked failed with actionable reason |
| Ambiguous process | User asked to select/confirm |
| Anti-cheat environment | External collectors only; blocked sources degrade gracefully |

## 4. Acceptance Criteria

- User can monitor a running process without a Game Library profile.
- User can create and manage optional game profiles.
- Attach & Monitor works for a validated target.
- Launch & Monitor works for a configured executable where permitted.
- Session files use consistent `ts_ms` timestamps.
- Data is flushed on normal stop.
- Missing values are null/empty with reason, never fake zero.
- Each collector reports independent health and capabilities.
- Diagnosis hypotheses include evidence and confidence.
- UI does not mislabel gateway/internet probes as game-server ping.
- No game memory access, injection, hooks, overlays, anti-cheat bypass, or packet interception.
- Compatibility claims are backed by test records.

## 5. Engineering Quality Gates

Before merging each milestone:
- `cargo fmt --check`
- `cargo clippy` with project-appropriate settings
- `cargo test`
- Frontend lint/typecheck/build
- Relevant integration/manual tests
- Review Tauri permissions/capabilities
- Update docs and changelog/decision records

Do not introduce broad `unsafe` blocks without documented justification and review. Any FFI boundary must validate pointers, ownership, threading, and shutdown behavior.

## 6. Risk Register

| Risk | Mitigation |
|---|---|
| PresentMon/ETW integration differs by game/API | Early proof of concept; fallback and capability status |
| Anti-cheat blocks or conflicts with capture | Never bypass; disable affected collector and document |
| GPU metrics differ by vendor | Provider abstraction and per-metric availability |
| Process name ambiguous | Multi-signal detection and manual selection |
| High-frequency IPC overload | Rust-side buffering and low-rate snapshots |
| Long sessions increase memory/disk use | Bounded channels, streaming writes, retention settings |
| Misleading root-cause diagnosis | Evidence, confidence, thresholds, insufficient-data state |
| Launcher behavior varies | Configurable methods; manual launch fallback |

## 7. Codex Execution Protocol

1. Start with M0 only.
2. Do not create product code before the user approves the M0 plan.
3. After approval, implement one milestone at a time.
   M1 requires a successful prerequisite smoke test before scaffolding. M1.1 requires separate user approval after M1.
4. Before each milestone, list intended changes and acceptance tests.
5. After each milestone, summarize files changed, tests run, results, and known issues.
6. Do not silently change requirements or architecture.
7. Update relevant Markdown specs when decisions change.
8. Never claim a test passed unless it was actually run and its result observed.
