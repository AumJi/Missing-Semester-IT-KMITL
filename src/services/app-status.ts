import { invoke } from "@tauri-apps/api/core";

export interface AppStatus {
  app_version: string;
  session_state: "idle";
  auto_capture_enabled: boolean;
}

export interface AppError {
  code: "local_data_directory_unavailable";
  message: string;
}

export interface AppEvents {
  "app:error": AppError;
}

export function getAppStatus(): Promise<AppStatus> {
  return invoke<AppStatus>("get_app_status");
}

export function appErrorMessage(error: unknown): string {
  if (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    error.code === "local_data_directory_unavailable" &&
    "message" in error &&
    typeof error.message === "string"
  ) {
    return error.message;
  }

  return "Could not reach the local monitoring backend. Try connecting again.";
}
