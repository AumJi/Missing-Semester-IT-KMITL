use crate::application::{AppError, AppState, AppStatus};
use crate::{compatibility, detection, discovery, library};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: &'static str,
    pub message: String,
}
fn failure(code: &'static str, message: String) -> CommandError {
    CommandError { code, message }
}
fn library_error(message: String) -> CommandError {
    failure("library_error", message)
}
fn game_library(state: &AppState) -> Result<&library::Library, CommandError> {
    state.library.as_ref().ok_or_else(|| {
        failure(
            "library_error",
            "Local application data directory unavailable".into(),
        )
    })
}

#[tauri::command]
pub(crate) fn get_app_status(state: tauri::State<'_, AppState>) -> Result<AppStatus, AppError> {
    state.status()
}

#[tauri::command]
pub async fn list_running_processes() -> Result<Vec<discovery::ProcessInfo>, CommandError> {
    tauri::async_runtime::spawn_blocking(discovery::list_processes)
        .await
        .map_err(|e| failure("discovery_error", e.to_string()))?
        .map_err(|e| failure("discovery_error", e))
}

#[tauri::command]
pub async fn discover_game_processes(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<detection::Candidate>, CommandError> {
    let profiles = game_library(&state)?.list().map_err(library_error)?;
    let processes = list_running_processes().await?;
    Ok(detection::detect(processes, &profiles))
}

#[tauri::command]
pub async fn validate_process_identity(
    pid: u32,
    creation_ts_ms: u64,
) -> Result<discovery::ProcessInfo, CommandError> {
    tauri::async_runtime::spawn_blocking(move || discovery::validate_identity(pid, creation_ts_ms))
        .await
        .map_err(|e| failure("identity_error", e.to_string()))?
        .map_err(|e| failure("identity_error", e))
}

#[tauri::command]
pub fn get_game_profiles(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<library::GameProfile>, CommandError> {
    game_library(&state)?.list().map_err(library_error)
}

#[tauri::command]
pub fn get_game_profile(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<library::GameProfile, CommandError> {
    game_library(&state)?
        .list()
        .map_err(library_error)?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| failure("not_found", "Profile not found".into()))
}

#[tauri::command]
pub fn validate_game_profile(input: library::ProfileInput) -> Result<(), CommandError> {
    library::validate_input(&input).map_err(|e| failure("validation_error", e))
}

#[tauri::command]
pub fn create_game_profile(
    state: tauri::State<'_, AppState>,
    input: library::ProfileInput,
) -> Result<library::GameProfile, CommandError> {
    game_library(&state)?.create(input).map_err(library_error)
}

#[tauri::command]
pub fn update_game_profile(
    state: tauri::State<'_, AppState>,
    id: String,
    input: library::ProfileInput,
) -> Result<library::GameProfile, CommandError> {
    game_library(&state)?
        .update(&id, input)
        .map_err(library_error)
}

#[tauri::command]
pub fn delete_game_profile(
    state: tauri::State<'_, AppState>,
    id: String,
) -> Result<(), CommandError> {
    game_library(&state)?.delete(&id).map_err(library_error)
}

#[tauri::command]
pub fn get_compatibility_status() -> Vec<compatibility::Capability> {
    compatibility::historical_findings()
}
