# AGENTS.md — Instructions for Codex

This file defines the working rules for Codex in this repository.

## 1. Mandatory Reading Order

Before planning or changing code, read these files in full:
1. `PROJECT_BRIEF.md`
2. `PROJECT_DESIGN.md`
3. `ARCHITECTURE.md`
4. `IMPLEMENTATION_PLAN.md`

Then inspect the existing repository structure and current implementation. Do not assume the repository is empty or that the specifications perfectly match existing code.

## 2. First Task: M0 Review Only

The first task is a review and planning task, not implementation.

You must:
- Summarize the product and MVP boundaries.
- Inspect existing files and code.
- Identify conflicts, missing decisions, technical risks, and assumptions.
- Evaluate feasibility of Windows telemetry sources, PresentMon/ETW, GPU providers, and Tauri permissions.
- Propose a repository structure that fits the actual codebase.
- Propose M0 proof-of-concept checks.
- Create or update `docs/IMPLEMENTATION_READINESS.md` and proposed ADRs if appropriate.

**Stop after M0 and wait for explicit user approval before writing product implementation code.**

Do not interpret a request to “prepare”, “review”, or “plan” as permission to implement.

## 3. Product Invariants

- Product name: **อย่าพึ่งโดนเน็ต**.
- Product direction: Universal Game Performance Monitor for Windows.
- Architecture: Rust + Tauri 2 + TypeScript, modular monolith.
- Game-agnostic monitoring is the core.
- Minecraft Java Edition is an initial test target only.
- Valorant and anti-cheat games may be tested only through non-invasive external telemetry.
- Game Library is optional; users must be able to monitor a running process without adding a profile.
- Support Attach & Monitor and configured Launch & Monitor where technically and safely possible.
- Telemetry availability varies by game, OS, hardware, driver, and capture provider.

## 4. Strict Safety Rules

Never implement or recommend:
- Reading or writing game process memory.
- DLL injection or unauthorized hooks.
- In-game overlays or code injected into a game.
- Anti-cheat bypass, evasion, disabling, or interference.
- Packet interception, decryption, or modification of game traffic.
- Process tampering or stealth behavior.

Use documented Windows APIs, ETW/PresentMon where supported, and official vendor interfaces. If a source is blocked or incompatible, mark it limited/unavailable and continue with other collectors. Do not attempt to circumvent the restriction.

Do not claim official anti-cheat approval or universal compatibility without documented evidence.

## 5. Engineering Rules

- Rust owns process management, telemetry collection, analysis, and persistence.
- Frontend handles presentation and user interaction.
- Keep universal collectors independent of game-specific profiles.
- Isolate collectors: one collector failure must not crash the application or stop unrelated collectors.
- Use bounded channels and explicit backpressure/overflow behavior.
- Use cancellation-safe shutdown and flush persisted data.
- Do not send raw high-frequency telemetry through Tauri events.
- Emit compact snapshots and state changes to the frontend.
- Represent missing telemetry as null/empty plus a reason, never as zero.
- Use UTC Unix epoch milliseconds (`ts_ms`) consistently.
- Version persisted schemas and document migrations.
- Validate all user-controlled paths and launch arguments.
- Do not request Administrator privileges by default.
- Do not store external launcher credentials.

## 6. UI/UX Rules

Follow `PROJECT_DESIGN.md`.
- Do not invent a completely different visual design during implementation.
- Keep the application monitoring-first and game-agnostic.
- Show collector compatibility independently.
- Distinguish Available, Limited, Unavailable, and Not Tested.
- Show empty, loading, partial-data, error, and completed states.
- Do not fabricate telemetry values.
- Keep diagnosis evidence and confidence visible.
- Distinguish gateway latency, internet probe latency, and game-server latency.

If a design change is required, explain why and update the design specification.

## 7. Milestone Workflow

Follow `IMPLEMENTATION_PLAN.md` in order.

For each milestone:
1. State the milestone goal and intended file changes.
2. State acceptance criteria and tests.
3. Implement only the approved scope.
4. Run relevant formatting, linting, type checks, builds, and tests.
5. Report exact commands and observed outcomes.
6. List limitations and unresolved issues.
7. Update documentation and ADRs.

Do not skip milestones or silently expand scope. Ask for approval when a requirement materially changes.

## 8. Code Quality

- Prefer small, cohesive modules and explicit interfaces.
- Avoid unnecessary abstractions before a real use case exists.
- Document public types and non-obvious behavior.
- Keep FFI isolated and carefully reviewed.
- Avoid broad `unsafe` usage; justify every necessary unsafe boundary.
- Do not swallow errors. Return actionable errors and log useful context without secrets.
- Add tests for state transitions, parsing, thresholds, serialization, and failure handling.
- Never claim tests pass unless they were executed and observed.

## 9. Documentation Maintenance

When implementation changes behavior or contracts, update the relevant documents:
- `PROJECT_BRIEF.md` for product scope/requirements.
- `PROJECT_DESIGN.md` for UX/UI behavior.
- `ARCHITECTURE.md` for modules, interfaces, data flow, or technical decisions.
- `IMPLEMENTATION_PLAN.md` for milestone status and acceptance criteria.
- `docs/DATA_CONTRACT.md` for persisted schema details when created.
- `docs/TEST_PLAN.md` for test coverage and validation results when created.

Record significant technical choices as ADRs under `docs/ADR/`.

## 10. Required First Response from Codex

After reading the repository and specifications, respond with:
1. Understanding of the product.
2. Current repository assessment.
3. Conflicts or missing requirements.
4. Technical feasibility and risks.
5. Proposed M0 tasks and deliverables.
6. Questions that genuinely block M0 only.

Then stop and wait for approval. Do not begin implementation.
