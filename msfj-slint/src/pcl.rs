use std::path::PathBuf;

fn helper_path() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let mut candidates = vec![
        dir.join("PclInstallHelper.exe"),
        dir.join("assets").join("PclInstallHelper.exe"),
        std::path::PathBuf::from("assets").join("PclInstallHelper.exe"),
        std::path::PathBuf::from("PclInstallHelper.exe"),
    ];
    // 开发时 target/debug 与仓库根目录的相对路径
    candidates.push(dir.join("..").join("..").join("..").join("assets").join("PclInstallHelper.exe"));
    candidates.into_iter().find(|p| p.is_file())
}

pub fn install(url: &str, name: &str, server: &str) -> Result<String, String> {
    let temp = std::env::temp_dir().join(format!("msfj-{}.mrpack", std::process::id()));
    let result = std::env::temp_dir().join(format!("msfj-pcl-{}.json", std::process::id()));
    let run = || -> Result<String, String> {
        let _ = std::fs::remove_file(&temp);
        let _ = std::fs::remove_file(&result);
        let helper = helper_path().ok_or("未找到 PclInstallHelper.exe")?;
        crate::api::download_mrpack(url, &temp)?;
        let output = std::process::Command::new(helper)
            .arg("--pack")
            .arg(&temp)
            .arg("--name")
            .arg(name)
            .arg("--restart")
            .arg("--server")
            .arg(server)
            .arg("--server-name")
            .arg(name)
            .arg("--timeout")
            .arg("3600")
            .arg("--result")
            .arg(&result)
            .output()
            .map_err(|e| format!("启动 PclInstallHelper 失败：{e}"))?;
        let text = std::fs::read_to_string(&result).unwrap_or_default();
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
            let ok = value.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
            let message = value
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("安装完成");
            if ok {
                return Ok(message.to_string());
            }
            return Err(message.to_string());
        }
        if output.status.success() {
            Ok("已交给 PCL2 安装".into())
        } else {
            Err(format!("PclInstallHelper 没有返回结果（退出码 {}）", output.status))
        }
    };
    let outcome = run();
    let _ = std::fs::remove_file(&temp);
    let _ = std::fs::remove_file(&result);
    outcome
}
