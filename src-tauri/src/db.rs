use crate::models::{
    AppSettings, ExtensionItem, Fingerprint, Profile, ProfileInput, ProfileStatus, ProxyInput,
    ProxyItem, Tag,
};
use crate::stealth::generate_random_fingerprint;
use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

pub struct Database {
    pub conn: Mutex<Connection>,
    pub base_dir: PathBuf,
}

impl Database {
    pub fn init(base_dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&base_dir)
            .map_err(|e| format!("Failed to create app data dir: {}", e))?;
        let db_path = base_dir.join("beluga.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open SQLite database: {}", e))?;

        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS proxies (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                proxy_type TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                username TEXT,
                password TEXT,
                last_ip TEXT,
                last_country TEXT,
                last_latency_ms INTEGER,
                status TEXT NOT NULL DEFAULT 'unchecked',
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'Ready',
                notes TEXT NOT NULL DEFAULT '',
                proxy_id TEXT,
                fingerprint_json TEXT NOT NULL,
                startup_urls_json TEXT NOT NULL DEFAULT '[]',
                cookies_json TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                last_launched_at TEXT,
                FOREIGN KEY (proxy_id) REFERENCES proxies(id) ON DELETE SET NULL
            );

            CREATE TABLE IF NOT EXISTS tags (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL UNIQUE,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profile_tags (
                profile_id TEXT NOT NULL,
                tag_name TEXT NOT NULL,
                PRIMARY KEY (profile_id, tag_name),
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS extensions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                enabled_globally INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS profile_extensions (
                profile_id TEXT NOT NULL,
                extension_id TEXT NOT NULL,
                PRIMARY KEY (profile_id, extension_id),
                FOREIGN KEY (profile_id) REFERENCES profiles(id) ON DELETE CASCADE,
                FOREIGN KEY (extension_id) REFERENCES extensions(id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS statuses (
                name TEXT PRIMARY KEY,
                color TEXT NOT NULL
            );

            INSERT OR IGNORE INTO statuses (name, color) VALUES ('Ready', '#3b82f6');
            INSERT OR IGNORE INTO statuses (name, color) VALUES ('Active', '#22c55e');
            INSERT OR IGNORE INTO statuses (name, color) VALUES ('Warmup', '#eab308');
            INSERT OR IGNORE INTO statuses (name, color) VALUES ('Banned', '#ef4444');
            ",
        )
        .map_err(|e| format!("Failed to initialize schema: {}", e))?;

        Ok(Self {
            conn: Mutex::new(conn),
            base_dir,
        })
    }

    pub fn profiles_dir(&self) -> PathBuf {
        let settings = self.get_settings().unwrap_or_else(|_| AppSettings {
            browser_path: String::new(),
            data_dir: self.base_dir.join("profiles").to_string_lossy().to_string(),
            default_startup_url: String::new(),
        });
        if settings.data_dir.trim().is_empty() {
            self.base_dir.join("profiles")
        } else {
            PathBuf::from(settings.data_dir)
        }
    }

    // ---------------- SETTINGS ----------------

    pub fn get_settings(&self) -> Result<AppSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let get_val = |k: &str| -> String {
            conn.query_row("SELECT value FROM settings WHERE key = ?1", params![k], |r| r.get(0))
                .optional()
                .ok()
                .flatten()
                .unwrap_or_default()
        };
        let mut data_dir = get_val("data_dir");
        if data_dir.is_empty() {
            data_dir = self.base_dir.join("profiles").to_string_lossy().to_string();
        }
        Ok(AppSettings {
            browser_path: get_val("browser_path"),
            data_dir,
            default_startup_url: get_val("default_startup_url"),
        })
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<AppSettings, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let pairs = [
            ("browser_path", settings.browser_path.as_str()),
            ("data_dir", settings.data_dir.as_str()),
            ("default_startup_url", settings.default_startup_url.as_str()),
        ];
        for (k, v) in pairs {
            conn.execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![k, v],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(settings.clone())
    }

    // ---------------- PROFILES ----------------

    fn fetch_profile_tags(conn: &Connection, profile_id: &str) -> Vec<String> {
        let mut stmt = match conn.prepare("SELECT tag_name FROM profile_tags WHERE profile_id = ?1 ORDER BY tag_name ASC") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        stmt.query_map(params![profile_id], |r| r.get(0))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default()
    }

    fn fetch_profile_extensions(conn: &Connection, profile_id: &str) -> Vec<String> {
        let mut stmt = match conn.prepare("SELECT extension_id FROM profile_extensions WHERE profile_id = ?1") {
            Ok(s) => s,
            Err(_) => return vec![],
        };
        stmt.query_map(params![profile_id], |r| r.get(0))
            .map(|rows| rows.filter_map(|r| r.ok()).collect())
            .unwrap_or_default()
    }

    pub fn list_profiles(&self) -> Result<Vec<Profile>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, status, notes, proxy_id, fingerprint_json, startup_urls_json, cookies_json, created_at, updated_at, last_launched_at
                 FROM profiles ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let fp_json: String = row.get(5)?;
                let urls_json: String = row.get(6)?;
                let fingerprint: Fingerprint =
                    serde_json::from_str(&fp_json).unwrap_or_else(|_| generate_random_fingerprint("windows"));
                let startup_urls: Vec<String> = serde_json::from_str(&urls_json).unwrap_or_default();
                Ok((
                    id,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    fingerprint,
                    startup_urls,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, Option<String>>(10)?,
                ))
            })
            .map_err(|e| e.to_string())?;

        let mut profiles = Vec::new();
        for item in rows {
            let (id, name, status, notes, proxy_id, fingerprint, startup_urls, cookies_json, created_at, updated_at, last_launched_at) =
                item.map_err(|e| e.to_string())?;
            let tags = Self::fetch_profile_tags(&conn, &id);
            let extension_ids = Self::fetch_profile_extensions(&conn, &id);
            profiles.push(Profile {
                id,
                name,
                status,
                notes,
                proxy_id,
                fingerprint,
                startup_urls,
                cookies_json,
                tags,
                extension_ids,
                created_at,
                updated_at,
                last_launched_at,
            });
        }
        Ok(profiles)
    }

    pub fn get_profile(&self, id: &str) -> Result<Profile, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, status, notes, proxy_id, fingerprint_json, startup_urls_json, cookies_json, created_at, updated_at, last_launched_at
                 FROM profiles WHERE id = ?1",
            )
            .map_err(|e| e.to_string())?;

        let (id, name, status, notes, proxy_id, fingerprint, startup_urls, cookies_json, created_at, updated_at, last_launched_at) = stmt
            .query_row(params![id], |row| {
                let id: String = row.get(0)?;
                let fp_json: String = row.get(5)?;
                let urls_json: String = row.get(6)?;
                let fingerprint: Fingerprint =
                    serde_json::from_str(&fp_json).unwrap_or_else(|_| generate_random_fingerprint("windows"));
                let startup_urls: Vec<String> = serde_json::from_str(&urls_json).unwrap_or_default();
                Ok((
                    id,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?,
                    fingerprint,
                    startup_urls,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, Option<String>>(10)?,
                ))
            })
            .map_err(|e| format!("Profile not found: {}", e))?;

        let tags = Self::fetch_profile_tags(&conn, &id);
        let extension_ids = Self::fetch_profile_extensions(&conn, &id);

        Ok(Profile {
            id,
            name,
            status,
            notes,
            proxy_id,
            fingerprint,
            startup_urls,
            cookies_json,
            tags,
            extension_ids,
            created_at,
            updated_at,
            last_launched_at,
        })
    }

    pub fn create_profile(&self, input: ProfileInput) -> Result<Profile, String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let fingerprint = input
            .fingerprint
            .unwrap_or_else(|| generate_random_fingerprint("windows"));
        let status = input.status.unwrap_or_else(|| "Ready".to_string());
        let notes = input.notes.unwrap_or_default();
        let startup_urls = input.startup_urls.unwrap_or_default();
        let cookies_json = input.cookies_json.unwrap_or_else(|| "[]".to_string());
        let tags = input.tags.unwrap_or_default();
        let extension_ids = input.extension_ids.unwrap_or_default();

        let fp_json = serde_json::to_string(&fingerprint).map_err(|e| e.to_string())?;
        let urls_json = serde_json::to_string(&startup_urls).map_err(|e| e.to_string())?;

        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "INSERT INTO profiles (id, name, status, notes, proxy_id, fingerprint_json, startup_urls_json, cookies_json, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    id,
                    input.name,
                    status,
                    notes,
                    input.proxy_id,
                    fp_json,
                    urls_json,
                    cookies_json,
                    now,
                    now
                ],
            )
            .map_err(|e| e.to_string())?;

            for tag in &tags {
                let trimmed = tag.trim();
                if !trimmed.is_empty() {
                    let _ = conn.execute(
                        "INSERT OR IGNORE INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
                        params![Uuid::new_v4().to_string(), trimmed, now],
                    );
                    let _ = conn.execute(
                        "INSERT OR IGNORE INTO profile_tags (profile_id, tag_name) VALUES (?1, ?2)",
                        params![id, trimmed],
                    );
                }
            }

            for ext_id in &extension_ids {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO profile_extensions (profile_id, extension_id) VALUES (?1, ?2)",
                    params![id, ext_id],
                );
            }
        }

        self.get_profile(&id)
    }

    pub fn update_profile(&self, id: &str, input: ProfileInput) -> Result<Profile, String> {
        let existing = self.get_profile(id)?;
        let now = Utc::now().to_rfc3339();

        let fingerprint = input.fingerprint.unwrap_or(existing.fingerprint);
        let status = input.status.unwrap_or(existing.status);
        let notes = input.notes.unwrap_or(existing.notes);
        let startup_urls = input.startup_urls.unwrap_or(existing.startup_urls);
        let cookies_json = input.cookies_json.unwrap_or(existing.cookies_json);
        let tags = input.tags.unwrap_or(existing.tags);
        let extension_ids = input.extension_ids.unwrap_or(existing.extension_ids);

        let fp_json = serde_json::to_string(&fingerprint).map_err(|e| e.to_string())?;
        let urls_json = serde_json::to_string(&startup_urls).map_err(|e| e.to_string())?;

        {
            let conn = self.conn.lock().map_err(|e| e.to_string())?;
            conn.execute(
                "UPDATE profiles SET name = ?1, status = ?2, notes = ?3, proxy_id = ?4, fingerprint_json = ?5, startup_urls_json = ?6, cookies_json = ?7, updated_at = ?8 WHERE id = ?9",
                params![
                    input.name,
                    status,
                    notes,
                    input.proxy_id,
                    fp_json,
                    urls_json,
                    cookies_json,
                    now,
                    id
                ],
            )
            .map_err(|e| e.to_string())?;

            conn.execute("DELETE FROM profile_tags WHERE profile_id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            for tag in &tags {
                let trimmed = tag.trim();
                if !trimmed.is_empty() {
                    let _ = conn.execute(
                        "INSERT OR IGNORE INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
                        params![Uuid::new_v4().to_string(), trimmed, now],
                    );
                    let _ = conn.execute(
                        "INSERT OR IGNORE INTO profile_tags (profile_id, tag_name) VALUES (?1, ?2)",
                        params![id, trimmed],
                    );
                }
            }

            conn.execute("DELETE FROM profile_extensions WHERE profile_id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            for ext_id in &extension_ids {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO profile_extensions (profile_id, extension_id) VALUES (?1, ?2)",
                    params![id, ext_id],
                );
            }
        }

        self.get_profile(id)
    }

    pub fn clone_profile(&self, id: &str) -> Result<Profile, String> {
        let orig = self.get_profile(id)?;
        let fp = generate_random_fingerprint(&orig.fingerprint.os);
        self.create_profile(ProfileInput {
            name: format!("{} (Copy)", orig.name),
            status: Some(orig.status),
            notes: Some(orig.notes),
            proxy_id: orig.proxy_id,
            fingerprint: Some(fp),
            startup_urls: Some(orig.startup_urls),
            cookies_json: Some("[]".to_string()),
            tags: Some(orig.tags),
            extension_ids: Some(orig.extension_ids),
        })
    }

    pub fn delete_profiles(&self, ids: &[String]) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let profiles_dir = self.base_dir.join("profiles");
        for id in ids {
            conn.execute("DELETE FROM profiles WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
            let dir = profiles_dir.join(id);
            if dir.exists() {
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
        Ok(())
    }

    pub fn bulk_add_tag(&self, profile_ids: &[String], tag: &str) -> Result<(), String> {
        let trimmed = tag.trim();
        if trimmed.is_empty() {
            return Ok(());
        }
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let _ = conn.execute(
            "INSERT OR IGNORE INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![Uuid::new_v4().to_string(), trimmed, now],
        );
        for id in profile_ids {
            let _ = conn.execute(
                "INSERT OR IGNORE INTO profile_tags (profile_id, tag_name) VALUES (?1, ?2)",
                params![id, trimmed],
            );
        }
        Ok(())
    }

    pub fn mark_profile_launched(&self, id: &str) -> Result<(), String> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE profiles SET last_launched_at = ?1 WHERE id = ?2",
            params![now, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------------- PROXIES ----------------

    pub fn list_proxies(&self) -> Result<Vec<ProxyItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, proxy_type, host, port, username, password, last_ip, last_country, last_latency_ms, status, created_at
                 FROM proxies ORDER BY created_at DESC",
            )
            .map_err(|e| e.to_string())?;

        let rows = stmt
            .query_map([], |row| {
                Ok(ProxyItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    proxy_type: row.get(2)?,
                    host: row.get(3)?,
                    port: row.get::<_, i64>(4)? as u16,
                    username: row.get(5)?,
                    password: row.get(6)?,
                    last_ip: row.get(7)?,
                    last_country: row.get(8)?,
                    last_latency_ms: row.get::<_, Option<i64>>(9)?.map(|v| v as u64),
                    status: row.get(10)?,
                    created_at: row.get(11)?,
                })
            })
            .map_err(|e| e.to_string())?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn get_proxy(&self, id: &str) -> Result<ProxyItem, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, name, proxy_type, host, port, username, password, last_ip, last_country, last_latency_ms, status, created_at
             FROM proxies WHERE id = ?1",
            params![id],
            |row| {
                Ok(ProxyItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    proxy_type: row.get(2)?,
                    host: row.get(3)?,
                    port: row.get::<_, i64>(4)? as u16,
                    username: row.get(5)?,
                    password: row.get(6)?,
                    last_ip: row.get(7)?,
                    last_country: row.get(8)?,
                    last_latency_ms: row.get::<_, Option<i64>>(9)?.map(|v| v as u64),
                    status: row.get(10)?,
                    created_at: row.get(11)?,
                })
            },
        )
        .map_err(|e| format!("Proxy not found: {}", e))
    }

    pub fn create_proxy(&self, input: ProxyInput) -> Result<ProxyItem, String> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let name = input
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("{}:{}", input.host, input.port));
        let ptype = input.proxy_type.to_lowercase();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO proxies (id, name, proxy_type, host, port, username, password, status, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'unchecked', ?8)",
            params![
                id,
                name,
                ptype,
                input.host,
                input.port as i64,
                input.username,
                input.password,
                now
            ],
        )
        .map_err(|e| e.to_string())?;
        drop(conn);
        self.get_proxy(&id)
    }

    pub fn update_proxy_check(
        &self,
        id: &str,
        status: &str,
        ip: Option<String>,
        country: Option<String>,
        latency_ms: Option<u64>,
    ) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE proxies SET status = ?1, last_ip = ?2, last_country = ?3, last_latency_ms = ?4 WHERE id = ?5",
            params![status, ip, country, latency_ms.map(|v| v as i64), id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_proxies(&self, ids: &[String]) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        for id in ids {
            conn.execute("DELETE FROM proxies WHERE id = ?1", params![id])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    // ---------------- TAGS ----------------

    pub fn list_tags(&self) -> Result<Vec<Tag>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, name, created_at FROM tags ORDER BY name ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn create_tag(&self, name: &str) -> Result<Tag, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Tag name cannot be empty".into());
        }
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT OR IGNORE INTO tags (id, name, created_at) VALUES (?1, ?2, ?3)",
            params![id, trimmed, now],
        )
        .map_err(|e| e.to_string())?;
        conn.query_row(
            "SELECT id, name, created_at FROM tags WHERE name = ?1",
            params![trimmed],
            |row| {
                Ok(Tag {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    created_at: row.get(2)?,
                })
            },
        )
        .map_err(|e| e.to_string())
    }

    pub fn delete_tag(&self, name: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM profile_tags WHERE tag_name = ?1", params![name])
            .map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM tags WHERE name = ?1", params![name])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    // ---------------- EXTENSIONS ----------------

    pub fn list_extensions(&self) -> Result<Vec<ExtensionItem>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT id, name, path, enabled_globally, created_at FROM extensions ORDER BY created_at DESC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(ExtensionItem {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    path: row.get(2)?,
                    enabled_globally: row.get::<_, i64>(3)? != 0,
                    created_at: row.get(4)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn add_extension(&self, name: &str, path: &str, enabled_globally: bool) -> Result<ExtensionItem, String> {
        let raw_path = PathBuf::from(path.trim());
        if !raw_path.exists() || !raw_path.is_dir() {
            return Err("Extension path does not exist or is not a directory.".to_string());
        }

        // Resolve manifest.json directly or 1 subfolder deep (common when unzipping extensions)
        let resolved_path = if raw_path.join("manifest.json").exists() {
            raw_path
        } else {
            let mut found = None;
            if let Ok(entries) = std::fs::read_dir(&raw_path) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() && p.join("manifest.json").exists() {
                        found = Some(p);
                        break;
                    }
                }
            }
            found.ok_or_else(|| {
                "No manifest.json found in the selected folder. Please select the unpacked extension directory containing manifest.json."
                    .to_string()
            })?
        };

        let final_path = resolved_path.to_string_lossy().to_string();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO extensions (id, name, path, enabled_globally, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, name.trim(), final_path, if enabled_globally { 1 } else { 0 }, now],
        )
        .map_err(|e| e.to_string())?;
        Ok(ExtensionItem {
            id,
            name: name.trim().to_string(),
            path: final_path,
            enabled_globally,
            created_at: now,
        })
    }

    // ---------------- STATUSES ----------------

    pub fn list_statuses(&self) -> Result<Vec<ProfileStatus>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn
            .prepare("SELECT name, color FROM statuses ORDER BY rowid ASC")
            .map_err(|e| e.to_string())?;
        let rows = stmt
            .query_map([], |row| {
                Ok(ProfileStatus {
                    name: row.get(0)?,
                    color: row.get(1)?,
                })
            })
            .map_err(|e| e.to_string())?;
        let mut list = Vec::new();
        for item in rows {
            list.push(item.map_err(|e| e.to_string())?);
        }
        Ok(list)
    }

    pub fn save_status(&self, name: &str, color: &str) -> Result<ProfileStatus, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("Status name cannot be empty".to_string());
        }
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO statuses (name, color) VALUES (?1, ?2)
             ON CONFLICT(name) DO UPDATE SET color = excluded.color",
            params![trimmed, color.trim()],
        )
        .map_err(|e| e.to_string())?;
        Ok(ProfileStatus {
            name: trimmed.to_string(),
            color: color.trim().to_string(),
        })
    }

    pub fn delete_status(&self, name: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM statuses WHERE name = ?1", params![name])
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn toggle_extension_global(&self, id: &str, enabled_globally: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "UPDATE extensions SET enabled_globally = ?1 WHERE id = ?2",
            params![if enabled_globally { 1 } else { 0 }, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn delete_extension(&self, id: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM extensions WHERE id = ?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
