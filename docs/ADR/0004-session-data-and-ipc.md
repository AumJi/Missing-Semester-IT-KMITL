# ADR 0004 — Session persistence, sampling, and Tauri IPC

Status: The interrupted-session behavior and initial sampling rates are approved. Confirm the manifest and lifecycle in M3, buffering in M4, and timeline queries with M7.

## Proposal

Place versioned session folders and profiles in per-user application data. Keep JSON metadata and reports with streamed CSV telemetry. Put each file's schema version and units in the session manifest, define reader support and migration behavior by schema version, and store collector state transitions, downtime, and loss counts. A CSV gap or empty cell gets its reason from a coverage interval or a field status defined in the contract. Store UTC epoch milliseconds as `ts_ms`. Retain source timing precision and a stable frame sequence where needed for interval analysis. Correlate QPC with UTC and use monotonic time for durations. Specify how wall-clock changes and suspend/resume affect alignment and coverage. [Microsoft high-resolution time stamps](https://learn.microsoft.com/en-us/windows/win32/sysinfo/acquiring-high-resolution-time-stamps)

Use one session writer with bounded data paths. Start system telemetry sampling and compact UI snapshots at approximately 1 Hz. Accept frame events as available from the provider. Coalescing a UI snapshot can preserve responsiveness. If sustained writer lag forces frame or sample loss, record actual drop counts and coverage so the analysis can reject biased intervals. Persist lifecycle and health transitions separately from the lossy sample path. Treat disk-full or writer failure as a session integrity error. Keep a distinct error from an isolated collector failure, which leaves other collectors running.

Use a single idempotent stop path for process exit, user stop, and normal app close. Stop producers, drain accepted records, confirm flush, run analysis, and atomically publish final metadata and report files through a Windows-appropriate replace operation. On restart after an unclean stop, recover readable records and mark the session `interrupted` with a specific reason. Document the expected data loss window and the distinction between normal flush and durable recovery. Protect deletion and reopening with app-owned session paths and validated identifiers.

Expose typed Tauri commands and events to the intended window. Use bounded, time-ranged and paged/downsampled reads for timeline and history. Carry session ID and a revision or sequence in snapshots so the frontend can reconcile a request with subsequent events. Keep final report generation and analysis in Rust. [Tauri capabilities and command restrictions](https://v2.tauri.app/security/capabilities/)

M1 registers `get_app_status` in the application manifest and grants the generated permission only to the bundled local `main` window. The same `{code, message}` contract covers command errors and future `app:error` notifications. The shell does not need event-listen, shell, file, or network plugin permissions. Logging is native Rust with local Tauri targets.

## Evidence needed for acceptance

Validate missing-versus-zero round trips, queue saturation, sample and event loss accounting, repeated stop, abrupt closure, disk-full handling, safe reopen/deletion, and large timeline requests. Measure sample rate, queue limits, persistence overhead, UI event size/frequency, and the recovered coverage window before finalizing defaults.

M1.1 verified cooperative cancellation of a healthy and a timed-out synthetic worker, continued sampling after a simulated failure and two real frame-capture failures, and null reporting for an invalid process. Direct3D QPC intervals were monotonic and its captured elapsed times differed from UTC millisecond elapsed times by at most `0.508 ms` in one run. The isolated Win32 and NVML probe sampled at about 1 Hz with a mean of `0.033%` host CPU during two measured runs. This evidence covers the PoC and leaves persistence, queue-pressure, full-app overhead, and actual frame source timing to their integration milestones. [M1.1 report](../TELEMETRY_FEASIBILITY_REPORT.md)

M2 stores the optional library as a versioned JSON file in per-user app data. Mutations share a lock and write to a synced temporary file before a Windows write-through replacement. Malformed or unsupported files remain unchanged and return an error. Commands are individually granted to the local main WebView. Session persistence remains M3.
