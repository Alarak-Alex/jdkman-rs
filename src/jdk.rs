use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Result, bail, Context};
use crate::paths::current_link;

pub fn normalize_jdk_root(input: &Path) -> Result<PathBuf> {
    let java_name = if cfg!(windows) { "java.exe" } else { "java" };
    if !input.exists() {
        bail!("路径不存在: {}", input.display());
    }
    if input.is_file() {
        if input.file_name().and_then(|s| s.to_str()) == Some(java_name) {
            if let Some(bin_dir) = input.parent() {
                if let Some(root) = bin_dir.parent() {
                    return Ok(root.to_path_buf());
                }
            }
            bail!("无法解析 Java 可执行路径的上级目录: {}", input.display());
        }
    }
    let java_bin = input.join("bin").join(java_name);
    if java_bin.exists() {
        return Ok(input.to_path_buf());
    }
    let mac_home = input.join("Contents").join("Home");
    let mac_java = mac_home.join("bin").join(java_name);
    if mac_java.exists() {
        return Ok(mac_home);
    }
    if input.ends_with("Contents/Home") {
        let j = input.join("bin").join(java_name);
        if j.exists() {
            return Ok(input.to_path_buf());
        }
    }
    bail!("未能识别为有效 JDK 路径（支持根目录、macOS bundle 或 bin/java 文件）：{}", input.display())
}

#[cfg(unix)]
pub fn symlink_dir(src: &Path, dst: &Path) -> Result<()> {
    use std::os::unix::fs::symlink;
    if dst.exists() || dst.is_symlink() {
        let _ = fs::remove_file(dst);
    }
    symlink(src, dst).with_context(|| format!("创建符号链接失败: {} -> {}", dst.display(), src.display()))?;
    Ok(())
}

#[cfg(windows)]
pub fn symlink_dir(src: &Path, dst: &Path) -> Result<()> {
    use std::os::windows::fs::symlink_dir;
    if dst.exists() {
        let _ = fs::remove_file(dst);
    }
    symlink_dir(src, dst).with_context(|| format!("创建符号链接失败: {} -> {}", dst.display(), src.display()))?;
    Ok(())
}

pub fn parse_release(root: &Path) -> Result<(Option<String>, Option<String>, Option<String>, Option<String>)> {
    let rel = root.join("release");
    if !rel.exists() {
        return Ok((None, None, None, None));
    }
    let txt = fs::read_to_string(&rel)?;
    let mut m = std::collections::HashMap::new();
    for line in txt.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let mut val = v.trim().to_string();
            if val.starts_with('"') && val.ends_with('"') && val.len() >= 2 {
                val = val[1..val.len() - 1].to_string();
            }
            if val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2 {
                val = val[1..val.len() - 1].to_string();
            }
            m.insert(k.trim().to_string(), val);
        }
    }
    let vendor = m.get("IMPLEMENTOR").cloned().or_else(|| m.get("VENDOR").cloned());
    let version = m.get("SEMANTIC_VERSION").cloned()
        .or_else(|| m.get("JAVA_FULL_VERSION").cloned())
        .or_else(|| m.get("JAVA_VERSION").cloned());
    let full = m.get("SEMANTIC_VERSION").cloned()
        .or_else(|| m.get("JAVA_FULL_VERSION").cloned())
        .or_else(|| m.get("JAVA_VERSION").cloned());
    let build = m.get("BUILD_NUMBER").cloned().or_else(|| {
        full.as_ref().and_then(|f| f.split('+').nth(1)).map(|s| s.to_string())
    });
    Ok((version, build, full, vendor))
}

pub fn is_lts(version: &str) -> bool {
    let major = version.split('.').next().unwrap_or(version);
    matches!(major, "8" | "11" | "17" | "21" | "25")
}

pub fn resolve_current_java_home() -> Result<PathBuf> {
    if let Ok(curr) = current_link() {
        if let Ok(target) = fs::read_link(&curr) {
            let real = fs::read_link(&target).unwrap_or(target);
            return Ok(real);
        } else if curr.exists() {
            return Ok(curr);
        }
    }
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        let p = PathBuf::from(jh);
        if p.exists() {
            return Ok(p);
        }
    }
    bail!("未检测到已激活的 JDK（缺少 ~/.jrs/current 或 JAVA_HOME）")
}
