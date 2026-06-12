//! 文件树扫描：递归遍历工作区，.card 文件识别卡型（对等旧 include_card_type）。

use anyhow::Result;
use std::path::Path;

#[derive(Debug, serde::Serialize)]
pub struct FileNode {
    pub name: String,
    /// 工作区内相对路径（正斜杠分隔）
    pub path: String,
    pub is_dir: bool,
    /// .card 文件的 type 字段（解析失败为 None）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_type: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<FileNode>,
}

/// 扫描根目录生成树。目录优先、同类按名排序；默认跳过隐藏项（. 前缀）与 .arkham/。
pub fn scan(root: &Path, include_hidden: bool) -> Result<FileNode> {
    let name = root
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string());
    let mut node = FileNode {
        name,
        path: String::new(),
        is_dir: true,
        card_type: None,
        children: Vec::new(),
    };
    scan_into(root, root, &mut node, include_hidden)?;
    Ok(node)
}

fn scan_into(root: &Path, dir: &Path, node: &mut FileNode, include_hidden: bool) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    // 目录优先，再按名排序
    entries.sort_by_key(|p| (!p.is_dir(), p.file_name().map(|s| s.to_os_string())));
    for path in entries {
        let fname = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !include_hidden && fname.starts_with('.') {
            continue;
        }
        if fname == ".arkham" {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if path.is_dir() {
            let mut child = FileNode {
                name: fname,
                path: rel,
                is_dir: true,
                card_type: None,
                children: Vec::new(),
            };
            scan_into(root, &path, &mut child, include_hidden)?;
            node.children.push(child);
        } else {
            let card_type = if path.extension().map(|e| e == "card").unwrap_or(false) {
                read_card_type(&path)
            } else {
                None
            };
            node.children.push(FileNode {
                name: fname,
                path: rel,
                is_dir: false,
                card_type,
                children: Vec::new(),
            });
        }
    }
    Ok(())
}

/// 读 .card 的 type 字段；任何失败返回 None（树扫描不因坏文件中断）
fn read_card_type(path: &Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("type")?.as_str().map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 扫描结构与卡型识别() {
        let tmp = tempfile::tempdir().unwrap();
        let r = tmp.path();
        std::fs::create_dir(r.join("b_dir")).unwrap();
        std::fs::create_dir(r.join(".hidden")).unwrap();
        std::fs::create_dir(r.join(".arkham")).unwrap();
        std::fs::write(r.join("a.card"), r#"{"type":"技能卡"}"#).unwrap();
        std::fs::write(r.join("bad.card"), "not json").unwrap();
        std::fs::write(r.join("b_dir/c.txt"), "x").unwrap();

        let tree = scan(r, false).unwrap();
        // 目录优先：b_dir 在前；隐藏项被滤
        let names: Vec<_> = tree.children.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, vec!["b_dir", "a.card", "bad.card"]);
        assert_eq!(tree.children[1].card_type.as_deref(), Some("技能卡"));
        assert_eq!(tree.children[2].card_type, None);
        assert_eq!(tree.children[0].children[0].path, "b_dir/c.txt");

        let tree_hidden = scan(r, true).unwrap();
        // include_hidden 含 .hidden 但 .arkham 永远排除
        let names: Vec<_> = tree_hidden.children.iter().map(|c| c.name.as_str()).collect();
        assert!(names.contains(&".hidden"));
        assert!(!names.contains(&".arkham"));
    }
}
