# อย่าพึ่งโดนเน็ต — Project Design

**Purpose:** UX/UI specification for the Universal Game Performance Monitor  
**Platform:** Windows desktop, Tauri 2  
**Design direction:** Editorial Diagnostic Precision  
**Status:** Initial design specification

---

## 1. Design Vision

The interface should feel like a trustworthy diagnostic instrument rather than a game launcher or RGB gaming dashboard. It should prioritize clarity, readable telemetry, useful comparisons, and transparent limitations.

Preserve the existing visual direction where applicable:
- Warm cream / off-white surfaces.
- Terracotta and muted gold accents.
- Dark neutral text and restrained secondary colors.
- Clear Thai typography with a modern sans-serif fallback.
- Strong information hierarchy and generous spacing.
- Charts designed for diagnosis, not decoration.

Do not overuse neon colors, gradients, glowing effects, or game-specific branding. The application must remain game-agnostic.

## 2. UX Principles

1. **Monitoring-first:** start or attach to a game quickly.
2. **Game-agnostic:** no single title owns the home screen.
3. **Evidence-first:** show the metric and time range behind every diagnosis.
4. **Honest telemetry:** unavailable data is visibly unavailable, never rendered as zero.
5. **Progressive disclosure:** simple overview first, detailed telemetry on demand.
6. **Safe by default:** no automatic elevation, process interference, or hidden behavior.
7. **Accessible:** keyboard navigation, clear focus states, sufficient contrast, and non-color status labels.

## 3. Navigation Structure

Recommended primary navigation:
- Dashboard
- Game Library
- Sessions
- Settings

Within a session:
- Overview
- Timeline
- Telemetry
- Diagnosis

Future/secondary:
- Mod Inspector (read-only, deferred)
- Advanced Telemetry & Snapshots (advanced/future)

## 4. Screen Inventory

### 4.1 Dashboard

**Purpose:** Give users an immediate view of current monitoring state and a fast way to start.

**Content:**
- Current session status.
- Primary action: `Start Monitoring`.
- Recently detected applications that appear likely to be games.
- Recently monitored games and sessions.
- Compact CPU/RAM/GPU overview.
- Recent diagnostic highlights.

**Actions:**
- Start monitoring.
- Select a detected process.
- Open Game Library.
- Open a previous session/report.
- Change Auto Capture preference.

**States:**
- Empty: explain how to attach to a running game or add a profile.
- Detecting: show process scan status.
- Monitoring: show active game and elapsed time.
- Error: show actionable reason and retry option.

### 4.2 Game Library

**Purpose:** Manage optional user-defined game profiles and launch configuration.

**Content:**
- Configured games.
- Recently detected games (not yet added).
- Game profile name, executable path, launch method, last played.
- Per-capability compatibility summary.

**Actions:**
- Add Game.
- Edit Game.
- Remove Game.
- Launch & Monitor.
- Attach & Monitor.
- Browse executable.
- Test launch configuration.

**Add/Edit Game dialog fields:**
- Display name (required).
- Executable path (required for direct launch; optional for attach-only profile).
- Launch method: direct executable, configured launcher, manual launch.
- Optional launch arguments.
- Process identification hints.
- Optional monitoring preferences.

**Validation and safety:**
- Validate path exists before direct launch.
- Display the exact executable/command that will be launched.
- Do not accept or store launcher credentials.
- Do not run commands silently.
- Explain that launcher-specific login remains in the official launcher.

### 4.3 Live Monitor & Capture

**Purpose:** Show the active session and current telemetry without overwhelming the user.

**Header:**
- Game/application identity and process ID when appropriate.
- Session duration.
- Monitoring status.
- Stop Monitoring action.

**Primary panels:**
- FPS and frame time (only when available).
- CPU and memory.
- GPU and VRAM.
- Network measurements.
- Collector health/availability.

**Timeline:**
- Shared time axis.
- Markers for detected spikes, user marks, collector interruptions, and process events.
- Allow selecting a time range to inspect synchronized metrics.

**States:**
- Preparing session.
- Waiting for process.
- Monitoring.
- Partial telemetry.
- Collector degraded.
- Stopping and flushing.
- Analysis in progress.
- Completed.
- Failed.

### 4.4 Diagnosis Report

**Purpose:** Explain what happened during the session and what evidence supports each hypothesis.

**Content:**
- Session summary and game identity.
- Duration and telemetry coverage.
- Detected stutter/spike events.
- Timeline visualization.
- Probable root causes ranked by evidence.
- Confidence label and explanation.
- Missing telemetry / limitations.
- Export report action (future if not MVP).

**Diagnosis language:**
- Use “likely”, “possible”, or “insufficient evidence”.
- Do not state causation from correlation alone.
- Distinguish local network latency from game-server latency.
- Explain which metrics support a hypothesis.

### 4.5 Session History

**Purpose:** Find and reopen prior sessions.

**Content:**
- Date/time.
- Game/application.
- Session duration.
- Overall status.
- Detected issue count.
- Data completeness.

**Actions:**
- Search/filter by game and date.
- Open report.
- Open telemetry timeline.
- Delete session with confirmation.

### 4.6 Settings

**Purpose:** Configure safe collection behavior and local data handling.

**Sections:**
- General: startup behavior, language, theme.
- Monitoring: Auto Capture behavior, sampling preferences.
- Data: session folder, retention, delete/export.
- Compatibility: collector status and diagnostic details.
- Privacy & Safety: what is collected and what is never accessed.
- Advanced: thresholds and logging level.

### 4.7 Mod Inspector (Future)

- Read-only inspection only.
- Must not modify game files or inject code.
- Keep out of MVP critical path.
- If unsupported for a game, show a clear explanation.

### 4.8 Advanced Telemetry & Snapshots (Future)

- Detailed metric charts.
- Collector health and sampling diagnostics.
- Timeline correlation.
- Snapshot comparison only where data supports it.

## 5. Main User Flows

### Flow A: Attach & Monitor
1. User opens Dashboard.
2. App discovers running processes.
3. App displays likely game candidates with identification confidence.
4. User selects a process or game profile.
5. User reviews telemetry availability.
6. User clicks Start Monitoring.
7. App creates session and starts available collectors.
8. User monitors live metrics.
9. User clicks Stop or target process exits.
10. App flushes data, analyzes session, and opens report.

### Flow B: Launch & Monitor
1. User selects a configured Game Library profile.
2. User clicks Launch & Monitor.
3. App validates the configuration and creates a pending launch session.
4. App starts the configured launcher/executable using documented OS process APIs.
5. App waits for the target process.
6. On detection, collectors start/confirm capture.
7. If launch fails or process is not detected within timeout, show failure and do not present it as a completed gameplay session.
8. On game exit or manual stop, flush and analyze.

### Flow C: Auto Capture
1. User enables Auto Capture in Settings.
2. App detects a likely game process.
3. If configured to ask, show a non-intrusive confirmation.
4. If configured for automatic start, create session only when confidence and user rules meet the threshold.
5. Never capture unrelated foreground applications by default.

## 6. Compatibility UI

Use both a summary and per-collector details.

Statuses:
- Available
- Limited
- Unavailable
- Not Tested

Show independent rows for:
- Game Detection
- Frame Capture
- CPU/RAM
- GPU
- Network
- Launch Support

Every limited/unavailable status should include a reason where known, such as:
- Capture source did not expose frame events.
- GPU provider does not expose temperature on this adapter.
- Network target is unknown.
- Permission or OS capability is unavailable.

Do not imply anti-cheat certification. Use wording such as “External telemetry tested” and include test environment/version details.

## 7. Visual Components

- App shell with left navigation.
- Game candidate row/card.
- Game profile card.
- Primary and secondary action buttons.
- Metric cards with value, unit, trend, and availability state.
- Time-series chart with synchronized cursor.
- Event marker list.
- Collector status indicator with text label.
- Diagnosis evidence card.
- Empty/loading/error states.
- Confirmation dialog for destructive actions.

## 8. Chart and Data Presentation Rules

- Always show units.
- Label sampling interval or aggregation when relevant.
- Avoid smoothing that hides spikes; if smoothing is used, make it optional and disclose it.
- Use consistent time axes across related charts.
- Display gaps when samples are missing.
- Do not interpolate missing data as if it were measured.
- Use color plus text/icon to communicate status.
- Distinguish FPS from frame time; frame time is the primary stutter diagnostic.

## 9. Responsive and Accessibility Requirements

- Optimize for common Windows desktop sizes.
- Support resizing without clipped critical controls.
- Use scrollable panels for dense telemetry rather than shrinking text excessively.
- Keyboard-accessible navigation and dialogs.
- Visible focus states.
- Tooltips for technical terms.
- Minimum readable contrast.
- Do not use color as the only status indicator.

## 10. Design Deliverables

Codex must maintain:
- Screen inventory.
- Navigation structure.
- User flows.
- Component inventory.
- Design tokens (color, typography, spacing, radius, elevation).
- Loading, empty, partial-data, error, and success states.
- Accessibility behavior.
- Mapping between UI states and backend session/collector states.

Any implementation-driven design change must be documented here before or alongside implementation.

### M1 shell

- The left navigation uses Dashboard, Game Library, Sessions, and Settings in that order. A hash route, a visible selected state, and `aria-current` identify the active screen. Links support keyboard activation, route changes focus the new heading, and a skip link moves focus to the main content.
- The shell uses cream `#f8f5ef` and warm sidebar `#efe8dc`, terracotta `#8b3f2d`, muted gold `#79602c`, and dark text `#28251f`. Georgia provides the editorial display headings. Segoe UI, Leelawadee UI, and Tahoma support English and Thai labels. Cards use a 12 px radius, a quiet border and shadow, and 18–30 px padding as the window changes size. The Dashboard's collector list stacks below status in narrow layouts.
- The Dashboard starts in Connecting and shows No active session after the Rust status call succeeds. Backend failures show Status unavailable and a retry action. Collector previews read Not Tested. Start Monitoring stays disabled until a later milestone provides process selection. Game Library and Sessions identify that their data workflows are unavailable in the current build. Settings reads the backend connection, application version, and Auto Capture default from Rust.

### M2.1B Figma-inspired shell

- The approved Figma visual language is implemented as a horizontal 67 px top header while the functional routes remain Dashboard, Game Library, Sessions, and Settings. The product identity remains `อย่าพึ่งโดนเน็ต`; Figma's `LagLens` sample content is not copied.
- Observed semantic tokens are `#f4f1ea` canvas, `#fcf9f2` surface, `#f6f3ec` soft surface, `#8e2a1e` accent, `#181715` ink, `#57423e` muted text, `#8a716d` subtle text, and `#d5cec6` border. Cards use 12 px radius, controls use 4 px radius, and status badges use a pill radius. No new font assets are bundled; local fallbacks approximate Noto Serif Thai, IBM Plex Sans Thai, and IBM Plex Mono.
- The Dashboard is discovery-first and uses 7/5 content proportions at wide widths. It shows honest unavailable/historical states and no sample telemetry values. Sessions is an explicit empty/not-implemented state; Settings preserves backend/version/Auto Capture status. The shell supports 1280×1024, 1280×720, 1024×768, and narrow widths without a forced aspect ratio or horizontal page overflow.
- Keyboard focus, skip navigation, semantic headings, `aria-current`, live status regions, visible focus outlines, and reduced-motion preferences remain required. M2 actions (monitoring and launching) stay disabled until M3.

### M2 discovery and library

- Dashboard lists profile-matched candidates with confidence and evidence, then a searchable list of running processes for manual selection. Selecting a process rechecks PID and creation time. The selection message explains that monitoring begins in M3.
- Game Library displays persistent profiles and a keyboard-accessible dialog for add/edit. Removing a profile requires confirmation. Validation and persistence errors remain visible near the form or list.
- Compatibility findings from M1.1 are labeled historical and remain separate from current runtime collection. Collector values are not rendered as live telemetry in M2.
