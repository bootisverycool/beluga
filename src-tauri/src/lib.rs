pub mod browser;
pub mod cdp;
pub mod commands;
pub mod db;
pub mod models;
pub mod proxy_relay;
pub mod stealth;

use browser::BrowserManager;
use commands::AppState;
use db::Database;
use std::path::PathBuf;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let base_dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("beluga");

    let db = Database::init(base_dir).expect("Failed to initialize Beluga database");
    let state = AppState {
        db,
        browser: BrowserManager::new(),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::clone_profile,
            commands::delete_profiles,
            commands::bulk_add_tag,
            commands::generate_fingerprint,
            commands::launch_profile,
            commands::stop_profile,
            commands::get_running_profiles,
            commands::list_proxies,
            commands::create_proxy,
            commands::bulk_import_proxies,
            commands::test_proxy,
            commands::delete_proxies,
            commands::list_tags,
            commands::create_tag,
            commands::delete_tag,
            commands::list_extensions,
            commands::add_extension,
            commands::toggle_extension_global,
            commands::delete_extension,
            commands::get_settings,
            commands::save_settings,
            commands::get_detected_browsers,
            commands::list_statuses,
            commands::save_status,
            commands::delete_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Beluga");
}
