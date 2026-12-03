# ADR 0003 — Process identity, launch, and Auto Capture

Status: The MVP defaults for session concurrency, launcher handoff and Auto Capture are approved. Confirm process identity in M2, launch mechanics in M3, and optional Auto Capture behavior before M7.

## Proposal

Use PID plus process creation time as the verified identity for a session, rechecked before attach. Where creation time is inaccessible, show the candidate with reduced confidence and make unavailable process-scoped collectors explicit. Allow the user to confirm a visible candidate when evidence suffices, and refuse the stale target if its identity can no longer be verified. Use name, executable path, foreground window evidence, and parent/child relationships as confidence signals. Keep window titles transient wherever they are used and omit unrelated titles, command lines, personal data, and launcher credentials from persistence and logs. [Microsoft process times](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getprocesstimes)

Support direct executable paths with structured arguments, configured launcher executables with structured arguments, and approved launcher URI forms. Validate and preview the resolved action. Keep the executable and URI launch paths distinct, with no command interpreter or generic frontend launch endpoint. Track processes present before launch so an existing or unrelated process cannot satisfy the launch automatically. If the launcher hands off to an existing or ambiguous process, request manual selection. Track waiting, timeout, cancellation, and failure explicitly. Stopping monitoring leaves the game running.

Default Auto Capture to off. Propose an opt-in confirmation flow for M7 if Auto Capture is included in MVP. Decide separately whether fully automatic start is in scope. That flow needs eligibility rules grounded in independent, tested signals, an active-session policy, and a way to revoke consent. The MVP supports one active monitoring session at a time.

## Evidence needed for acceptance

Cover same-named processes, Minecraft's potentially ambiguous Java process, stale PID, inaccessible metadata, preexisting targets, launcher handoff, timeout, and cancellation. Verify that attaching without a library profile remains a primary flow and that logs omit personal or sensitive arguments.

M1.1 identified the selected Minecraft Java window by PID and checked process creation time independently through `GetProcessTimes`. Limited-query handles also returned CPU/RAM for Minecraft and the D3D reference. An invalid PID produced a null process result while global telemetry continued. Launcher handoff, PID reuse, and ambiguous enumeration remain M2/M3 validation tasks. [M1.1 report](../TELEMETRY_FEASIBILITY_REPORT.md)

M2 discovers processes with Tool Help snapshots and limited-query handles. Manual selection revalidates PID and creation time. Candidate confidence uses profile path/name matches and visible-window evidence. A Java executable-name match remains ambiguous without a stronger path signal. Launcher execution remains in M3.

M2 accepts configured launcher executables with structured arguments, but rejects URI values until M3 defines an approved scheme and a safe preview and execution contract. Detection rules cannot establish that a launcher is the actual game process. An inaccessible process stays visible with null metadata and Windows error codes; it cannot be selected when creation time is unknown.
