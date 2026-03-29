use std::fs;
use std::io::Write;
use std::path::Path;
use anyhow::{Result, bail};
use uuid::Uuid;
use crate::paths::{ensure_dirs, jdks_dir, current_link};
use crate::registry::JdkMeta;
use crate::db;
use crate::jdk::{normalize_jdk_root, symlink_dir, parse_release, is_lts, resolve_current_java_home};

pub fn cmd_init() -> Result<()> {
    ensure_dirs()?;
    println!("{}", jdks_dir()?.display());
    Ok(())
}

pub fn cmd_list() -> Result<()> {
    ensure_dirs()?;
    let conn = db::open_db()?;
    db::migrate_from_json_if_empty(&conn)?;
    let reg_vec = db::get_all(&conn)?;
    let def = db::get_default(&conn)?;
    let curr = resolve_current_java_home().ok();
    println!("{:<36}  {:<8} {:<6} {:<14} {:<12} {:<7} {:<7}",
        "id", "version", "build", "full", "vendor", "default", "current");
    for j in reg_vec {
        let version = j.version.clone().unwrap_or_default();
        let mut build = j.build.clone().unwrap_or_default();
        let mut full = j.full.clone().unwrap_or_default();
        let vendor = j.vendor.clone().unwrap_or_else(|| "Unknown".into());
        if !version.is_empty() && is_lts(&version) {
            if !build.is_empty() { build = format!("{build}-LTS"); }
            if !full.is_empty() && !full.contains("LTS") { full = format!("{full}-LTS"); }
        }
        let is_default = def.map(|d| d == j.id).unwrap_or(false);
        let is_current = curr.as_ref().map(|p| fs::canonicalize(p).ok()).flatten()
            .map(|p| p == fs::canonicalize(&j.root).unwrap_or(j.root.clone()))
            .unwrap_or(false);
        println!("{:<36}  {:<8} {:<6} {:<14} {:<12} {:<7} {:<7}",
            j.id.hyphenated().to_string(),
            version,
            build,
            full,
            vendor,
            if is_default { "●" } else { "" },
            if is_current { "●" } else { "" },
        );
    }
    Ok(())
}

pub fn cmd_add_with(name: &str, path: &Path, replace: bool) -> Result<()> {
    ensure_dirs()?;
    let root = normalize_jdk_root(path)?;
    let link = jdks_dir()?.join(name);
    if link.exists() && !replace {
        bail!("名称已存在：{}。如需覆盖请使用 --replace", name);
    }
    symlink_dir(&root, &link)?;
    let canon = fs::canonicalize(&root).unwrap_or(root.clone());
    let (version0, build0, full0, vendor0) = parse_release(&canon).unwrap_or((None, None, None, None));
    let conn = db::open_db()?;
    db::migrate_from_json_if_empty(&conn)?;
    let existing_id = db::find_by_name(&conn, name)?.map(|x| x.id);
    let meta = JdkMeta {
        id: existing_id.unwrap_or_else(|| Uuid::new_v4()),
        name: name.to_string(),
        root: canon.clone(),
        version: version0.clone(),
        build: build0.clone(),
        full: full0.clone(),
        vendor: vendor0.clone(),
    };
    db::upsert_jdk(&conn, &meta)?;
    if db::get_default(&conn)?.is_none() {
        db::set_default(&conn, meta.id)?;
    }
    println!("已注册: {} -> {}", name, canon.display());
    Ok(())
}

pub fn cmd_add(name: &str, path: &Path) -> Result<()> {
    cmd_add_with(name, path, false)
}

fn generate_name_suggestion(root: &Path, conn: &rusqlite::Connection) -> String {
    let (version0, _b, full0, _v) = parse_release(root).unwrap_or((None, None, None, None));
    let base = if let Some(full) = full0.or(version0) {
        format!("jdk-{}", full)
    } else {
        "jdk-unknown".to_string()
    };
    let mut candidate = base.clone();
    let mut i = 2;
    let existing: std::collections::HashSet<String> = db::get_all(conn).unwrap_or_default().into_iter().map(|x| x.name).collect();
    while existing.contains(&candidate) {
        candidate = format!("{}-{}", base, i);
        i += 1;
    }
    candidate
}

pub fn cmd_add_auto(name: Option<&str>, path: &Path, replace: bool) -> Result<()> {
    ensure_dirs()?;
    let root = normalize_jdk_root(path)?;
    let canon = fs::canonicalize(&root).unwrap_or(root.clone());
    let conn = db::open_db()?;
    db::migrate_from_json_if_empty(&conn)?;
    let name_final = name.map(|s| s.to_string()).unwrap_or_else(|| generate_name_suggestion(&canon, &conn));
    let link = jdks_dir()?.join(&name_final);
    if link.exists() && !replace {
        bail!("名称已存在：{}。如需覆盖请使用 --replace 或指定 --name 另取名称", name_final);
    }
    symlink_dir(&canon, &link)?;
    let (version0, build0, full0, vendor0) = parse_release(&canon).unwrap_or((None, None, None, None));
    let existing_id = db::find_by_name(&conn, &name_final)?.map(|x| x.id);
    let meta = JdkMeta {
        id: existing_id.unwrap_or_else(|| Uuid::new_v4()),
        name: name_final.clone(),
        root: canon.clone(),
        version: version0.clone(),
        build: build0.clone(),
        full: full0.clone(),
        vendor: vendor0.clone(),
    };
    db::upsert_jdk(&conn, &meta)?;
    if db::get_default(&conn)?.is_none() {
        db::set_default(&conn, meta.id)?;
    }
    println!("已注册: {} -> {}", name_final, canon.display());
    Ok(())
}

pub fn cmd_use(name: &str) -> Result<()> {
    ensure_dirs()?;
    // 先尝试将输入解析为 UUID
    let mut target_link = None;
    if let Ok(id) = Uuid::parse_str(name) {
        let conn = db::open_db()?;
        db::migrate_from_json_if_empty(&conn)?;
        if let Some(entry) = db::find_by_id(&conn, id)? {
            target_link = Some(jdks_dir()?.join(&entry.name));
        }
    }
    let link = target_link.unwrap_or_else(|| jdks_dir().unwrap().join(name));
    if !link.exists() {
        bail!("未找到指定的名称或 UUID: {}。请先注册或使用 jrs list 查看", name);
    }
    let curr = current_link()?;
    symlink_dir(&link, &curr)?;
    println!("已切换到: {}", name);
    Ok(())
}

pub fn cmd_current() -> Result<()> {
    match resolve_current_java_home() {
        Ok(path) => {
            let name = fs::read_link(current_link()?).ok().and_then(|p| p.file_name().map(|s| s.to_os_string())).and_then(|s| s.into_string().ok()).unwrap_or_else(|| "<unknown>".into());
            println!("name: {}\npath: {}", name, path.display());
            Ok(())
        }
        Err(e) => {
            let mut stderr = std::io::stderr();
            let _ = writeln!(stderr, "{}", e);
            std::process::exit(1);
        }
    }
}

pub fn cmd_which() -> Result<()> {
    match resolve_current_java_home() {
        Ok(path) => {
            println!("{}", path.display());
            Ok(())
        }
        Err(e) => {
            let mut stderr = std::io::stderr();
            let _ = writeln!(stderr, "{}", e);
            std::process::exit(1);
        }
    }
}

pub fn cmd_default(target: &str) -> Result<()> {
    let conn = db::open_db()?;
    db::migrate_from_json_if_empty(&conn)?;
    let mut found: Option<Uuid> = None;
    if let Ok(id) = Uuid::parse_str(target) {
        if db::find_by_id(&conn, id)?.is_some() {
            found = Some(id);
        }
    }
    if found.is_none() {
        if let Some(x) = db::find_by_name(&conn, target)? {
            found = Some(x.id);
        }
    }
    if let Some(id) = found {
        db::set_default(&conn, id)?;
        println!("已设置默认: {}", id.hyphenated());
        Ok(())
    } else {
        bail!("未找到指定的名称或 UUID: {}", target)
    }
}
