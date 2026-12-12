use crate::models::{ProxyCheckResult, ProxyInput, ProxyItem};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Deserialize;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::oneshot;

#[derive(Deserialize)]
struct IpApiResp {
    query: Option<String>,
    country: Option<String>,
}

/// Parses proxy strings in formats:
/// - `http://user:pass@host:port`
/// - `socks5://host:port`
/// - `host:port:user:pass`
/// - `host:port`
pub fn parse_proxy_line(line: &str) -> Option<ProxyInput> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }

    if let Some(idx) = trimmed.find("://") {
        let scheme = trimmed[..idx].to_lowercase();
        let rest = &trimmed[idx + 3..];
        let (auth, host_port) = if let Some(at) = rest.rfind('@') {
            (Some(&rest[..at]), &rest[at + 1..])
        } else {
            (None, rest)
        };
        let mut hp = host_port.split(':');
        let host = hp.next()?.trim().to_string();
        let port: u16 = hp.next()?.trim().parse().ok()?;
        let (username, password) = if let Some(a) = auth {
            let mut up = a.splitn(2, ':');
            (
                up.next().map(|s| s.to_string()),
                up.next().map(|s| s.to_string()),
            )
        } else {
            (None, None)
        };
        return Some(ProxyInput {
            name: None,
            proxy_type: scheme,
            host,
            port,
            username,
            password,
        });
    }

    let parts: Vec<&str> = trimmed.split(':').collect();
    if parts.len() == 2 {
        let port: u16 = parts[1].trim().parse().ok()?;
        return Some(ProxyInput {
            name: None,
            proxy_type: "http".to_string(),
            host: parts[0].trim().to_string(),
            port,
            username: None,
            password: None,
        });
    } else if parts.len() == 4 {
        let port: u16 = parts[1].trim().parse().ok()?;
        return Some(ProxyInput {
            name: None,
            proxy_type: "http".to_string(),
            host: parts[0].trim().to_string(),
            port,
            username: Some(parts[2].trim().to_string()),
            password: Some(parts[3].trim().to_string()),
        });
    }

    None
}

pub async fn check_proxy(proxy: &ProxyItem) -> ProxyCheckResult {
    let scheme = match proxy.proxy_type.as_str() {
        "socks5" => "socks5h",
        "socks4" => "socks4",
        "https" => "https",
        _ => "http",
    };

    let url = format!("{}://{}:{}", scheme, proxy.host, proxy.port);
    let mut req_proxy = match reqwest::Proxy::all(&url) {
        Ok(p) => p,
        Err(e) => {
            return ProxyCheckResult {
                proxy_id: proxy.id.clone(),
                ok: false,
                ip: None,
                country: None,
                latency_ms: None,
                error: Some(format!("Invalid proxy URL: {}", e)),
            }
        }
    };

    if let (Some(u), Some(p)) = (&proxy.username, &proxy.password) {
        if !u.is_empty() {
            req_proxy = req_proxy.basic_auth(u, p);
        }
    }

    let client = match reqwest::Client::builder()
        .proxy(req_proxy)
        .timeout(Duration::from_secs(10))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return ProxyCheckResult {
                proxy_id: proxy.id.clone(),
                ok: false,
                ip: None,
                country: None,
                latency_ms: None,
                error: Some(format!("Client build error: {}", e)),
            }
        }
    };

    let start = Instant::now();
    match client.get("http://ip-api.com/json/?fields=query,country").send().await {
        Ok(resp) => {
            let latency = start.elapsed().as_millis() as u64;
            match resp.json::<IpApiResp>().await {
                Ok(data) => ProxyCheckResult {
                    proxy_id: proxy.id.clone(),
                    ok: true,
                    ip: data.query,
                    country: data.country,
                    latency_ms: Some(latency),
                    error: None,
                },
                Err(e) => ProxyCheckResult {
                    proxy_id: proxy.id.clone(),
                    ok: false,
                    ip: None,
                    country: None,
                    latency_ms: Some(latency),
                    error: Some(format!("Parse error: {}", e)),
                },
            }
        }
        Err(e) => ProxyCheckResult {
            proxy_id: proxy.id.clone(),
            ok: false,
            ip: None,
            country: None,
            latency_ms: None,
            error: Some(e.to_string()),
        },
    }
}

/// Starts a local unauthenticated HTTP proxy on `127.0.0.1:<ephemeral_port>`
/// that injects `Proxy-Authorization: Basic ...` and forwards traffic to the upstream HTTP/HTTPS proxy.
pub async fn start_http_auth_relay(
    upstream_host: String,
    upstream_port: u16,
    username: String,
    password: String,
) -> Result<(u16, oneshot::Sender<()>), String> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .map_err(|e| format!("Failed to bind local proxy relay: {}", e))?;
    let local_port = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .port();

    let auth_header = format!(
        "Proxy-Authorization: Basic {}\r\n",
        STANDARD.encode(format!("{}:{}", username, password))
    );
    let upstream_addr = format!("{}:{}", upstream_host, upstream_port);
    let (tx, mut rx) = oneshot::channel::<()>();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut rx => break,
                accepted = listener.accept() => {
                    if let Ok((mut client, _)) = accepted {
                        let upstream = upstream_addr.clone();
                        let auth = auth_header.clone();
                        tokio::spawn(async move {
                            let _ = handle_client(&mut client, &upstream, &auth).await;
                        });
                    }
                }
            }
        }
    });

    Ok((local_port, tx))
}

async fn handle_client(
    client: &mut TcpStream,
    upstream_addr: &str,
    auth_header: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut buf = vec![0u8; 8192];
    let n = client.read(&mut buf).await?;
    if n == 0 {
        return Ok(());
    }

    let request = &buf[..n];
    let mut server = TcpStream::connect(upstream_addr).await?;

    // Inject Proxy-Authorization right before the end of HTTP headers (\r\n\r\n)
    if let Some(pos) = request.windows(4).position(|w| w == b"\r\n\r\n") {
        server.write_all(&request[..pos + 2]).await?;
        server.write_all(auth_header.as_bytes()).await?;
        server.write_all(&request[pos + 2..]).await?;
    } else {
        server.write_all(request).await?;
    }

    let _ = tokio::io::copy_bidirectional(client, &mut server).await;
    Ok(())
}
