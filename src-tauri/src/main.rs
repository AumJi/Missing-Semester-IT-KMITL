#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod application;
mod commands;
mod compatibility;
mod detection;
mod discovery;
mod library;

use application::{AppError, AppState};
use tauri::{Builder, Manager, Runtime};

fn with_foundation<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    builder
        .setup(|app| {
            let local_dir = app.path().app_local_data_dir();
            let local_data_ready = local_dir.as_ref().map(|_| ()).map_err(|_| {
                log::warn!("Windows did not resolve the per-user application data directory");
                AppError::local_data_directory_unavailable()
            });
            if local_data_ready.is_ok() {
                log::info!("Application foundation initialized");
            }
            let library = local_dir
                .ok()
                .map(|path| library::Library::new(path.join("profiles.json")));
            app.manage(AppState::new(local_data_ready, library));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_status,
            commands::list_running_processes,
            commands::discover_game_processes,
            commands::validate_process_identity,
            commands::get_game_profiles,
            commands::get_game_profile,
            commands::create_game_profile,
            commands::update_game_profile,
            commands::delete_game_profile,
            commands::validate_game_profile,
            commands::get_compatibility_status
        ])
}

fn main() {
    let logging = tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .build();

    with_foundation(Builder::default().plugin(logging))
        .run(tauri::generate_context!())
        .expect("failed to run the game performance monitor");
}

#[cfg(test)]
mod tests {
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;
    use tauri::{Manager, RunEvent, WebviewWindowBuilder};

    fn command_request(origin: &str, command: &str) -> InvokeRequest {
        InvokeRequest {
            cmd: command.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: origin.parse().unwrap(),
            body: InvokeBody::default(),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        }
    }

    #[test]
    fn app_status_is_allowed_only_in_the_local_main_window() {
        let app = super::with_foundation(mock_builder())
            .build(tauri::generate_context!())
            .unwrap();
        app.run_return(|app, event| {
            if !matches!(event, RunEvent::Ready) {
                return;
            }
            let main = app.get_webview_window("main").unwrap();
            let other = WebviewWindowBuilder::new(app, "other", Default::default())
                .build()
                .unwrap();
            let local_origin = "http://tauri.localhost";
            let status = get_ipc_response(&main, command_request(local_origin, "get_app_status"))
                .unwrap()
                .deserialize::<serde_json::Value>()
                .unwrap();
            assert_eq!(
                status,
                serde_json::json!({
                    "app_version": env!("CARGO_PKG_VERSION"),
                    "session_state": "idle",
                    "auto_capture_enabled": false
                })
            );

            let compatibility = get_ipc_response(
                &main,
                command_request(local_origin, "get_compatibility_status"),
            )
            .unwrap()
            .deserialize::<serde_json::Value>()
            .unwrap();
            assert_eq!(compatibility.as_array().unwrap().len(), 6);

            for command in ["get_app_status", "get_compatibility_status"] {
                for (window, origin) in [(&other, local_origin), (&main, "https://example.invalid")]
                {
                    let result =
                        get_ipc_response(window, command_request(origin, command)).unwrap_err();
                    assert!(result.as_str().unwrap_or_default().contains("not allowed"));
                }
            }

            other.destroy().unwrap();
            main.destroy().unwrap();
        });
    }

    #[test]
    fn local_data_error_has_a_stable_code_and_user_message() {
        let state = super::AppState::new(
            Err(super::AppError::local_data_directory_unavailable()),
            None,
        );
        let error = state.status().err().expect("expected unavailable app data");
        let payload = serde_json::to_value(error).unwrap();

        assert_eq!(payload["code"], "local_data_directory_unavailable");
        assert!(!payload["message"].as_str().unwrap().is_empty());
    }
}
