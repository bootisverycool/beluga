use crate::browser::{detect_browsers, BrowserManager};
use crate::db::Database;
use crate::models::{
    AppSettings, DetectedBrowser, ExtensionItem, Fingerprint, Profile, ProfileInput, ProfileStatus,
    ProxyCheckResult, ProxyInput, ProxyItem, Tag,
};
use crate::proxy_relay::{check_proxy, parse_proxy_line};
use crate::stealth::generate_random_fingerprint;
use tauri::State;

pub struct AppState {
    pub db: Database,
    pub browser: BrowserManager,
}

// ---------------- PROFILES ----------------

#[tauri::command]
pub fn list_profiles(state: State<AppState>) -> Result<Vec<Profile>, String> {
    state.db.list_profiles()
}

#[tauri::command]
pub fn create_profile(state: State<AppState>, input: ProfileInput) -> Result<Profile, String> {
    state.db.create_profile(input)
}

#[tauri::command]
pub fn update_profile(
    state: State<AppState>,
    id: String,
    input: ProfileInput,
) -> Result<Profile, String> {
    state.db.update_profile(&id, input)
}

#[tauri::command]
pub fn clone_profile(state: State<AppState>, id: String) -> Result<Profile, String> {
    state.db.clone_profile(&id)
}

#[tauri::command]
pub fn delete_profiles(state: State<AppState>, ids: Vec<String>) -> Result<(), String> {
    for id in &ids {
        let _ = state.browser.stop_profile(id);
    }
    state.db.delete_profiles(&ids)
}

#[tauri::command]
pub fn bulk_add_tag(
    state: State<AppState>,
    profile_ids: Vec<String>,
    tag: String,
) -> Result<(), String> {
    state.db.bulk_add_tag(&profile_ids, &tag)
}

#[tauri::command]
pub fn generate_fingerprint(os: String) -> Fingerprint {
    generate_random_fingerprint(&os)
}

// ---------------- BROWSER LIFECYCLE ----------------

#[tauri::command]
pub async fn launch_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let profile = state.db.get_profile(&id)?;
    let proxy = match &profile.proxy_id {
        Some(pid) => state.db.get_proxy(pid).ok(),
        None => None,
    };
    let extensions = state.db.list_extensions()?;
    let settings = state.db.get_settings()?;
    let profiles_dir = state.db.profiles_dir();

    state
        .browser
        .launch_profile(
            &profile,
            proxy.as_ref(),
            &extensions,
            &settings.browser_path,
            &profiles_dir,
            &settings.default_startup_url,
        )
        .await?;

    let _ = state.db.mark_profile_launched(&id);
    Ok(())
}

#[tauri::command]
pub fn stop_profile(state: State<AppState>, id: String) -> Result<(), String> {
    state.browser.stop_profile(&id)
}

#[tauri::command]
pub fn get_running_profiles(state: State<AppState>) -> Vec<String> {
    state.browser.running_ids()
}

// ---------------- PROXIES ----------------

#[tauri::command]
pub fn list_proxies(state: State<AppState>) -> Result<Vec<ProxyItem>, String> {
    state.db.list_proxies()
}

#[tauri::command]
pub fn create_proxy(state: State<AppState>, input: ProxyInput) -> Result<ProxyItem, String> {
    state.db.create_proxy(input)
}

#[tauri::command]
pub fn bulk_import_proxies(state: State<AppState>, text: String) -> Result<Vec<ProxyItem>, String> {
    let mut created = Vec::new();
    for line in text.lines() {
        if let Some(input) = parse_proxy_line(line) {
            if let Ok(item) = state.db.create_proxy(input) {
                created.push(item);
            }
        }
    }
    Ok(created)
}

#[tauri::command]
pub async fn test_proxy(state: State<'_, AppState>, id: String) -> Result<ProxyCheckResult, String> {
    let proxy = state.db.get_proxy(&id)?;
    let res = check_proxy(&proxy).await;
    let status = if res.ok { "active" } else { "dead" };
    let _ = state.db.update_proxy_check(
        &id,
        status,
        res.ip.clone(),
        res.country.clone(),
        res.latency_ms,
    );
    Ok(res)
}

#[tauri::command]
pub fn delete_proxies(state: State<AppState>, ids: Vec<String>) -> Result<(), String> {
    state.db.delete_proxies(&ids)
}

// ---------------- TAGS ----------------

#[tauri::command]
pub fn list_tags(state: State<AppState>) -> Result<Vec<Tag>, String> {
    state.db.list_tags()
}

#[tauri::command]
pub fn create_tag(state: State<AppState>, name: String) -> Result<Tag, String> {
    state.db.create_tag(&name)
}

#[tauri::command]
pub fn delete_tag(state: State<AppState>, name: String) -> Result<(), String> {
    state.db.delete_tag(&name)
}

// ---------------- EXTENSIONS ----------------

#[tauri::command]
pub fn list_extensions(state: State<AppState>) -> Result<Vec<ExtensionItem>, String> {
    state.db.list_extensions()
}

#[tauri::command]
pub fn add_extension(
    state: State<AppState>,
    name: String,
    path: String,
    enabled_globally: bool,
) -> Result<ExtensionItem, String> {
    state.db.add_extension(&name, &path, enabled_globally)
}

#[tauri::command]
pub fn toggle_extension_global(
    state: State<AppState>,
    id: String,
    enabled_globally: bool,
) -> Result<(), String> {
    state.db.toggle_extension_global(&id, enabled_globally)
}

#[tauri::command]
pub fn delete_extension(state: State<AppState>, id: String) -> Result<(), String> {
    state.db.delete_extension(&id)
}

// ---------------- SETTINGS ----------------

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<AppSettings, String> {
    state.db.get_settings()
}

#[tauri::command]
pub fn save_settings(state: State<AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    state.db.save_settings(&settings)
}

#[tauri::command]
pub fn get_detected_browsers() -> Vec<DetectedBrowser> {
    detect_browsers()
}

// ---------------- STATUSES ----------------

#[tauri::command]
pub fn list_statuses(state: State<AppState>) -> Result<Vec<ProfileStatus>, String> {
    state.db.list_statuses()
}

#[tauri::command]
pub fn save_status(
    state: State<AppState>,
    name: String,
    color: String,
) -> Result<ProfileStatus, String> {
    state.db.save_status(&name, &color)
}

#[tauri::command]
pub fn delete_status(state: State<AppState>, name: String) -> Result<(), String> {
    state.db.delete_status(&name)
}
