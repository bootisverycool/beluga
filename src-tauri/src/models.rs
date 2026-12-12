use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fingerprint {
    pub os: String,
    pub user_agent: String,
    pub platform: String,
    pub screen_width: u32,
    pub screen_height: u32,
    pub hardware_concurrency: u32,
    pub device_memory: u32,
    pub webgl_vendor: String,
    pub webgl_renderer: String,
    pub canvas_noise_seed: u64,
    pub audio_noise_seed: u64,
    pub webrtc_mode: String, // "altered" | "disabled" | "real"
    pub timezone: String,
    pub locale: String,
    pub do_not_track: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub status: String,
    pub notes: String,
    pub proxy_id: Option<String>,
    pub fingerprint: Fingerprint,
    pub startup_urls: Vec<String>,
    pub cookies_json: String,
    pub tags: Vec<String>,
    pub extension_ids: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
    pub last_launched_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileInput {
    pub name: String,
    pub status: Option<String>,
    pub notes: Option<String>,
    pub proxy_id: Option<String>,
    pub fingerprint: Option<Fingerprint>,
    pub startup_urls: Option<Vec<String>>,
    pub cookies_json: Option<String>,
    pub tags: Option<Vec<String>>,
    pub extension_ids: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyItem {
    pub id: String,
    pub name: String,
    pub proxy_type: String, // "http" | "https" | "socks4" | "socks5"
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub last_ip: Option<String>,
    pub last_country: Option<String>,
    pub last_latency_ms: Option<u64>,
    pub status: String, // "unchecked" | "active" | "dead"
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyInput {
    pub name: Option<String>,
    pub proxy_type: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyCheckResult {
    pub proxy_id: String,
    pub ok: bool,
    pub ip: Option<String>,
    pub country: Option<String>,
    pub latency_ms: Option<u64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionItem {
    pub id: String,
    pub name: String,
    pub path: String,
    pub enabled_globally: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub browser_path: String,
    pub data_dir: String,
    pub default_startup_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedBrowser {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileStatus {
    pub name: String,
    pub color: String,
}
