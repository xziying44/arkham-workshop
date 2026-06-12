//! 最近项目列表：去重置顶、上限 10、持久化于全局配置目录 recent.json。

use crate::config::config_dir;
use anyhow::Result;
use std::path::{Path, PathBuf};

const MAX_RECENT: usize = 10;

fn recent_file() -> Result<PathBuf> {
    Ok(config_dir()?.join("recent.json"))
}

fn load_from(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn save_to(path: &Path, list: &[String]) -> Result<()> {
    std::fs::write(path, serde_json::to_string_pretty(list)?)?;
    Ok(())
}

pub fn list() -> Result<Vec<String>> {
    Ok(load_from(&recent_file()?))
}

pub fn add(dir: &str) -> Result<Vec<String>> {
    let path = recent_file()?;
    let list = add_in(load_from(&path), dir);
    save_to(&path, &list)?;
    Ok(list)
}

pub fn remove(dir: &str) -> Result<Vec<String>> {
    let path = recent_file()?;
    let mut list = load_from(&path);
    list.retain(|d| d != dir);
    save_to(&path, &list)?;
    Ok(list)
}

pub fn clear() -> Result<()> {
    save_to(&recent_file()?, &[])
}

/// 纯逻辑：去重置顶 + 截断（便于单测，不触盘）
fn add_in(mut list: Vec<String>, dir: &str) -> Vec<String> {
    list.retain(|d| d != dir);
    list.insert(0, dir.to_string());
    list.truncate(MAX_RECENT);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 去重置顶与上限() {
        let mut l = Vec::new();
        for i in 0..12 {
            l = add_in(l, &format!("/p{i}"));
        }
        assert_eq!(l.len(), MAX_RECENT);
        assert_eq!(l[0], "/p11");
        // 旧项重加 → 置顶且不重复
        l = add_in(l, "/p5");
        assert_eq!(l[0], "/p5");
        assert_eq!(l.iter().filter(|d| d.as_str() == "/p5").count(), 1);
    }
}
