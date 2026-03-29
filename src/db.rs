use anyhow::Result;
use rusqlite::{params, Connection};
use std::path::PathBuf;
use uuid::Uuid;
use crate::paths::jrs_home;
use crate::registry::{JdkMeta, Registry, load_registry};

fn db_path() -> Result<PathBuf> {
    Ok(jrs_home()?.join("jrs.db"))
}

pub fn open_db() -> Result<Connection> {
    let p = db_path()?;
    let conn = Connection::open(p)?;
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         CREATE TABLE IF NOT EXISTS jdks(
            id TEXT PRIMARY KEY,
            name TEXT UNIQUE NOT NULL,
            root TEXT NOT NULL,
            version TEXT,
            build TEXT,
            full TEXT,
            vendor TEXT
         );
         CREATE TABLE IF NOT EXISTS settings(
            key TEXT PRIMARY KEY,
            value TEXT
         );"
    )?;
    Ok(conn)
}

pub fn migrate_from_json_if_empty(conn: &Connection) -> Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM jdks", [], |r| r.get(0)).unwrap_or(0);
    if count > 0 { return Ok(()); }
    let reg = load_registry().unwrap_or(Registry { jdks: vec![], default: None });
    for j in reg.jdks {
        conn.execute(
            "INSERT OR IGNORE INTO jdks(id,name,root,version,build,full,vendor) VALUES(?,?,?,?,?,?,?)",
            params![j.id.hyphenated().to_string(), j.name, j.root.to_string_lossy(), j.version, j.build, j.full, j.vendor]
        )?;
    }
    if let Some(def) = reg.default {
        conn.execute("INSERT OR REPLACE INTO settings(key,value) VALUES('default',?)", params![def.hyphenated().to_string()])?;
    }
    Ok(())
}

pub fn upsert_jdk(conn: &Connection, meta: &JdkMeta) -> Result<()> {
    conn.execute(
        "INSERT INTO jdks(id,name,root,version,build,full,vendor)
         VALUES(?,?,?,?,?,?,?)
         ON CONFLICT(name) DO UPDATE SET
           id=excluded.id,
           root=excluded.root,
           version=excluded.version,
           build=excluded.build,
           full=excluded.full,
           vendor=excluded.vendor",
        params![
            meta.id.hyphenated().to_string(),
            meta.name,
            meta.root.to_string_lossy(),
            meta.version,
            meta.build,
            meta.full,
            meta.vendor
        ],
    )?;
    Ok(())
}

pub fn get_all(conn: &Connection) -> Result<Vec<JdkMeta>> {
    let mut stmt = conn.prepare("SELECT id,name,root,version,build,full,vendor FROM jdks ORDER BY name")?;
    let rows = stmt.query_map([], |r| {
        let id_str: String = r.get(0)?;
        let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4());
        let name: String = r.get(1)?;
        let root: String = r.get(2)?;
        let version: Option<String> = r.get(3)?;
        let build: Option<String> = r.get(4)?;
        let full: Option<String> = r.get(5)?;
        let vendor: Option<String> = r.get(6)?;
        Ok(JdkMeta {
            id,
            name,
            root: PathBuf::from(root),
            version,
            build,
            full,
            vendor,
        })
    })?;
    let mut out = Vec::new();
    for r in rows { out.push(r?); }
    Ok(out)
}

pub fn find_by_name(conn: &Connection, name: &str) -> Result<Option<JdkMeta>> {
    let mut stmt = conn.prepare("SELECT id,name,root,version,build,full,vendor FROM jdks WHERE name=?")?;
    let mut rows = stmt.query([name])?;
    if let Some(r) = rows.next()? {
        let id_str: String = r.get(0)?;
        let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4());
        let name: String = r.get(1)?;
        let root: String = r.get(2)?;
        let version: Option<String> = r.get(3)?;
        let build: Option<String> = r.get(4)?;
        let full: Option<String> = r.get(5)?;
        let vendor: Option<String> = r.get(6)?;
        return Ok(Some(JdkMeta {
            id,
            name,
            root: PathBuf::from(root),
            version,
            build,
            full,
            vendor,
        }))
    }
    Ok(None)
}

pub fn find_by_id(conn: &Connection, id: Uuid) -> Result<Option<JdkMeta>> {
    let mut stmt = conn.prepare("SELECT id,name,root,version,build,full,vendor FROM jdks WHERE id=?")?;
    let mut rows = stmt.query([id.hyphenated().to_string()])?;
    if let Some(r) = rows.next()? {
        let id_str: String = r.get(0)?;
        let id = Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4());
        let name: String = r.get(1)?;
        let root: String = r.get(2)?;
        let version: Option<String> = r.get(3)?;
        let build: Option<String> = r.get(4)?;
        let full: Option<String> = r.get(5)?;
        let vendor: Option<String> = r.get(6)?;
        return Ok(Some(JdkMeta {
            id,
            name,
            root: PathBuf::from(root),
            version,
            build,
            full,
            vendor,
        }))
    }
    Ok(None)
}

pub fn get_default(conn: &Connection) -> Result<Option<Uuid>> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key='default'")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        let s: String = row.get(0)?;
        Ok(Uuid::parse_str(&s).ok())
    } else {
        Ok(None)
    }
}

pub fn set_default(conn: &Connection, id: Uuid) -> Result<()> {
    conn.execute("INSERT OR REPLACE INTO settings(key,value) VALUES('default',?)", params![id.hyphenated().to_string()])?;
    Ok(())
}
