fn main() {
    let app_manifest = tauri_build::AppManifest::new().commands(&[
        "get_app_status",
        "list_running_processes",
        "discover_game_processes",
        "validate_process_identity",
        "get_game_profiles",
        "get_game_profile",
        "create_game_profile",
        "update_game_profile",
        "delete_game_profile",
        "validate_game_profile",
        "get_compatibility_status",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(app_manifest))
        .expect("failed to build the Tauri application manifest");
}
