use serde::{Deserialize, Serialize};
use slint::Weak;
use std::path::PathBuf;
use std::time::Duration;

const API_BASE: &str = "https://api.mc-nav-test.top";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub id: i64,
    pub username: String,
    #[serde(default)]
    pub avatar_url: String,
    #[serde(default)]
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionFile {
    pub session: String,
    pub user: AuthUser,
}

#[derive(Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: T,
}

#[derive(Deserialize)]
struct StartData {
    device_code: String,
    user_code: String,
    verification_uri: String,
    #[serde(default = "default_interval")]
    interval: u64,
}

#[derive(Deserialize)]
struct PollData {
    #[serde(default)]
    status: String,
    #[serde(default)]
    session: String,
    #[serde(default)]
    user: Option<AuthUser>,
}

#[derive(Deserialize)]
struct MeData {
    user: AuthUser,
}

fn default_interval() -> u64 {
    5
}

fn session_path() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".msfj")
        .join("session.json")
}

pub fn load_session() -> Option<SessionFile> {
    let text = std::fs::read_to_string(session_path()).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_session(session: &str, user: &AuthUser) {
    let path = session_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(&SessionFile {
        session: session.to_string(),
        user: user.clone(),
    }) {
        let temp = path.with_extension("json.tmp");
        if std::fs::write(&temp, text.as_bytes()).is_ok() {
            if std::fs::rename(&temp, &path).is_err() {
                // 某些 Windows 文件系统/安全软件不允许 rename 覆盖已有文件。
                let _ = std::fs::remove_file(&path);
                let _ = std::fs::rename(&temp, &path);
            }
        }
    }
}

pub fn logout() {
    let _ = std::fs::remove_file(session_path());
}

/// 只删除本次校验对应的旧会话；如果用户已经重新登录写入新会话，绝不能误删。
fn logout_if_session(expected: &str) {
    if let Some(current) = load_session() {
        if current.session == expected {
            logout();
        }
    }
}

/// 启动时校验磁盘里的会话。只有服务端明确返回 401 才清除本地会话；
/// 断网时保留缓存，避免离线启动把用户误登出。
pub fn validate_saved_session(app: Weak<crate::App>) {
    let Some(saved) = load_session() else {
        return;
    };
    std::thread::spawn(move || {
        let base = std::env::var("MSFJ_API_BASE").unwrap_or_else(|_| API_BASE.to_string());
        let result = ureq::get(&format!("{base}/auth/me"))
            .set("Authorization", &format!("Bearer {}", saved.session))
            .timeout(Duration::from_secs(12))
            .call();
        let expired = matches!(result, Err(ureq::Error::Status(401, _)));
        if !expired {
            return;
        }
        logout_if_session(&saved.session);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = app.upgrade() {
                app.set_logged_in(false);
                app.set_username("".into());
                app.set_login_status("登录已过期，请重新登录".into());
            }
        });
    });
}

/// 接受网页端推送或 mcnav:// 带来的会话，验证后写入本地。
pub fn accept_session(app: Weak<crate::App>, token: String) {
    if token.trim().is_empty() {
        return;
    }
    std::thread::spawn(move || {
        let base = std::env::var("MSFJ_API_BASE").unwrap_or_else(|_| API_BASE.to_string());
        let result = ureq::get(&format!("{base}/auth/me"))
            .set("Authorization", &format!("Bearer {}", token.trim()))
            .timeout(Duration::from_secs(12))
            .call();
        let Ok(resp) = result else { return };
        let Ok(text) = resp.into_string() else { return };
        let Ok(envelope) = serde_json::from_str::<Envelope<MeData>>(&text) else {
            return;
        };
        if !envelope.ok {
            return;
        }
        let user = envelope.data.user;
        save_session(token.trim(), &user);
        let username = user.username.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = app.upgrade() {
                app.set_logged_in(true);
                app.set_username(username.into());
                app.set_login_status("已从本机登录同步".into());
                app.set_login_open(false);
            }
        });
    });
}

fn open_browser(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

fn post(device_code: Option<&str>) -> Result<String, String> {
    let base = std::env::var("MSFJ_API_BASE").unwrap_or_else(|_| API_BASE.to_string());
    if let Some(code) = device_code {
        let body = serde_json::json!({ "device_code": code });
        let resp = ureq::post(&format!("{base}/auth/device/poll"))
            .timeout(Duration::from_secs(20))
            .send_json(body)
            .map_err(|e| format!("轮询失败：{e}"))?;
        Ok(resp.into_string().map_err(|e| format!("读取失败：{e}"))?)
    } else {
        let resp = ureq::post(&format!("{base}/auth/device/start"))
            .timeout(Duration::from_secs(20))
            .send_json(serde_json::json!({}))
            .map_err(|e| format!("获取设备码失败：{e}"))?;
        Ok(resp.into_string().map_err(|e| format!("读取失败：{e}"))?)
    }
}

fn set_status(app: &Weak<crate::App>, message: impl Into<slint::SharedString>) {
    let app = app.clone();
    let message = message.into();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(app) = app.upgrade() {
            app.set_login_status(message);
        }
    });
}

pub fn start_login(app: Weak<crate::App>) {
    std::thread::spawn(move || {
        set_status(&app, "正在获取 GitHub 设备码…");
        let body = match post(None) {
            Ok(body) => body,
            Err(err) => {
                set_status(&app, err);
                return;
            }
        };
        let envelope: Envelope<StartData> = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                set_status(&app, format!("设备码解析失败：{e}"));
                return;
            }
        };
        if !envelope.ok {
            set_status(&app, "GitHub 设备码签发失败");
            return;
        }
        let start = envelope.data;
        let code = start.user_code.clone();
        {
            let app = app.clone();
            let code = code.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = app.upgrade() {
                    app.set_login_code(code.into());
                    app.set_login_status("在浏览器中完成授权后会自动登录".into());
                }
            });
        }
        open_browser(&start.verification_uri);

        let interval = Duration::from_secs(start.interval.max(3));
        loop {
            std::thread::sleep(interval);
            let body = match post(Some(&start.device_code)) {
                Ok(body) => body,
                Err(err) => {
                    set_status(&app, err);
                    return;
                }
            };
            let envelope: Envelope<PollData> = match serde_json::from_str(&body) {
                Ok(v) => v,
                Err(e) => {
                    set_status(&app, format!("登录响应解析失败：{e}"));
                    return;
                }
            };
            let data = envelope.data;
            match data.status.as_str() {
                "ok" => {
                    let Some(user) = data.user else {
                        set_status(&app, "登录成功但未返回用户信息");
                        return;
                    };
                    save_session(&data.session, &user);
                    let username = user.username.clone();
                    let app2 = app.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(app) = app2.upgrade() {
                            app.set_logged_in(true);
                            app.set_username(username.into());
                            app.set_login_open(false);
                            app.set_login_status("已登录".into());
                        }
                    });
                    return;
                }
                "pending" | "slow_down" => {}
                "expired" => {
                    set_status(&app, "设备码已过期，请重新登录");
                    return;
                }
                "denied" => {
                    set_status(&app, "授权被拒绝");
                    return;
                }
                other => {
                    set_status(&app, format!("未知登录状态：{other}"));
                    return;
                }
            }
        }
    });
}
