//! 配置：全局（配置目录 config.json）与工作区（<root>/.arkham/config.json）。
//! 值为 serde_json::Value 透传——前端拥有结构话语权，后端不做 schema 约束。

use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// 全局配置目录（不存在则创建）
pub fn config_dir() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("无法定位系统配置目录")?
        .join("arkham-workshop");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn load_json(path: &Path) -> Result<serde_json::Value> {
    if !path.exists() {
        return Ok(serde_json::json!({}));
    }
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text).unwrap_or_else(|_| serde_json::json!({})))
}

fn save_json(path: &Path, value: &serde_json::Value) -> Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(value)?)?;
    Ok(())
}

pub fn load_global() -> Result<serde_json::Value> {
    load_json(&config_dir()?.join("config.json"))
}

pub fn save_global(value: &serde_json::Value) -> Result<()> {
    save_json(&config_dir()?.join("config.json"), value)
}

pub fn load_workspace(root: &Path) -> Result<serde_json::Value> {
    load_json(&root.join(".arkham/config.json"))
}

pub fn save_workspace(root: &Path, value: &serde_json::Value) -> Result<()> {
    save_json(&root.join(".arkham/config.json"), value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 工作区配置回写与坏文件容错() {
        let tmp = tempfile::tempdir().unwrap();
        // 不存在 → 空对象
        assert_eq!(load_workspace(tmp.path()).unwrap(), serde_json::json!({}));
        let v = serde_json::json!({"lang": "zh", "n": 3});
        save_workspace(tmp.path(), &v).unwrap();
        assert_eq!(load_workspace(tmp.path()).unwrap(), v);
        // 坏 JSON → 空对象（不报错）
        std::fs::write(tmp.path().join(".arkham/config.json"), "broken").unwrap();
        assert_eq!(load_workspace(tmp.path()).unwrap(), serde_json::json!({}));
    }
}
