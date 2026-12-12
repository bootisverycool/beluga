use crate::models::Fingerprint;
use crate::stealth::{build_stealth_js, build_worker_stealth_js};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio_tungstenite::tungstenite::Message;

/// Parses a JSON array (or `{ "cookies": [...] }` object) of cookies from common formats
/// (Cookie-Editor, EditThisCookie, Chrome DevTools, Playwright, Puppeteer) into CDP `CookieParam` objects.
pub fn parse_cookies_for_cdp(raw_json: &str) -> Vec<Value> {
    let trimmed = raw_json.trim();
    if trimmed.is_empty() || trimmed == "[]" {
        return vec![];
    }

    let parsed: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(_) => return vec![],
    };

    let arr = if let Some(a) = parsed.as_array() {
        a
    } else if let Some(a) = parsed.get("cookies").and_then(|c| c.as_array()) {
        a
    } else {
        return vec![];
    };

    let mut out = Vec::new();
    for item in arr {
        let Some(obj) = item.as_object() else { continue };
        let Some(name) = obj.get("name").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) else {
            continue;
        };
        let value = obj
            .get("value")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();

        let raw_domain = obj.get("domain").and_then(|v| v.as_str()).map(|s| s.trim());
        let raw_url = obj.get("url").and_then(|v| v.as_str()).map(|s| s.trim());
        let path = obj
            .get("path")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("/");

        let mut secure = obj.get("secure").and_then(|v| v.as_bool()).unwrap_or(false);
        let http_only = obj.get("httpOnly").and_then(|v| v.as_bool()).unwrap_or(false);

        let same_site = obj
            .get("sameSite")
            .and_then(|v| v.as_str())
            .and_then(|s| match s.to_lowercase().as_str() {
                "strict" => Some("Strict"),
                "lax" => Some("Lax"),
                "none" | "no_restriction" => {
                    secure = true;
                    Some("None")
                }
                _ => None,
            });

        if name.starts_with("__Secure-") || name.starts_with("__Host-") {
            secure = true;
        }

        let mut cookie = serde_json::Map::new();
        cookie.insert("name".into(), json!(name));
        cookie.insert("value".into(), json!(value));
        cookie.insert("path".into(), json!(path));
        cookie.insert("secure".into(), json!(secure));
        cookie.insert("httpOnly".into(), json!(http_only));

        if let Some(ss) = same_site {
            cookie.insert("sameSite".into(), json!(ss));
        }

        let is_session = obj.get("session").and_then(|v| v.as_bool()).unwrap_or(false);
        if !is_session {
            let exp = obj
                .get("expirationDate")
                .and_then(|v| v.as_f64())
                .or_else(|| obj.get("expires").and_then(|v| v.as_f64()));
            if let Some(ts) = exp {
                if ts > 0.0 {
                    cookie.insert("expires".into(), json!(ts));
                }
            }
        }

        if name.starts_with("__Host-") {
            cookie.insert("path".into(), json!("/"));
            if let Some(u) = raw_url {
                cookie.insert("url".into(), json!(u));
            } else if let Some(d) = raw_domain {
                let clean = d.trim_start_matches('.');
                cookie.insert("url".into(), json!(format!("https://{}/", clean)));
            } else {
                continue;
            }
        } else if let Some(d) = raw_domain.filter(|s| !s.is_empty()) {
            let clean = d.trim_start_matches('.');
            let scheme = if secure { "https" } else { "http" };
            cookie.insert("domain".into(), json!(d));
            cookie.insert("url".into(), json!(format!("{}://{}{}", scheme, clean, path)));
        } else if let Some(u) = raw_url.filter(|s| !s.is_empty()) {
            cookie.insert("url".into(), json!(u));
        } else {
            continue;
        }

        out.push(Value::Object(cookie));
    }

    out
}

/// Connects to Chrome's DevTools Protocol endpoint on `127.0.0.1:<port>`,
/// loads unpacked extensions via `Extensions.loadUnpacked` (works on Chrome 137+),
/// injects all profile cookies, arms fingerprint/WebGL spoofing on every tab/iframe/worker,
/// and navigates to startup URLs once cookies are loaded.
pub fn spawn_cdp_controller(
    port: u16,
    fp: Fingerprint,
    cookies_json: String,
    startup_urls: Vec<String>,
    extension_paths: Vec<String>,
    mut shutdown_rx: oneshot::Receiver<()>,
) {
    tokio::spawn(async move {
        let ws_url = match wait_for_browser_ws(port).await {
            Some(url) => url,
            None => return,
        };

        let Ok((ws_stream, _)) = tokio_tungstenite::connect_async(&ws_url).await else {
            return;
        };
        let (mut write, mut read) = ws_stream.split();

        let stealth_js = match build_stealth_js(&fp) {
            Ok(js) => js,
            Err(_) => return,
        };
        let worker_stealth_js = build_worker_stealth_js(&fp).unwrap_or_default();
        let cookies = parse_cookies_for_cdp(&cookies_json);

        let mut next_id: u64 = 1;
        let mut send_cmd = |method: &str, params: Value, session_id: Option<&str>| -> (u64, Message) {
            let id = next_id;
            next_id += 1;
            let mut payload = json!({
                "id": id,
                "method": method,
                "params": params
            });
            if let Some(sid) = session_id {
                payload["sessionId"] = json!(sid);
            }
            (id, Message::Text(payload.to_string().into()))
        };

        // 1. Load unpacked extensions via CDP Extensions.loadUnpacked (Chrome 137+ compatible)
        for ext_path in &extension_paths {
            let (_, msg) = send_cmd(
                "Extensions.loadUnpacked",
                json!({ "path": ext_path }),
                None,
            );
            let _ = write.send(msg).await;
        }

        // 2. Inject cookies directly into Chrome's browser-level cookie store
        for cookie in &cookies {
            let (_, msg) = send_cmd("Storage.setCookies", json!({ "cookies": [cookie] }), None);
            let _ = write.send(msg).await;
        }

        // 3. Auto-attach to every existing and future page/iframe/worker target with waitForDebuggerOnStart
        let (_, msg) = send_cmd(
            "Target.setAutoAttach",
            json!({
                "autoAttach": true,
                "waitForDebuggerOnStart": true,
                "flatten": true
            }),
            None,
        );
        let _ = write.send(msg).await;

        let (_, msg) = send_cmd("Target.setDiscoverTargets", json!({ "discover": true }), None);
        let _ = write.send(msg).await;

        let mut opened_startup = false;
        let startup_urls_clone = startup_urls.clone();

        loop {
            tokio::select! {
                _ = &mut shutdown_rx => break,
                incoming = read.next() => {
                    let Some(Ok(msg)) = incoming else { break };
                    let Message::Text(text) = msg else { continue };
                    let Ok(val) = serde_json::from_str::<Value>(&text) else { continue };

                    if val.get("method").and_then(|m| m.as_str()) == Some("Target.attachedToTarget") {
                        let Some(params) = val.get("params") else { continue };
                        let Some(session_id) = params.get("sessionId").and_then(|s| s.as_str()) else { continue };
                        let target_type = params
                            .get("targetInfo")
                            .and_then(|t| t.get("type"))
                            .and_then(|t| t.as_str())
                            .unwrap_or("");
                        let waiting = params
                            .get("waitingForDebugger")
                            .and_then(|w| w.as_bool())
                            .unwrap_or(false);

                        if target_type == "page" || target_type == "iframe" {
                            let (_, m) = send_cmd("Page.enable", json!({}), Some(session_id));
                            let _ = write.send(m).await;

                            // Auto-attach to child workers spawned inside this page
                            let (_, m) = send_cmd(
                                "Target.setAutoAttach",
                                json!({
                                    "autoAttach": true,
                                    "waitForDebuggerOnStart": true,
                                    "flatten": true
                                }),
                                Some(session_id),
                            );
                            let _ = write.send(m).await;

                            if target_type == "page" && !cookies.is_empty() && !opened_startup {
                                let (_, m) = send_cmd("Network.enable", json!({}), Some(session_id));
                                let _ = write.send(m).await;
                                for cookie in &cookies {
                                    let (_, m) = send_cmd("Network.setCookie", cookie.clone(), Some(session_id));
                                    let _ = write.send(m).await;
                                }
                            }

                            let (_, m) = send_cmd(
                                "Page.addScriptToEvaluateOnNewDocument",
                                json!({ "source": stealth_js }),
                                Some(session_id),
                            );
                            let _ = write.send(m).await;

                            if !fp.timezone.is_empty() {
                                let (_, m) = send_cmd(
                                    "Emulation.setTimezoneOverride",
                                    json!({ "timezoneId": fp.timezone }),
                                    Some(session_id),
                                );
                                let _ = write.send(m).await;
                            }
                            if !fp.user_agent.is_empty() {
                                let (_, m) = send_cmd(
                                    "Emulation.setUserAgentOverride",
                                    json!({
                                        "userAgent": fp.user_agent,
                                        "acceptLanguage": fp.locale,
                                        "platform": fp.platform
                                    }),
                                    Some(session_id),
                                );
                                let _ = write.send(m).await;
                            }

                            if waiting {
                                let (_, m) = send_cmd(
                                    "Runtime.runIfWaitingForDebugger",
                                    json!({}),
                                    Some(session_id),
                                );
                                let _ = write.send(m).await;
                            }

                            if target_type == "page" && !opened_startup {
                                opened_startup = true;
                                if let Some(first_url) = startup_urls_clone.first() {
                                    let (_, m) = send_cmd(
                                        "Page.navigate",
                                        json!({ "url": first_url }),
                                        Some(session_id),
                                    );
                                    let _ = write.send(m).await;
                                }
                                for extra_url in startup_urls_clone.iter().skip(1) {
                                    let (_, m) = send_cmd(
                                        "Target.createTarget",
                                        json!({ "url": extra_url }),
                                        None,
                                    );
                                    let _ = write.send(m).await;
                                }
                            }
                        } else if target_type == "worker"
                            || target_type == "shared_worker"
                            || target_type == "service_worker"
                        {
                            // Spoof WebGL & WorkerNavigator inside workers so CreepJS worker checks match window
                            if !worker_stealth_js.is_empty() {
                                let (_, m) = send_cmd(
                                    "Runtime.evaluate",
                                    json!({ "expression": worker_stealth_js }),
                                    Some(session_id),
                                );
                                let _ = write.send(m).await;
                            }
                            if waiting {
                                let (_, m) = send_cmd(
                                    "Runtime.runIfWaitingForDebugger",
                                    json!({}),
                                    Some(session_id),
                                );
                                let _ = write.send(m).await;
                            }
                        } else if waiting {
                            let (_, m) = send_cmd(
                                "Runtime.runIfWaitingForDebugger",
                                json!({}),
                                Some(session_id),
                            );
                            let _ = write.send(m).await;
                        }
                    }
                }
            }
        }
    });
}

async fn wait_for_browser_ws(port: u16) -> Option<String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_millis(500))
        .build()
        .ok()?;
    let url = format!("http://127.0.0.1:{}/json/version", port);

    for _ in 0..60 {
        if let Ok(resp) = client.get(&url).send().await {
            if let Ok(val) = resp.json::<Value>().await {
                if let Some(ws) = val.get("webSocketDebuggerUrl").and_then(|v| v.as_str()) {
                    return Some(ws.to_string());
                }
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    None
}
