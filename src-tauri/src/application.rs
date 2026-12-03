use crate::library::Library;
use serde::Serialize;

/// Foundation status consumed by the main window.
#[derive(Clone, Copy, Serialize)]
pub(crate) struct AppStatus {
    app_version: &'static str,
    session_state: SessionState,
    auto_capture_enabled: bool,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum SessionState {
    Idle,
}

/// User-facing errors shared by commands and the reserved `app:error` event.
#[derive(Clone, Copy, Serialize)]
pub(crate) struct AppError {
    code: AppErrorCode,
    message: &'static str,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum AppErrorCode {
    LocalDataDirectoryUnavailable,
}

impl AppError {
    pub(crate) fn local_data_directory_unavailable() -> Self {
        Self {
            code: AppErrorCode::LocalDataDirectoryUnavailable,
            message: "Windows could not resolve the local app data folder. Try reopening the app from your Windows account.",
        }
    }
}

pub(crate) struct AppState {
    status: Result<AppStatus, AppError>,
    pub library: Option<Library>,
}

impl AppState {
    pub(crate) fn new(local_data_ready: Result<(), AppError>, library: Option<Library>) -> Self {
        Self {
            status: local_data_ready.map(|()| AppStatus {
                app_version: env!("CARGO_PKG_VERSION"),
                session_state: SessionState::Idle,
                auto_capture_enabled: false,
            }),
            library,
        }
    }

    pub(crate) fn status(&self) -> Result<AppStatus, AppError> {
        self.status
    }
}
