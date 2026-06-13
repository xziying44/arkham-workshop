//! 遭遇组列表：扫描工作区配置的遭遇组目录（对等旧 workspace_manager.get_encounter_groups）

use std::path::Path;

/// 从工作区配置读取 `encounter_groups_dir`，扫描其中 PNG 文件名（去扩展名、按名称排序）。
///
/// 目录未配置、为空或不存在时返回空列表（对等旧实现的容错语义：不报错，仅返回空）。
pub fn list_encounter_groups(root: &Path, config: &serde_json::Value) -> Vec<String> {
    let Some(dir) = config.get("encounter_groups_dir").and_then(|v| v.as_str()) else {
        return Vec::new();
    };
    if dir.is_empty() {
        return Vec::new();
    }
    // Path::join 语义：dir 为绝对路径时直接使用，相对路径时拼到工作区根下
    let path = root.join(dir);
    let Ok(entries) = std::fs::read_dir(&path) else {
        return Vec::new();
    };
    let mut groups: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.to_lowercase()
                .ends_with(".png")
                .then(|| name[..name.len() - 4].to_string())
        })
        .collect();
    groups.sort();
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 扫描遭遇组目录并按名称排序() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("encounter_groups");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("夜魇.png"), b"x").unwrap();
        std::fs::write(dir.join("邪教徒.PNG"), b"x").unwrap();
        std::fs::write(dir.join("说明.txt"), b"x").unwrap();
        let config = serde_json::json!({ "encounter_groups_dir": "encounter_groups" });
        let groups = list_encounter_groups(tmp.path(), &config);
        assert_eq!(groups, vec!["夜魇".to_string(), "邪教徒".to_string()]);
    }

    #[test]
    fn 未配置或目录不存在时返回空列表() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(list_encounter_groups(tmp.path(), &serde_json::json!({})).is_empty());
        assert!(list_encounter_groups(
            tmp.path(),
            &serde_json::json!({ "encounter_groups_dir": "" })
        )
        .is_empty());
        assert!(list_encounter_groups(
            tmp.path(),
            &serde_json::json!({ "encounter_groups_dir": "missing" })
        )
        .is_empty());
    }
}
