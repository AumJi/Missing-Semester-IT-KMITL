import { invoke } from "@tauri-apps/api/core";

export interface ProcessInfo {
  pid: number; creation_ts_ms: number | null; executable_name: string; executable_path: string | null;
  parent_pid: number | null; window_title: string | null; is_foreground: boolean;
  access_error: number | null; path_error: number | null; identity_error: number | null; discovered_ts_ms: number;
}
export interface Candidate { process: ProcessInfo; confidence: "high" | "medium" | "low" | "ambiguous"; evidence: string[]; matched_profile_id: string | null }
export interface ProfileInput {
  display_name: string;
  launch: { method: "manual" | "direct_executable" | "configured_launcher"; executable: string | null; uri: null; arguments: string[] };
  detection: { process_names: string[]; executable_path: string | null };
  monitoring: { auto_capture: false };
}
export interface GameProfile extends ProfileInput { schema_version: number; id: string; created_ts_ms: number; updated_ts_ms: number }
export interface Capability { id: string; status: "available" | "limited" | "unavailable" | "not_tested"; reason: string; evidence_source: string; test_environment: string | null; provider: string | null; last_verified_ts_ms: number | null }
export const m2 = {
  processes: () => invoke<ProcessInfo[]>("list_running_processes"),
  candidates: () => invoke<Candidate[]>("discover_game_processes"),
  validateIdentity: (pid: number, creation_ts_ms: number) => invoke<ProcessInfo>("validate_process_identity", { pid, creationTsMs: creation_ts_ms }),
  profiles: () => invoke<GameProfile[]>("get_game_profiles"),
  create: (input: ProfileInput) => invoke<GameProfile>("create_game_profile", { input }),
  update: (id: string, input: ProfileInput) => invoke<GameProfile>("update_game_profile", { id, input }),
  delete: (id: string) => invoke<void>("delete_game_profile", { id }),
  compatibility: () => invoke<Capability[]>("get_compatibility_status"),
};
