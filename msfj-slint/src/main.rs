#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod api;
mod auth;
mod consent;
mod pcl;
mod single_instance;
mod cache;

slint::include_modules!();

use slint::{ModelRc, VecModel};
use std::sync::{Arc, Mutex};

fn to_rows(servers: &[api::Server]) -> Vec<ServerRow> {
    servers
        .iter()
        .map(|s| ServerRow {
            id: s.id as i32,
            name: s.name.clone().into(),
            addr: s.address.clone().into(),
            ver: s.version.clone().into(),
            from_source: false,
            source: "".into(),
        })
        .collect()
}

fn set_rows(app: &App, servers: &[api::Server]) {
    app.set_servers(ModelRc::new(VecModel::from(to_rows(servers))));
}

fn filter_servers(servers: &[api::Server], query: &str) -> Vec<api::Server> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return servers.to_vec();
    }
    servers
        .iter()
        .filter(|server| {
            server.name.to_lowercase().contains(&query)
                || server.address.to_lowercase().contains(&query)
                || server.version.to_lowercase().contains(&query)
                || server.category.to_lowercase().contains(&query)
        })
        .cloned()
        .collect()
}

fn recommend_rows(servers: &[api::Server], sources: &[api::SourceServer], offset: usize) -> Vec<ServerRow> {
    let api_rows: Vec<ServerRow> = servers
        .iter()
        .map(|s| ServerRow {
            id: s.id as i32,
            name: s.name.clone().into(),
            addr: s.address.clone().into(),
            ver: s.version.clone().into(),
            from_source: false,
            source: "".into(),
        })
        .collect();
    let source_rows: Vec<ServerRow> = sources
        .iter()
        .enumerate()
        .map(|(index, s)| ServerRow {
            id: -(index as i32 + 1),
            name: s.name.clone().into(),
            addr: s.address.clone().into(),
            ver: s.players.clone().into(),
            from_source: true,
            source: "MinecraftServers.org".into(),
        })
        .collect();
    let mut ordered = Vec::with_capacity(api_rows.len() + source_rows.len());
    let max_len = api_rows.len().max(source_rows.len());
    for i in 0..max_len {
        if let Some(row) = api_rows.get(i) {
            ordered.push(row.clone());
        }
        if let Some(row) = source_rows.get(i) {
            ordered.push(row.clone());
        }
    }
    if ordered.is_empty() {
        return Vec::new();
    }
    let n = ordered.len();
    (0..n.min(6)).map(|i| ordered[(i + offset) % n].clone()).collect()
}

fn set_recommend(app: &App, servers: &[api::Server], sources: &[api::SourceServer], offset: usize) {
    app.set_recommend(ModelRc::new(VecModel::from(recommend_rows(servers, sources, offset))));
}

fn source_server_rows(servers: &[api::SourceServer]) -> Vec<SourceServerRow> {
    servers
        .iter()
        .map(|s| SourceServerRow {
            name: s.name.clone().into(),
            address: s.address.clone().into(),
            players: s.players.clone().into(),
            status: s.status.clone().into(),
            origin: "来源于 MinecraftServers.org".into(),
        })
        .collect()
}

fn start_source_fetch(
    app: &App,
    query: String,
    source_store: Arc<Mutex<Vec<api::SourceServer>>>,
    all_servers: Arc<Mutex<Vec<api::Server>>>,
    recommend_offset: Arc<Mutex<usize>>,
) {
    app.set_source_loading(true);
    app.set_source_status(if query.trim().is_empty() { "正在获取服务器…".to_string() } else { format!("正在搜索“{}”…", query.trim()) }.into());
    let weak = app.as_weak();
    std::thread::spawn(move || {
        let result = api::search_source_servers(&query);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = weak.upgrade() else { return };
            app.set_source_loading(false);
            match result {
                Ok(servers) => {
                    app.set_source_status(
                        if servers.is_empty() {
                            "没有找到匹配的服务器".to_string()
                        } else {
                            format!("找到 {} 个服务器", servers.len())
                        }
                        .into(),
                    );
                    app.set_source_servers(ModelRc::new(VecModel::from(source_server_rows(&servers))));
                    if let Ok(mut stored) = source_store.lock() {
                        *stored = servers.clone();
                    }
                    let api_servers = all_servers.lock().map(|v| v.clone()).unwrap_or_default();
                    let offset = recommend_offset.lock().map(|v| *v).unwrap_or(0);
                    set_recommend(&app, &api_servers, &servers, offset);
                }
                Err(err) => app.set_source_status(format!("服务器源获取失败：{err}").into()),
            }
        });
    });
}

fn refresh(
    app: slint::Weak<App>,
    all_servers: Arc<Mutex<Vec<api::Server>>>,
    source_store: Arc<Mutex<Vec<api::SourceServer>>>,
) {
    std::thread::spawn(move || {
        let result = api::fetch_servers();
        let _ = slint::invoke_from_event_loop(move || {
            let Some(app) = app.upgrade() else { return };
            match result {
                Ok(servers) => {
                    cache::save(&servers);
                    if let Ok(mut stored) = all_servers.lock() {
                        *stored = servers.clone();
                    }
                    let query = app.get_server_query().to_string();
                    set_rows(&app, &filter_servers(&servers, &query));
                    let sources = source_store.lock().map(|v| v.clone()).unwrap_or_default();
                    set_recommend(&app, &servers, &sources, 0);
                    app.set_data_loading(false);
                }
                Err(err) => {
                    eprintln!("load servers failed: {err}");
                    app.set_data_loading(false);
                }
            }
        });
    });
}

fn copy_text(text: &str) {
    use std::io::Write;
    let child = std::process::Command::new("cmd")
        .args(["/C", "clip"])
        .stdin(std::process::Stdio::piped())
        .spawn();
    if let Ok(mut child) = child {
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}

fn theme_file() -> std::path::PathBuf {
    std::env::var_os("USERPROFILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join(".msfj")
        .join("slint-theme.txt")
}

fn load_theme() -> i32 {
    std::fs::read_to_string(theme_file())
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .filter(|i| (0..8).contains(i))
        .unwrap_or(0)
}

fn save_theme(index: i32) {
    let path = theme_file();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(path, index.to_string());
}

fn main() -> Result<(), slint::PlatformError> {
    let cli: Vec<String> = std::env::args().collect();
    if let Some(pos) = cli.iter().position(|a| a == "--test-source") {
        let query = cli.get(pos + 1).cloned().unwrap_or_default();
        match api::search_source_servers(&query) {
            Ok(servers) => {
                println!("source servers: {}", servers.len());
                for server in servers {
                    println!("{} | {} | {} | {}", server.name, server.address, server.players, server.status);
                }
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    tempo_ui::fonts::configure_system_fonts().ok();
    let app = App::new()?;
    app.set_palette_index(load_theme());
    app.set_consent_open(!consent::has_accepted());
    app.on_palette_changed(|index| save_theme(index));

    if let Some(session) = auth::load_session() {
        app.set_logged_in(true);
        app.set_username(session.user.username.into());
        auth::validate_saved_session(app.as_weak());
    }
    let login_app = app.as_weak();
    app.on_start_login(move || {
        if let Some(app) = login_app.upgrade() {
            app.set_login_open(true);
            app.set_login_code("".into());
            app.set_login_status("正在获取设备码…".into());
            auth::start_login(app.as_weak());
        }
    });
    let cached = Arc::new(cache::load(100));
    let all_servers = Arc::new(Mutex::new((*cached).clone()));
    let source_servers = Arc::new(Mutex::new(Vec::<api::SourceServer>::new()));
    let recommend_offset = Arc::new(Mutex::new(0usize));
    let recommend_app = app.as_weak();
    let recommend_servers = all_servers.clone();
    let recommend_sources = source_servers.clone();
    let recommend_offset_for_cycle = recommend_offset.clone();
    app.on_refresh_recommend(move || {
        if let Some(app) = recommend_app.upgrade() {
            let servers = recommend_servers.lock().map(|s| s.clone()).unwrap_or_default();
            let sources = recommend_sources.lock().map(|s| s.clone()).unwrap_or_default();
            let total = servers.len() + sources.len();
            if total == 0 {
                return;
            }
            let offset = if let Ok(mut current) = recommend_offset_for_cycle.lock() {
                *current = (*current + 1) % total;
                *current
            } else {
                0
            };
            set_recommend(&app, &servers, &sources, offset);
        }
    });
    let refresh_servers_app = app.as_weak();
    let refresh_servers_store = all_servers.clone();
    let refresh_servers_sources = source_servers.clone();
    app.on_refresh_servers(move || {
        if let Some(app) = refresh_servers_app.upgrade() {
            app.set_data_loading(true);
            refresh(
                app.as_weak(),
                refresh_servers_store.clone(),
                refresh_servers_sources.clone(),
            );
        }
    });
    let filter_app = app.as_weak();
    let filter_store = all_servers.clone();
    app.on_filter_servers(move |query| {
        if let Some(app) = filter_app.upgrade() {
            let servers = filter_store.lock().map(|v| v.clone()).unwrap_or_default();
            set_rows(&app, &filter_servers(&servers, &query));
        }
    });
    let source_refresh_app = app.as_weak();
    let source_refresh_store = source_servers.clone();
    let source_refresh_all = all_servers.clone();
    let source_refresh_offset = recommend_offset.clone();
    app.on_refresh_source_servers(move || {
        if let Some(app) = source_refresh_app.upgrade() {
            let query = app.get_source_query().to_string();
            start_source_fetch(&app, query, source_refresh_store.clone(), source_refresh_all.clone(), source_refresh_offset.clone());
        }
    });
    let source_search_app = app.as_weak();
    let source_search_store = source_servers.clone();
    let source_search_all = all_servers.clone();
    let source_search_offset = recommend_offset.clone();
    app.on_search_source_servers(move |query| {
        if let Some(app) = source_search_app.upgrade() {
            start_source_fetch(&app, query.to_string(), source_search_store.clone(), source_search_all.clone(), source_search_offset.clone());
        }
    });
    let source_copy_app = app.as_weak();
    app.on_copy_source_address(move |address| {
        copy_text(&address);
        if let Some(app) = source_copy_app.upgrade() {
            app.set_source_status("已复制服务器地址".into());
        }
    });
    let detail_app = app.as_weak();
    app.on_open_detail(move |id| {
        let weak = detail_app.clone();
        std::thread::spawn(move || {
            let result = api::fetch_detail(id as i64);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = weak.upgrade() {
                    match result {
                        Ok(detail) => {
                            app.set_detail_name(detail.name.into());
                            app.set_detail_addr(detail.address.into());
                            app.set_detail_ver(detail.version.into());
                            app.set_detail_description(detail.description.into());
                            let has_modpack_page = detail
                                .modpack_url
                                .as_deref()
                                .map(|v| !v.trim().is_empty())
                                .unwrap_or(false);
                            // Only a real .mrpack is directly installable. A
                            // modpack_url may be a CurseForge/ModdedMC web page.
                            let pack = detail.mrpack_url.unwrap_or_default();
                            if pack.is_empty() {
                                app.set_detail_modpack("".into());
                                if has_modpack_page {
                                    app.set_detail_status("该服务器提供的是整合包网页，没有可直接安装的 .mrpack。请先打开整合包页面获取文件，或选择支持一键安装的服务器。".into());
                                } else {
                                    app.set_detail_status("该服务器没有提供可直接安装的整合包".into());
                                }
                            } else {
                                app.set_detail_status("".into());
                                app.set_detail_modpack(pack.into());
                            }
                        }
                        Err(err) => app.set_detail_status(err.into()),
                    }
                }
            });
        });
    });
    let install_app = app.as_weak();
    app.on_install_server(move |url, name, server| {
        let Some(app) = install_app.upgrade() else { return };
        if !app.get_logged_in() {
            app.set_detail_status("请先在设置中登录，再安装整合包".into());
            return;
        }
        app.set_detail_installing(true);
        app.set_detail_status("正在下载整合包，并等待 PCL2 完成安装…".into());
        let weak = app.as_weak();
        std::thread::spawn(move || {
            let result = pcl::install(&url, &name, &server);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = weak.upgrade() {
                    app.set_detail_installing(false);
                    match result {
                        Ok(message) => app.set_detail_status(message.into()),
                        Err(err) => app.set_detail_status(err.into()),
                    }
                }
            });
        });
    });
    let copy_app = app.as_weak();
    app.on_copy_address(move |address| {
        copy_text(&address);
        if let Some(app) = copy_app.upgrade() {
            app.set_detail_status("已复制地址".into());
        }
    });
    app.on_open_web_submit(|| {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", "https://mc-nav-test.top/submit"])
            .spawn();
    });
    app.on_open_external(|url| {
        let url = url.to_string();
        if url.starts_with("https://") {
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url.as_str()])
            .spawn();
        }
    });
    let consent_app = app.as_weak();
    app.on_accept_consent(move || {
        let Some(app) = consent_app.upgrade() else {
            return;
        };
        match consent::accept() {
            Ok(()) => {
                app.set_consent_error("".into());
                app.set_consent_open(false);
            }
            Err(err) => app.set_consent_error(err.into()),
        }
    });
    app.on_decline_consent(|| {
        std::process::exit(0);
    });
    let logout_app = app.as_weak();
    app.on_logout(move || {
        auth::logout();
        if let Some(app) = logout_app.upgrade() {
            app.set_logged_in(false);
            app.set_username("".into());
        }
    });

    // 先显示本地缓存，网络请求在后台刷新。
    if !cached.is_empty() {
        set_rows(&app, &cached);
        set_recommend(&app, &cached, &[], 0);
    }
    if !single_instance::start(app.as_weak(), std::env::args().nth(1)) {
        return Ok(());
    }
    app.set_data_loading(true);
    refresh(app.as_weak(), all_servers.clone(), source_servers.clone());
    start_source_fetch(&app, String::new(), source_servers.clone(), all_servers.clone(), recommend_offset.clone());

    let splash = app.as_weak();
    app.set_splash_progress(1.0);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(700));
        let fade = splash.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = fade.upgrade() {
                app.set_splash_opacity(0.0);
            }
        });
        std::thread::sleep(std::time::Duration::from_millis(220));
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(app) = splash.upgrade() {
                app.set_splash_mounted(false);
            }
        });
    });

    app.run()
}
