use std::path::{Path, PathBuf};

/// Must match the “最后更新” date shown on the website's legal pages.
pub const CONSENT_VERSION: &str = "2026-12-31";

fn consent_path() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".msfj")
        .join("consent.txt")
}

fn accepted_text(text: &str) -> bool {
    let accepted = text.lines().any(|line| line.trim() == "accepted=1");
    let current_version = text
        .lines()
        .any(|line| line.trim().strip_prefix("version=") == Some(CONSENT_VERSION));
    accepted && current_version
}

/// Missing, unreadable, old-version, or malformed records all require fresh consent.
pub fn has_accepted() -> bool {
    accepted_file(&consent_path())
}

pub fn accept() -> Result<(), String> {
    write_acceptance(&consent_path())
}

fn accepted_file(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .map(|text| accepted_text(&text))
        .unwrap_or(false)
}

fn write_acceptance(path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("无法创建数据目录：{e}"))?;
    }
    let text = format!("accepted=1\nversion={CONSENT_VERSION}\n");
    std::fs::write(&path, text).map_err(|e| format!("无法保存协议确认记录：{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_current_version() {
        assert!(accepted_text("accepted=1\nversion=2026-12-31\n"));
        assert!(!accepted_text("accepted=1\nversion=1.2.0\n"));
        assert!(!accepted_text("accepted=0\nversion=2026-12-31\n"));
        assert!(!accepted_text(""));
    }

    #[test]
    fn writes_and_reads_current_acceptance() {
        let path = std::env::temp_dir().join(format!("msfj-consent-test-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(!accepted_file(&path));
        write_acceptance(&path).expect("write test consent");
        assert!(accepted_file(&path));
        let _ = std::fs::remove_file(&path);
    }
}
