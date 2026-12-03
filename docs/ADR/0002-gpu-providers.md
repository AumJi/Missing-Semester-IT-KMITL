# ADR 0002 — GPU telemetry sources and vendor runtimes

Status: Proposed in M0. Confirm per provider during M4.

## Proposal

Inventory adapters through DXGI and treat standard Windows GPU Engine and memory counters as optional sources to test under a standard user. Key adapters by DXGI LUID for the current enumeration and match vendor devices using supported identifiers. Validate hybrid adapter mapping before assigning metrics to a selected process. Keep per-adapter, per-engine, and per-process values distinct and preserve each metric's sampling interval, units, source, and availability reason. The host's PowerShell counter checks failed, so the generic path is a candidate with a known access risk. [Windows GPU telemetry](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/)

| Provider | Candidate integration and packaging evidence |
| --- | --- |
| NVIDIA NVML | Use read-only C ABI calls loaded from the driver's documented Windows locations. Handle unsupported functions, versioned symbols, and initialization/shutdown. Per-function support varies by driver and card. Review the license for the chosen header or Rust binding independently of the runtime. The NVIDIA CLI returned metrics on the review host. [NVML reference](https://docs.nvidia.com/deploy/nvml-api/latest/nvml-api-reference.html) |
| AMD ADLX | Evaluate the official helper and C ABI or a small C-compatible shim, using a compatible AMD driver and its runtime. Query sensor support and verify object release, initialization, threading, and termination. Review the ADLX SDK license for the specific helper/header files and any redistributed binaries before selecting bindings or packaging. [ADLX programming guide](https://gpuopen.com/manuals/adlx/programming-with-adlx/adlx-programming-guide/) · [AMD SDK license](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX/blob/main/ADLX%20SDK%20License%20Agreement.pdf) |
| Intel | Start with Windows counters. Evaluate IGCL separately if it adds needed sensor coverage. Intel distributes IGCL with its graphics driver and documents 64-bit requirements for its current performance/telemetry API. Check the terms for each selected source or header and any binary. The Control API terms include an Intel-platform restriction and notice requirements. [IGCL repository](https://github.com/intel/drivers.gpu.control-library) · [Intel Control API license terms](https://github.com/intel/drivers.gpu.control-library/blob/master/License.txt) |

MVP packaging should prefer existing driver runtimes. Load from vetted locations and keep vendor library resolution, symbol checks, return code handling, ownership, and threading inside each wrapper. Provider initialization and sampling error paths must degrade independently. An adapter can remain available while all its sensors are unavailable.

## Evidence needed for acceptance

Record adapter identity, driver and WDDM versions, scope, permission context, and which metrics were actually readable on each available GPU. Compare against a known load. Verify absent runtime and unsupported sensor behavior. Confirm artifact-level notices and redistribution terms before bundling any vendor component.

## M1.1 observations

DXGI enumerated NVIDIA and AMD hardware and a software adapter. The two AMD entries shared vendor/device IDs and had distinct LUIDs. Native PDH read GPU engine and memory sets on the ordinary desktop token, while sandbox counter queries still failed. The inventory and counters establish independent fallback candidates. Application-level adapter attribution and engine aggregation still need M4 validation.

NVML read supported metrics on the RTX 4060 Laptop GPU; raw power included a `588.206 W` outlier against an `85 W` maximum power limit reported by the vendor utility. Treat power as limited independent of utilization, memory, temperature and clock. ADLX returned actual Radeon 780M metrics with the driver runtime installed. An init-only run terminated successfully and the metrics run returned `ADLX_ORPHAN_OBJECTS`. Resolve ownership and repeated shutdown before enabling that provider in production. No Intel GPU was present, so IGCL remains `not_tested`. [M1.1 report](../TELEMETRY_FEASIBILITY_REPORT.md)
