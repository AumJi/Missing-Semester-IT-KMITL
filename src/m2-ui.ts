import { m2, type Candidate, type GameProfile, type ProcessInfo, type ProfileInput } from "./services/m2";

const element = (id: string) => document.getElementById(id)!;
const message = (error: unknown) => typeof error === "object" && error !== null && "message" in error ? String(error.message) : String(error);
let processes: ProcessInfo[] = [];
let candidates: Candidate[] = [];
let profiles: GameProfile[] = [];
let editing: string | null = null;

function paragraph(text: string): HTMLParagraphElement { const p = document.createElement("p"); p.textContent = text; return p; }
function button(text: string, action: () => void): HTMLButtonElement { const b = document.createElement("button"); b.type = "button"; b.className = "secondary-button"; b.textContent = text; b.addEventListener("click", action); return b; }

async function selectProcess(process: ProcessInfo): Promise<void> {
  const status = element("selected-process");
  if (process.creation_ts_ms === null) { status.textContent = `${process.executable_name} (${process.pid}) lacks a verified creation time.`; return; }
  try {
    const checked = await m2.validateIdentity(process.pid, process.creation_ts_ms);
    status.textContent = `Selected ${checked.executable_name} (PID ${checked.pid}). Ready for Attach & Monitor in M3.`;
  } catch (error) { status.textContent = `Selection expired: ${message(error)}`; }
}

function processRow(process: ProcessInfo, candidate?: Candidate): HTMLElement {
  const row = document.createElement("div"); row.className = "m2-row";
  const details = document.createElement("div");
  const heading = document.createElement("strong"); heading.textContent = `${process.executable_name} · PID ${process.pid}`; details.append(heading);
  details.append(paragraph(process.executable_path ?? `Path unavailable${process.path_error ? ` (Windows ${process.path_error})` : ""}`));
  details.append(paragraph(`Created ${process.creation_ts_ms === null ? "unknown" : new Date(process.creation_ts_ms).toLocaleString()} · Parent ${process.parent_pid ?? "unknown"} · ${process.is_foreground ? "Foreground" : "Background"}`));
  if (process.window_title) details.append(paragraph(`Window: ${process.window_title}`));
  if (process.access_error !== null) details.append(paragraph(`Limited access (Windows ${process.access_error})`));
  if (candidate) details.append(paragraph(`${candidate.confidence.toUpperCase()} · ${candidate.matched_profile_id ? profiles.find((p) => p.id === candidate.matched_profile_id)?.display_name ?? "Profile match" : "Ambiguous profile match"} · ${candidate.evidence.join(" · ")}`));
  if (process.creation_ts_ms === null) details.append(paragraph("Identity unavailable. Selection requires a creation time."));
  const select = button("เลือก", () => void selectProcess(process));
  select.disabled = process.creation_ts_ms === null;
  row.append(details, select);
  return row;
}

function renderProcesses(): void {
  const candidateList = element("candidate-list"); candidateList.replaceChildren();
  if (!candidates.length) candidateList.append(paragraph("No likely game candidates. Choose any process below."));
  for (const candidate of candidates.slice(0, 30)) candidateList.append(processRow(candidate.process, candidate));
  const query = (element("process-search") as HTMLInputElement).value.toLowerCase().trim();
  const processList = element("process-list"); processList.replaceChildren();
  const filtered = processes.filter((p) => p.executable_name.toLowerCase().includes(query) || String(p.pid).includes(query));
  for (const process of filtered.slice(0, 80)) processList.append(processRow(process));
  if (!filtered.length) processList.append(paragraph("No matching running processes."));
}

export async function refreshProcesses(): Promise<void> {
  element("discovery-status").textContent = "กำลังค้นหา process…";
  try {
    [processes, candidates] = await Promise.all([m2.processes(), m2.candidates()]);
    element("discovery-status").textContent = `พบ ${processes.length} processes · candidates ${candidates.length} รายการ`;
    renderProcesses();
  } catch (error) { element("discovery-status").textContent = `Discovery failed: ${message(error)}`; }
}

function input(form: HTMLFormElement, name: string): HTMLInputElement { return form.elements.namedItem(name) as HTMLInputElement; }
function lines(value: string): string[] { return value.split(/\r?\n/).map((line) => line.trim()).filter(Boolean); }
function openProfile(profile?: GameProfile): void {
  editing = profile?.id ?? null;
  const dialog = element("profile-dialog") as HTMLDialogElement;
  const form = element("profile-form") as HTMLFormElement;
  form.reset(); element("profile-error").textContent = "";
  element("profile-dialog-title").textContent = profile ? "Edit Game" : "Add Game";
  if (profile) {
    input(form, "display_name").value = profile.display_name;
    input(form, "method").value = profile.launch.method;
    input(form, "executable").value = profile.launch.executable ?? "";
    input(form, "arguments").value = profile.launch.arguments.join("\n");
    input(form, "process_names").value = profile.detection.process_names.join("\n");
    input(form, "detection_path").value = profile.detection.executable_path ?? "";
  }
  dialog.showModal(); input(form, "display_name").focus();
}

function renderProfiles(): void {
  const list = element("profile-list"); list.replaceChildren();
  if (!profiles.length) list.append(paragraph("No game profiles. Process selection works without a profile."));
  for (const profile of profiles) {
    const row = document.createElement("div"); row.className = "m2-row";
    const details = document.createElement("div"); const name = document.createElement("strong"); name.textContent = profile.display_name; details.append(name);
    details.append(paragraph(`${profile.launch.method.replaceAll("_", " ")} · ${profile.launch.executable ?? "Manual launch"}`));
    const expanded = document.createElement("details");
    const summary = document.createElement("summary"); summary.textContent = "View profile";
    expanded.append(summary,
      paragraph(`ID: ${profile.id} · Schema: ${profile.schema_version}`),
      paragraph(`Arguments: ${profile.launch.arguments.length ? profile.launch.arguments.join(" · ") : "None"}`),
      paragraph(`Detection names: ${profile.detection.process_names.join(", ") || "None"}`),
      paragraph(`Detection path: ${profile.detection.executable_path ?? "None"}`),
      paragraph(`Auto Capture: ${profile.monitoring.auto_capture ? "On" : "Off"}`));
    details.append(expanded);
    const actions = document.createElement("div"); actions.className = "m2-actions";
    actions.append(button("Edit", () => openProfile(profile)), button("Remove", () => void removeProfile(profile)));
    row.append(details, actions); list.append(row);
  }
}

async function refreshCompatibility(): Promise<void> {
  const lists = [element("compatibility-list"), element("library-compatibility-list")];
  try {
    const capabilities = await m2.compatibility();
    const labels: Record<string, string> = { game_detection: "Game detection", frame_capture: "Frame capture", cpu_ram: "CPU / RAM", gpu: "GPU", network: "Network", launch: "Launch support" };
    for (const list of lists) {
      list.replaceChildren();
      for (const capability of capabilities) {
        const row = document.createElement("div"); row.className = "m2-row";
        const details = document.createElement("div");
        const title = document.createElement("strong"); title.textContent = `${labels[capability.id] ?? capability.id} · ${capability.status.replaceAll("_", " ")}`;
        details.append(title, paragraph(capability.reason), paragraph([capability.provider, capability.test_environment, capability.evidence_source].filter(Boolean).join(" · ")));
        row.append(details); list.append(row);
      }
    }
  } catch (error) { for (const list of lists) list.replaceChildren(paragraph(`Compatibility unavailable: ${message(error)}`)); }
}

async function refreshProfiles(): Promise<void> {
  try { profiles = await m2.profiles(); renderProfiles(); renderProcesses(); element("library-status").textContent = `${profiles.length} saved profiles`; }
  catch (error) { element("library-status").textContent = `Could not load profiles: ${message(error)}`; }
}

async function removeProfile(profile: GameProfile): Promise<void> {
  if (!window.confirm(`Remove the profile “${profile.display_name}”?`)) return;
  try { await m2.delete(profile.id); await refreshProfiles(); element("library-status").textContent = `Removed ${profile.display_name} profile.`; }
  catch (error) { element("library-status").textContent = `Could not remove profile: ${message(error)}`; }
}

async function saveProfile(event: SubmitEvent): Promise<void> {
  event.preventDefault(); const form = event.currentTarget as HTMLFormElement;
  const method = input(form, "method").value as ProfileInput["launch"]["method"];
  const data: ProfileInput = {
    display_name: input(form, "display_name").value,
    launch: { method, executable: method === "manual" ? null : input(form, "executable").value.trim(), uri: null, arguments: method === "manual" ? [] : lines(input(form, "arguments").value) },
    detection: { process_names: lines(input(form, "process_names").value), executable_path: input(form, "detection_path").value.trim() || null },
    monitoring: { auto_capture: false },
  };
  try {
    if (editing) await m2.update(editing, data); else await m2.create(data);
    (element("profile-dialog") as HTMLDialogElement).close();
    await refreshProfiles(); element("library-status").textContent = "Profile saved.";
  } catch (error) { element("profile-error").textContent = message(error); }
}

export function setupM2(): void {
  element("refresh-processes").addEventListener("click", () => void refreshProcesses());
  element("process-search").addEventListener("input", renderProcesses);
  element("add-profile").addEventListener("click", () => openProfile());
  element("cancel-profile").addEventListener("click", () => (element("profile-dialog") as HTMLDialogElement).close());
  element("profile-form").addEventListener("submit", (event) => void saveProfile(event));
  void refreshProcesses(); void refreshProfiles(); void refreshCompatibility();
}
