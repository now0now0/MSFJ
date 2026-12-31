use crate::api::Server;
use rusqlite::{params, Connection};
use std::path::PathBuf;

fn cache_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".msfj").join("cache.db")
}

fn open() -> rusqlite::Result<Connection> {
    let path = cache_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS servers (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            address TEXT NOT NULL,
            version TEXT,
            description TEXT,
            category TEXT,
            source_url TEXT,
            status TEXT
        );",
    )?;
    Ok(conn)
}

pub fn load(limit: usize) -> Vec<Server> {
    let Ok(conn) = open() else { return Vec::new() };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, name, address, version, description, category
         FROM servers ORDER BY id DESC LIMIT ?1",
    ) else {
        return Vec::new();
    };
    let rows = stmt.query_map([limit as i64], |row| {
        Ok(Server {
            id: row.get(0)?,
            name: row.get(1)?,
            address: row.get(2)?,
            version: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            description: row.get::<_, Option<String>>(4)?.unwrap_or_default(),
            category: row.get::<_, Option<String>>(5)?.unwrap_or_default(),
        })
    });
    match rows {
        Ok(iter) => iter.filter_map(Result::ok).collect(),
        Err(_) => Vec::new(),
    }
}

pub fn save(servers: &[Server]) {
    let Ok(mut conn) = open() else { return };
    let Ok(tx) = conn.transaction() else { return };
    // 服务端列表是完整快照：先清空旧缓存，避免已下架/已删除的服务器长期残留。
    if tx.execute("DELETE FROM servers", []).is_err() {
        return;
    }
    for s in servers {
        let _ = tx.execute(
            "INSERT OR REPLACE INTO servers
             (id, name, address, version, description, category)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![s.id, s.name, s.address, s.version, s.description, s.category],
        );
    }
    let _ = tx.commit();
}
