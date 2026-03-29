use std::fs;
use std::path::PathBuf;
use anyhow::{Context, Result};
pub fn jrs_home() -> Result<PathBuf> {
    if let Ok(custom) = std::env::var("JRS_HOME") {
        return Ok(PathBuf::from(custom));
    }
    let home = dirs::home_dir().context("无法定位用户主目录")?;
    Ok(home.join(".jrs"))
}

pub fn jdks_dir() -> Result<PathBuf> {
    Ok(jrs_home()?.join("jdks"))
}

pub fn current_link() -> Result<PathBuf> {
    Ok(jrs_home()?.join("current"))
}

pub fn ensure_dirs() -> Result<()> {
    fs::create_dir_all(jdks_dir()?).context("创建目录失败")?;
    Ok(())
}

pub fn registry_path() -> Result<PathBuf> {
    Ok(jrs_home()?.join("registry.json"))
}
