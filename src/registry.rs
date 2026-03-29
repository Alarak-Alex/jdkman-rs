use std::fs;
use std::path::PathBuf;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::paths::registry_path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JdkMeta {
    pub id: Uuid,
    pub name: String,
    pub root: PathBuf,
    pub version: Option<String>,
    pub build: Option<String>,
    pub full: Option<String>,
    pub vendor: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct Registry {
    pub jdks: Vec<JdkMeta>,
    pub default: Option<Uuid>,
}

pub fn load_registry() -> Result<Registry> {
    let p = registry_path()?;
    if p.exists() {
        let data = fs::read(&p)?;
        let reg: Registry = serde_json::from_slice(&data)?;
        Ok(reg)
    } else {
        Ok(Registry::default())
    }
}

pub fn save_registry(reg: &Registry) -> Result<()> {
    let p = registry_path()?;
    let data = serde_json::to_vec_pretty(reg)?;
    fs::write(p, data)?;
    Ok(())
}
