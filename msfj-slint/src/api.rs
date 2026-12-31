use serde::Deserialize;

const API_BASE: &str = "https://api.mc-nav-test.top";

#[derive(Debug, Clone, Deserialize)]
pub struct Server {
    #[serde(default)]
    pub id: i64,
    pub name: String,
    pub address: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: String,
}

#[derive(Debug, Deserialize)]
struct ListResponse {
    ok: bool,
    data: Vec<Server>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerDetail {
    pub name: String,
    pub address: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub modpack_url: Option<String>,
    #[serde(default)]
    pub mrpack_url: Option<String>,
}


#[derive(Debug, Deserialize)]
struct DetailResponse {
    ok: bool,
    data: ServerDetail,
}

pub fn fetch_detail(id: i64) -> Result<ServerDetail, String> {
    let base = std::env::var("MSFJ_API_BASE").unwrap_or_else(|_| API_BASE.to_string());
    let resp = ureq::get(&format!("{base}/servers/{id}"))
        .timeout(std::time::Duration::from_secs(12))
        .call()
        .map_err(|e| format!("详情请求失败：{e}"))?;
    let body: DetailResponse = resp.into_json().map_err(|e| format!("详情解析失败：{e}"))?;
    if !body.ok {
        return Err("服务器返回 ok=false".into());
    }
    Ok(body.data)
}

pub fn download_mrpack(url: &str, path: &std::path::Path) -> Result<(), String> {
    let resp = ureq::get(url)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| format!("整合包下载失败：{e}"))?;
    let content_type = resp.header("content-type").unwrap_or("").to_lowercase();
    if content_type.contains("text/html") {
        return Err("这个地址是网页，不是 .mrpack 整合包".into());
    }
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(path).map_err(|e| format!("创建临时文件失败：{e}"))?;
    std::io::copy(&mut reader, &mut file).map_err(|e| format!("写入整合包失败：{e}"))?;
    drop(file);
    let mut magic = [0u8; 4];
    use std::io::Read;
    let mut check = std::fs::File::open(path).map_err(|e| format!("读取整合包失败：{e}"))?;
    let n = check.read(&mut magic).unwrap_or(0);
    if n < 4 || &magic != b"PK\x03\x04" {
        let _ = std::fs::remove_file(path);
        return Err("下载内容不是有效的 .mrpack 压缩包".into());
    }
    Ok(())
}

pub fn fetch_servers() -> Result<Vec<Server>, String> {
    let base = std::env::var("MSFJ_API_BASE").unwrap_or_else(|_| API_BASE.to_string());
    let url = format!("{base}/servers?page=1&limit=48");
    let response = ureq::get(&url)
        .timeout(std::time::Duration::from_secs(12))
        .call()
        .map_err(|e| format!("网络请求失败：{e}"))?;
    let body: ListResponse = response
        .into_json()
        .map_err(|e| format!("响应解析失败：{e}"))?;
    if !body.ok {
        return Err("服务器返回 ok=false".into());
    }
    Ok(body.data)
}

#[derive(Debug, Clone)]
pub struct SourceServer {
    pub name: String,
    pub address: String,
    pub players: String,
    pub status: String,
    #[allow(dead_code)]
    pub url: String,
}

/// Fetch the public MinecraftServers.org homepage and extract its visible
/// server cards. The site is a third-party public server listing; nothing is
/// written to our database and all attribution stays visible in the UI.
pub fn search_source_servers(query: &str) -> Result<Vec<SourceServer>, String> {
    let query = query.trim();
    let url = if query.is_empty() {
        "https://minecraftservers.org/".to_string()
    } else {
        let mut encoded = String::new();
        for b in query.bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(b as char),
                _ => encoded.push_str(&format!("%{b:02X}")),
            }
        }
        format!("https://minecraftservers.org/search/{encoded}")
    };
    let html = ureq::get(&url)
        .set("User-Agent", "Mozilla/5.0 (MSFJ desktop server source viewer)")
        .timeout(std::time::Duration::from_secs(25))
        .call()
        .map_err(|e| format!("服务器源请求失败：{e}"))?
        .into_string()
        .map_err(|e| format!("服务器源读取失败：{e}"))?;

    let addr_re = regex::Regex::new(r#"class="url">([^<]+)</div>"#).map_err(|e| e.to_string())?;
    let name_re = regex::Regex::new(r#"<a href="/server/\d+">([^<]+)</a>"#).map_err(|e| e.to_string())?;
    let players_re = regex::Regex::new(r#"(?s)<div class="players">\s*<div class="label">Players</div>\s*<div class="value">([^<]+)</div>"#).map_err(|e| e.to_string())?;
    let status_re = regex::Regex::new(r#"(?s)<div class="status">\s*<div class="label">Status</div>\s*<div class="value[^"]*">([^<]+)</div>"#).map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for part in html.split("<div data-id=\"").skip(1) {
        if !part[..part.len().min(160)].contains("class=\"server-listing\"") {
            continue;
        }
        let id = part.split('"').next().unwrap_or("");
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let body = part;
        let Some(address) = addr_re.captures(body).and_then(|c| c.get(1)) else { continue };
        let Some(name) = name_re.captures(body).and_then(|c| c.get(1)) else { continue };
        let address = address.as_str().trim();
        if address.is_empty() || result.iter().any(|s: &SourceServer| s.address.eq_ignore_ascii_case(address)) {
            continue;
        }
        let players = players_re.captures(body).and_then(|c| c.get(1)).map(|m| m.as_str().to_string()).unwrap_or_else(|| "—".into());
        let status_raw = status_re.captures(body).and_then(|c| c.get(1)).map(|m| m.as_str()).unwrap_or("unknown");
        let status = match status_raw {
            "online" => "在线".to_string(),
            "offline" => "离线".to_string(),
            _ => "未知".to_string(),
        };
        result.push(SourceServer {
            name: name.as_str().trim().to_string(),
            address: address.to_string(),
            players,
            status,
            url: format!("https://minecraftservers.org/server/{id}"),
        });
        if result.len() >= 20 { break; }
    }
    if result.is_empty() && query.is_empty() {
        return Err("服务器源页面没有解析到服务器（网站结构可能已变化）".into());
    }
    Ok(result)
}
