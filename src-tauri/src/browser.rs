use crate::cdp::spawn_cdp_controller;
use crate::models::{DetectedBrowser, ExtensionItem, Profile, ProxyItem};
use crate::proxy_relay::start_http_auth_relay;
use crate::stealth::write_stealth_extension;
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;
use tokio::sync::oneshot;

pub struct RunningProfile {
    pub child: Child,
    pub relay_shutdown: Option<oneshot::Sender<()>>,
    pub cdp_shutdown: Option<oneshot::Sender<()>>,
}

pub struct BrowserManager {
    pub running: Mutex<HashMap<String, RunningProfile>>,
}

impl BrowserManager {
    pub fn new() -> Self {
        Self {
            running: Mutex::new(HashMap::new()),
        }
    }

    pub fn running_ids(&self) -> Vec<String> {
        let mut map = match self.running.lock() {
            Ok(m) => m,
            Err(_) => return vec![],
        };
        let mut exited = Vec::new();
        for (id, rp) in map.iter_mut() {
            if let Ok(Some(_)) = rp.child.try_wait() {
                exited.push(id.clone());
            }
        }
        for id in exited {
            if let Some(mut rp) = map.remove(&id) {
                if let Some(tx) = rp.relay_shutdown.take() {
                    let _ = tx.send(());
                }
                if let Some(tx) = rp.cdp_shutdown.take() {
                    let _ = tx.send(());
                }
            }
        }
        map.keys().cloned().collect()
    }

    pub fn stop_profile(&self, profile_id: &str) -> Result<(), String> {
        let mut map = self.running.lock().map_err(|e| e.to_string())?;
        if let Some(mut rp) = map.remove(profile_id) {
            let _ = rp.child.kill();
            let _ = rp.child.wait();
            if let Some(tx) = rp.relay_shutdown.take() {
                let _ = tx.send(());
            }
            if let Some(tx) = rp.cdp_shutdown.take() {
                let _ = tx.send(());
            }
        }
        Ok(())
    }

    pub async fn launch_profile(
        &self,
        profile: &Profile,
        proxy: Option<&ProxyItem>,
        extensions: &[ExtensionItem],
        browser_path: &str,
        profiles_base_dir: &Path,
        default_startup_url: &str,
    ) -> Result<(), String> {
        // Already running?
        if self.running_ids().contains(&profile.id) {
            return Err("Profile is already running".to_string());
        }

        let exe = if !browser_path.trim().is_empty() && Path::new(browser_path).exists() {
            browser_path.to_string()
        } else {
            detect_browsers()
                .into_iter()
                .next()
                .map(|b| b.path)
                .ok_or_else(|| {
                    "No Chromium-based browser found. Please set a browser path in Settings."
                        .to_string()
                })?
        };

        let profile_dir = profiles_base_dir.join(&profile.id);
        let user_data_dir = profile_dir.join("user-data");
        std::fs::create_dir_all(&user_data_dir)
            .map_err(|e| format!("Failed to create profile user-data dir: {}", e))?;

        // Enforce WebRTC leak protection & set Chrome's profile name in Default/Preferences
        apply_profile_preferences(&user_data_dir, &profile.name, &profile.fingerprint.webrtc_mode);

        // Generate per-profile MV3 stealth extension
        let stealth_dir = write_stealth_extension(&profile_dir, &profile.fingerprint)?;

        // Collect all extensions: stealth + global + profile-assigned
        let mut user_ext_paths: Vec<String> = Vec::new();
        for ext in extensions {
            if (ext.enabled_globally || profile.extension_ids.contains(&ext.id))
                && Path::new(&ext.path).exists()
            {
                user_ext_paths.push(ext.path.clone());
            }
        }
        let mut ext_paths: Vec<String> = vec![stealth_dir.to_string_lossy().to_string()];
        ext_paths.extend(user_ext_paths.iter().cloned());

        // Allocate an ephemeral local port for Chrome DevTools Protocol (CDP)
        // Used to inject cookies, load extensions (Chrome 137+), and arm WebGL/fingerprint stealth
        let cdp_port = pick_free_port()?;

        let mut args: Vec<String> = vec![
            format!("--user-data-dir={}", user_data_dir.to_string_lossy()),
            format!("--remote-debugging-port={}", cdp_port),
            "--enable-unsafe-extension-debugging".to_string(),
            format!("--load-extension={}", ext_paths.join(",")),
            "--disable-features=DisableLoadExtensionCommandLineSwitch".to_string(),
            format!("--user-agent={}", profile.fingerprint.user_agent),
            format!("--lang={}", profile.fingerprint.locale),
            format!(
                "--window-size={},{}",
                profile.fingerprint.screen_width.min(1440),
                profile.fingerprint.screen_height.min(900)
            ),
            "--no-first-run".to_string(),
            "--no-default-browser-check".to_string(),
        ];

        // Prevent WebRTC from leaking the real IP via direct non-proxied UDP/STUN packets
        if profile.fingerprint.webrtc_mode != "real" {
            args.push("--force-webrtc-ip-handling-policy=disable_non_proxied_udp".to_string());
            args.push("--enforce-webrtc-ip-permission-check".to_string());
        }

        // Configure proxy (with local auth relay if username/password present on HTTP/HTTPS)
        let mut relay_shutdown: Option<oneshot::Sender<()>> = None;
        if let Some(p) = proxy {
            let has_auth = p
                .username
                .as_deref()
                .map(|u| !u.is_empty())
                .unwrap_or(false);
            if has_auth && (p.proxy_type == "http" || p.proxy_type == "https") {
                let (local_port, tx) = start_http_auth_relay(
                    p.host.clone(),
                    p.port,
                    p.username.clone().unwrap_or_default(),
                    p.password.clone().unwrap_or_default(),
                )
                .await?;
                relay_shutdown = Some(tx);
                args.push(format!("--proxy-server=http://127.0.0.1:{}", local_port));
            } else {
                args.push(format!(
                    "--proxy-server={}://{}:{}",
                    p.proxy_type, p.host, p.port
                ));
            }
        }

        // Collect startup URLs — CDP controller will navigate after injecting cookies & stealth
        let mut startup_urls: Vec<String> = profile
            .startup_urls
            .iter()
            .map(|u| u.trim().to_string())
            .filter(|u| !u.is_empty())
            .collect();
        if startup_urls.is_empty() && !default_startup_url.trim().is_empty() {
            startup_urls.push(default_startup_url.trim().to_string());
        }

        // Start on about:blank so cookies & stealth are armed before any real site loads
        args.push("about:blank".to_string());

        let child = Command::new(&exe)
            .args(&args)
            .spawn()
            .map_err(|e| format!("Failed to launch browser ({}): {}", exe, e))?;

        let (cdp_tx, cdp_rx) = oneshot::channel::<()>();
        spawn_cdp_controller(
            cdp_port,
            profile.fingerprint.clone(),
            profile.cookies_json.clone(),
            startup_urls,
            user_ext_paths,
            cdp_rx,
        );

        let mut map = self.running.lock().map_err(|e| e.to_string())?;
        map.insert(
            profile.id.clone(),
            RunningProfile {
                child,
                relay_shutdown,
                cdp_shutdown: Some(cdp_tx),
            },
        );
        Ok(())
    }
}

fn pick_free_port() -> Result<u16, String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Failed to allocate CDP port: {}", e))?;
    let port = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .port();
    Ok(port)
}

fn apply_profile_preferences(user_data_dir: &Path, profile_name: &str, webrtc_mode: &str) {
    let default_dir = user_data_dir.join("Default");
    let _ = std::fs::create_dir_all(&default_dir);
    let prefs_path = default_dir.join("Preferences");

    let mut root: serde_json::Value = std::fs::read_to_string(&prefs_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    if let Some(obj) = root.as_object_mut() {
        let policy = if webrtc_mode == "real" {
            "default"
        } else {
            "disable_non_proxied_udp"
        };
        let allow_non_proxied = webrtc_mode == "real";
        obj.insert(
            "webrtc".to_string(),
            serde_json::json!({
                "ip_handling_policy": policy,
                "multiple_routes_enabled": allow_non_proxied,
                "nonproxied_udp_enabled": allow_non_proxied
            }),
        );

        let profile_obj = obj
            .entry("profile".to_string())
            .or_insert_with(|| serde_json::json!({}));
        if let Some(p) = profile_obj.as_object_mut() {
            p.insert("name".to_string(), serde_json::json!(profile_name));
            p.insert("using_default_name".to_string(), serde_json::json!(false));
        }
    }

    if let Ok(serialized) = serde_json::to_string(&root) {
        let _ = std::fs::write(&prefs_path, serialized);
    }

    // Also update Local State info_cache so Chrome's avatar tooltip & profile header use the Beluga profile name
    let local_state_path = user_data_dir.join("Local State");
    let mut ls: serde_json::Value = std::fs::read_to_string(&local_state_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}));

    if let Some(ls_obj) = ls.as_object_mut() {
        let profile_sec = ls_obj
            .entry("profile".to_string())
            .or_insert_with(|| serde_json::json!({}));
        if let Some(p_obj) = profile_sec.as_object_mut() {
            let cache = p_obj
                .entry("info_cache".to_string())
                .or_insert_with(|| serde_json::json!({}));
            if let Some(c_obj) = cache.as_object_mut() {
                let def = c_obj
                    .entry("Default".to_string())
                    .or_insert_with(|| serde_json::json!({}));
                if let Some(d_obj) = def.as_object_mut() {
                    d_obj.insert("name".to_string(), serde_json::json!(profile_name));
                    d_obj.insert("shortcut_name".to_string(), serde_json::json!(profile_name));
                    d_obj.insert("is_using_default_name".to_string(), serde_json::json!(false));
                }
            }
        }
    }

    if let Ok(serialized) = serde_json::to_string(&ls) {
        let _ = std::fs::write(&local_state_path, serialized);
    }
}

pub fn detect_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    let mut candidates: Vec<(&str, PathBuf)> = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let program_files = std::env::var("PROGRAMFILES").unwrap_or_else(|_| "C:\\Program Files".into());
        let program_files_x86 =
            std::env::var("PROGRAMFILES(X86)").unwrap_or_else(|_| "C:\\Program Files (x86)".into());

        candidates.push(("Google Chrome", PathBuf::from(&program_files).join("Google\\Chrome\\Application\\chrome.exe")));
        candidates.push(("Google Chrome (x86)", PathBuf::from(&program_files_x86).join("Google\\Chrome\\Application\\chrome.exe")));
        candidates.push(("Google Chrome (User)", PathBuf::from(&local_app_data).join("Google\\Chrome\\Application\\chrome.exe")));
        candidates.push(("Brave Browser", PathBuf::from(&program_files).join("BraveSoftware\\Brave-Browser\\Application\\brave.exe")));
        candidates.push(("Brave Browser (User)", PathBuf::from(&local_app_data).join("BraveSoftware\\Brave-Browser\\Application\\brave.exe")));
        candidates.push(("Microsoft Edge", PathBuf::from(&program_files_x86).join("Microsoft\\Edge\\Application\\msedge.exe")));
        candidates.push(("Chromium", PathBuf::from(&local_app_data).join("Chromium\\Application\\chrome.exe")));
    }

    #[cfg(target_os = "macos")]
    {
        candidates.push(("Google Chrome", PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")));
        candidates.push(("Brave Browser", PathBuf::from("/Applications/Brave Browser.app/Contents/MacOS/Brave Browser")));
        candidates.push(("Chromium", PathBuf::from("/Applications/Chromium.app/Contents/MacOS/Chromium")));
    }

    #[cfg(target_os = "linux")]
    {
        candidates.push(("Google Chrome", PathBuf::from("/usr/bin/google-chrome")));
        candidates.push(("Chromium", PathBuf::from("/usr/bin/chromium")));
        candidates.push(("Chromium Browser", PathBuf::from("/usr/bin/chromium-browser")));
        candidates.push(("Brave Browser", PathBuf::from("/usr/bin/brave-browser")));
    }

    for (name, path) in candidates {
        if path.exists() {
            found.push(DetectedBrowser {
                name: name.to_string(),
                path: path.to_string_lossy().to_string(),
            });
        }
    }

    found
}
