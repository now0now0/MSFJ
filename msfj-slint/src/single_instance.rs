use crate::auth;
use slint::{ComponentHandle, Weak};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::time::Duration;

const SINGLE_INSTANCE_PORT: u16 = 17891;
const LOCAL_BRIDGE_PORT: u16 = 17890;

fn focus(app: &crate::App) {
    let _ = app.window().show();
    app.window().set_minimized(false);
    app.window().request_redraw();
}

fn header_value<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request
        .split("\r\n")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .find_map(|line| {
            let (key, value) = line.split_once(':')?;
            if key.eq_ignore_ascii_case(name) {
                Some(value.trim())
            } else {
                None
            }
        })
}

fn local_origin_allowed(origin: &str) -> bool {
    matches!(
        origin.to_ascii_lowercase().as_str(),
        "https://mc-nav-test.top"
            | "https://www.mc-nav-test.top"
            | "https://legacy.mc-nav-test.top"
            | "http://127.0.0.1:5173"
            | "http://localhost:5173"
    )
}

pub fn handle_message(app: Weak<crate::App>, message: &str) {
    let message = message.trim();
    if message.starts_with("mcnav://") {
        if let Ok(url) = url::Url::parse(message) {
            if url.host_str() == Some("login") {
                if let Some(token) = url
                    .query_pairs()
                    .find(|(k, _)| k == "session")
                    .map(|(_, v)| v.to_string())
                {
                    auth::accept_session(app.clone(), token);
                }
            }
        }
        if let Some(app) = app.upgrade() {
            focus(&app);
        }
        return;
    }
    if let Some(app) = app.upgrade() {
        focus(&app);
    }
}

/// 返回 true 表示当前进程是主实例；false 表示参数已转发给已有实例。
pub fn start(app: Weak<crate::App>, initial: Option<String>) -> bool {
    let listener = match TcpListener::bind(("127.0.0.1", SINGLE_INSTANCE_PORT)) {
        Ok(l) => l,
        Err(_) => {
            if let Ok(mut stream) = TcpStream::connect(("127.0.0.1", SINGLE_INSTANCE_PORT)) {
                let _ = stream.write_all(format!("{}\n", initial.unwrap_or_else(|| "SHOW".into())).as_bytes());
            }
            return false;
        }
    };

    let listener_app = app.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut line = String::new();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            if reader.read_line(&mut line).is_ok() {
                handle_message(listener_app.clone(), &line);
            }
            let _ = stream.write_all(b"OK\n");
        }
    });

    if let Some(message) = initial {
        handle_message(app.clone(), &message);
    }
    register_protocol();
    start_local_bridge(app);
    true
}

fn start_local_bridge(app: Weak<crate::App>) {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", LOCAL_BRIDGE_PORT)) else {
        return;
    };
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let app = app.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buf = [0u8; 16384];
                let Ok(n) = stream.read(&mut buf) else { return };
                let request = String::from_utf8_lossy(&buf[..n]);
                let request_line = request.lines().next().unwrap_or("");
                let mut parts = request_line.split_whitespace();
                let method = parts.next().unwrap_or("").to_ascii_uppercase();
                let target = parts.next().unwrap_or("");
                let path = target.split('?').next().unwrap_or("");
                let host_ok = matches!(
                    header_value(&request, "host")
                        .unwrap_or("")
                        .to_ascii_lowercase()
                        .as_str(),
                    "127.0.0.1:17890" | "localhost:17890"
                );
                let origin = header_value(&request, "origin").map(str::to_string);
                let origin_allowed = origin
                    .as_deref()
                    .map(local_origin_allowed)
                    .unwrap_or(true);

                let mut status = "200 OK".to_string();
                let mut body = String::new();
                if !host_ok {
                    status = "400 Bad Request".into();
                    body = "{\"ok\":false,\"error\":\"invalid_host\"}".into();
                } else if !origin_allowed {
                    status = "403 Forbidden".into();
                    body = "{\"ok\":false,\"error\":\"origin_not_allowed\"}".into();
                } else if method == "OPTIONS" {
                    status = "204 No Content".into();
                } else if method == "GET" && path == "/health" {
                    let logged_in = auth::load_session().is_some();
                    body = serde_json::json!({ "ok": true, "logged_in": logged_in }).to_string();
                } else if method == "GET" && path == "/session" {
                    match auth::load_session() {
                        Some(session) => {
                            body = serde_json::json!({
                                "ok": true,
                                "session": session.session,
                                "user": session.user
                            })
                            .to_string();
                        }
                        None => {
                            status = "401 Unauthorized".into();
                            body =
                                "{\"ok\":false,\"error\":\"desktop_not_logged_in\"}".into();
                        }
                    }
                } else if method == "POST" && path == "/login" {
                    if let Some(pos) = request.find("\r\n\r\n") {
                        let payload = &request[pos + 4..];
                        let token = serde_json::from_str::<serde_json::Value>(payload)
                            .ok()
                            .and_then(|v| {
                                v.get("session")
                                    .and_then(|s| s.as_str())
                                    .map(str::to_string)
                            });
                        if let Some(token) = token {
                            auth::accept_session(app.clone(), token);
                            body = "{\"ok\":true}".into();
                        } else {
                            status = "400 Bad Request".into();
                            body = "{\"ok\":false,\"message\":\"missing session\"}".into();
                        }
                    } else {
                        status = "400 Bad Request".into();
                        body = "{\"ok\":false,\"message\":\"missing body\"}".into();
                    }
                } else {
                    status = "404 Not Found".into();
                    body = "{\"ok\":false,\"error\":\"not_found\"}".into();
                }

                let cors = match origin.as_deref() {
                    Some(value) if origin_allowed => {
                        format!("Access-Control-Allow-Origin: {value}\r\nVary: Origin\r\n")
                    }
                    _ => String::new(),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\n{cors}Access-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\nAccess-Control-Allow-Private-Network: true\r\nAccess-Control-Max-Age: 600\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
}

fn register_protocol() {
    let Ok(exe) = std::env::current_exe() else { return };
    let exe = exe.to_string_lossy().to_string();
    let _ = Command::new("reg")
        .creation_flags(0x08000000).args([
            "add",
            r"HKCU\Software\Classes\mcnav",
            "/ve",
            "/d",
            "URL:MSFJ Protocol",
            "/f",
        ])
        .status();
    let _ = Command::new("reg")
        .creation_flags(0x08000000).args([
            "add",
            r"HKCU\Software\Classes\mcnav",
            "/v",
            "URL Protocol",
            "/d",
            "",
            "/f",
        ])
        .status();
    let _ = Command::new("reg")
        .creation_flags(0x08000000).args([
            "add",
            r"HKCU\Software\Classes\mcnav\shell\open\command",
            "/ve",
            "/d",
            &format!("\"{exe}\" \"%1\""),
            "/f",
        ])
        .status();
}
