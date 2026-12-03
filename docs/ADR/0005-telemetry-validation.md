# ADR 0005 — Telemetry validation and capability provenance

Status: Proposed in M2; implementation begins with production collectors in M4. M4.1 resolves frame provider permissions before M5.

## Context

M1.1 returned a plausible-looking but invalid NVIDIA power sample (`588.206 W` against an `85 W` reported limit), duplicate Radeon 780M adapter names with different LUIDs, and PresentMon ETW access denied under the tested ordinary-user token. A zero value or an undifferentiated compatibility badge would hide these conditions. See [M1.1 report](../TELEMETRY_FEASIBILITY_REPORT.md).

## Decision

Each future collector will submit raw measurements with provider, process identity, adapter identity, units, and source timestamp to a shared validation boundary before analysis or UI snapshots. The boundary will normalize units; reject non-finite and implausible values; verify UTC/monotonic timestamp consistency, freshness, PID plus creation time and GPU adapter LUID where applicable; and preserve a reason when data is missing. Quality states are `valid`, `missing`, `invalid`, `stale`, `unsupported`, and `unverified`. Only validated measurements may support diagnosis. An unavailable or invalid metric remains null with its reason, never a fabricated zero. Provider health and capability status are independent per capability and, where needed, per metric.

M2 only introduces a reusable capability response with `available`, `limited`, `unavailable`, and `not_tested` statuses. Its M1.1 values are explicitly historical and carry an evidence source, not live collector health. The validation boundary itself is intentionally deferred to M4.

## Consequences and verification

Future data contracts need quality/provenance fields and migration handling. Tests must include the observed NVIDIA outlier, missing process metadata, stale samples, unsupported providers, duplicate adapter names with different LUIDs, and collector failure isolation. The diagnosis engine must display uncertainty when evidence quality is insufficient. No GPU or frame collector is enabled by this ADR in M2.
