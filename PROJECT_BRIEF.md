# อย่าพึ่งโดนเน็ต — Project Brief

**Product name:** อย่าพึ่งโดนเน็ต  
**English description:** Universal Game Performance Monitor  
**Platform:** Windows 10/11 (Windows-first)  
**Technology direction:** Rust + Tauri 2 + TypeScript  
**Document status:** Initial product specification for Codex

---

## 1. Product Vision

อย่าพึ่งโดนเน็ต is a Windows desktop application that helps PC gamers understand performance problems during gameplay. It collects available telemetry from Windows, hardware providers, frame-presentation tracing, and network measurements, then correlates the data into readable timelines and diagnostic reports.

The product must be **game-agnostic by design**. Minecraft Java Edition is the first integration and validation target, not the architectural boundary. Valorant and other games with anti-cheat systems are potential compatibility targets only through non-invasive, externally available telemetry.

The application is not a cheat, game mod, overlay, optimizer, memory editor, or anti-cheat workaround.

## 2. Product Goals

1. Monitor common PC games without requiring a bespoke integration for every title.
2. Detect likely game processes and associate telemetry with a game session.
3. Offer both **Launch & Monitor** and **Attach & Monitor** workflows.
4. Collect frame-time, system, GPU, and network metrics where the OS, driver, capture method, and game permit.
5. Explain telemetry availability and limitations honestly.
6. Detect stutter, frame-time spikes, sustained performance drops, and network symptoms.
7. Produce locally stored sessions and evidence-based diagnostic reports.
8. Keep the monitoring engine independent from game-specific launchers and profiles.

## 3. Non-Goals

- Guaranteeing support for every game, graphics API, driver, GPU, or anti-cheat configuration.
- Reading or writing game process memory.
- DLL injection, unauthorized hooks, in-game overlays, or code injection.
- Bypassing, disabling, evading, or interfering with anti-cheat software.
- Modifying game files, game settings, drivers, or network configuration automatically.
- Providing guaranteed game-server ping when no reliable server endpoint is known.
- Replacing specialist hardware monitoring or network diagnostic tools.
- Implementing custom Microsoft, Steam, Epic, Riot, or Xbox authentication.

## 4. Target Users and Main Use Cases

### Target users
- PC gamers experiencing FPS drops, stutter, high latency, or inconsistent performance.
- Users who want to compare sessions before and after changing settings.
- Users who want an evidence-based report rather than a single FPS number.

### Main use cases
- Start monitoring an already-running game.
- Launch a configured game and automatically begin monitoring.
- Detect a game process and ask whether to start a session.
- Review frame-time and hardware timelines after gameplay.
- Determine whether evidence points toward CPU, GPU, memory, storage, or network limitations.
- See which metrics were unavailable and why.

## 5. Core Product Capabilities

### 5.1 Universal Game Detection
- Enumerate running processes using documented Windows APIs.
- Observe foreground windows and process metadata.
- Inspect parent/child process relationships where permitted.
- Allow manual process selection when automatic identification is ambiguous.
- Avoid treating every foreground application as a game.
- Track detection confidence and evidence.
- Do not require users to add a game before monitoring.

### 5.2 Optional Game Library
Users may create profiles containing:
- Display name and optional icon.
- Executable path.
- Launch method: direct executable, configured launcher URI/command, or manual launch.
- Optional launch arguments.
- Process identification hints (process names, executable path, publisher metadata when available).
- Per-game monitoring preferences.

Game Library is optional. Universal monitoring must work without it.

### 5.3 Monitoring Modes
- **Attach & Monitor:** select or detect an already-running game and start a session.
- **Launch & Monitor:** launch through a user-configured executable or launcher, then wait for the target process and start collection.
- **Auto Capture (optional setting):** ask for confirmation or automatically start a session when a confidently identified game is detected. Default behavior should be conservative and user-controlled.

### 5.4 Telemetry
Collect only what can be obtained through supported external interfaces.

| Category | Desired metrics | Notes |
|---|---|---|
| Frame presentation | FPS, frame time, percentile frame times, dropped/long frames | PresentMon/ETW availability varies |
| CPU | Total CPU, per-core usage if available, process CPU | Document sampling method |
| Memory | Physical memory use, available memory, process working set/private bytes where available | Avoid false precision |
| GPU | Adapter identity, utilization, VRAM, temperature, clocks, power | Sensor coverage varies by vendor/model/driver |
| Network | Interface throughput, latency probes, loss where measurable | Router and internet probes are not game-server ping |
| Process | PID, executable, process tree, start/exit time | No process memory inspection |

Unavailable values must be represented as unavailable/null with a reason, never fabricated as zero.

### 5.5 Diagnosis
- Detect frame-time spikes and recurring stutter.
- Detect sustained FPS or frame-time degradation.
- Correlate frame-time changes with CPU, GPU, memory, and network telemetry.
- Produce probable causes with supporting evidence and confidence.
- Clearly label correlation versus confirmed causation.
- Provide “insufficient data” where evidence is weak.

Initial detection thresholds are configurable and must be validated:
- Candidate spike: frame time greater than 2× rolling baseline and greater than 20 ms.
- Recurring stutter: at least 3 candidate spikes per minute.
- Sustained degradation: baseline performance worsens by at least 30% for more than 5 seconds.
These are starting heuristics, not universal truths. Store threshold version with each report.

### 5.6 Session Storage and Reports
Each session is stored locally in a versioned folder. Proposed files:
- `session.json`
- `frames.csv`
- `system.csv`
- `gpu.csv`
- `network.csv`
- `marks.csv`
- `mods.json` (optional/future; do not make MVP depend on it)
- `report.json`

All telemetry records use a common UTC Unix epoch millisecond timestamp field: `ts_ms`.

### 5.7 Compatibility Manager
Compatibility is measured per collector and capability, not as one binary label for a game.

Statuses:
- `available`
- `limited`
- `unavailable`
- `not_tested`

Track separately:
- Game detection
- Frame capture
- CPU/RAM telemetry
- GPU telemetry
- Network telemetry
- Launch support

A game can have available system telemetry but unavailable frame capture.

## 6. Initial Game Validation Matrix

Initial targets:
1. Minecraft Java Edition — first end-to-end workflow target.
2. Valorant — non-invasive anti-cheat compatibility validation.
3. At least one Steam-launched game.
4. At least one game using a different graphics API/presentation path, if available for testing.

Do not claim compatibility until tested on a documented OS, driver, hardware, game version, and anti-cheat version where applicable.

## 7. Safety and Privacy Requirements

- No game memory reads or writes.
- No DLL injection, unauthorized hooks, overlays, or process tampering.
- No anti-cheat bypass, disabling, evasion, or interference.
- No packet interception or decryption of game traffic.
- Use documented OS and vendor interfaces.
- Do not automatically elevate to Administrator.
- Explain any required permission and request only the minimum.
- Store data locally by default.
- Do not collect usernames, chat, credentials, or unrelated personal content.
- Let users choose session retention and delete local sessions.
- Handle collector failures without affecting the game.

## 8. MVP Scope

### Must have
- Tauri 2 desktop shell and Rust backend.
- Dashboard and monitoring status.
- Process discovery and manual process selection.
- Optional Game Library with add/edit/remove.
- Attach & Monitor.
- Basic Launch & Monitor for configured executable/launcher.
- Session creation, stop, flush, and local storage.
- CPU/RAM and process telemetry.
- GPU adapter detection and best-effort available telemetry.
- Frame-time collection via PresentMon/ETW proof of concept and graceful fallback.
- Basic network measurements with correct labels.
- Spike/stutter detection.
- Evidence-based report and session history.
- Collector compatibility/status UI.
- Tests for collector failure isolation and session integrity.

### Defer
- Full mod inspector.
- Automated mod A/B testing.
- Advanced snapshot gallery and comparison.
- Cloud accounts, sync, telemetry upload, social features.
- Custom authentication for game launchers.
- Game-specific integrations beyond what is needed for validation.
- Automatic optimization or system tweaking.

## 9. MVP Success Criteria

- User can monitor a running game without adding it to the library.
- User can configure a game and launch/monitor it where the launch method permits.
- Session data is saved after normal stop and recoverable after collector failure.
- Unavailable telemetry is clearly represented and never shown as zero.
- A collector failure does not crash the app or terminate the game.
- Reports include evidence, confidence, and missing-data notes.
- The app does not use prohibited game/anti-cheat interaction techniques.
- Test runs cover normal gameplay, CPU contention, memory pressure, GPU load, and network impairment in a controlled lab.
- Diagnostic accuracy is evaluated against known test conditions; do not promise a fixed accuracy before measurements exist.

## 10. Product Decisions for Codex

- Build a modular monolith, not microservices.
- Rust owns process management, collection, analysis, and persistence.
- Frontend is presentation and user interaction only.
- Do not send raw high-frequency telemetry through Tauri events. Persist/buffer in Rust and emit compact snapshots at a modest UI update rate.
- Use capability-based telemetry and explicit unavailable reasons.
- Keep game-specific logic outside universal collectors.
- Start with an M0 architecture/feasibility review. Do not implement until the user approves the plan.
