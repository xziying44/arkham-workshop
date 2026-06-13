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

/// 前缀扫描上限：type 在真实卡里靠前（样本约 441 字节），64KB 足够覆盖顶层小字段，
/// 又能避免为一个字段读入其后数百 KB 的内嵌图片 base64（实测 5051 张卡可省 ~2.4GB 读盘）。
const TYPE_SCAN_LIMIT: u64 = 64 * 1024;

/// 读 .card 的顶层 type 字段；任何失败返回 None（树扫描不因坏文件中断）。
/// 性能：只读文件前缀定位顶层 type，避免整读内嵌大图。
fn read_card_type(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let file_len = file.metadata().ok()?.len();
    let mut buf = Vec::new();
    file.by_ref().take(TYPE_SCAN_LIMIT).read_to_end(&mut buf).ok()?;
    if let Some(t) = extract_top_level_type(&buf) {
        return Some(t);
    }
    // 前缀内未命中且文件确被截断：type 可能在前缀之后，整读回退保证不漏（罕见）
    if file_len > buf.len() as u64 {
        let text = std::fs::read_to_string(path).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        return v.get("type")?.as_str().map(|s| s.to_string());
    }
    None
}

/// 在卡 JSON 字节（可能是被截断的前缀）中提取顶层 "type" 字符串值。
/// 严格按 JSON 结构遍历顶层键：正确跳过字符串转义与嵌套，绝不把字符串内容或嵌套
/// 对象里的 "type"（如 tts_script.GMNotes 字符串内的 \"type\"）误判为顶层键。
/// 顶层 type 在前缀内未出现（被超大字段挤出）时返回 None。
fn extract_top_level_type(buf: &[u8]) -> Option<String> {
    let mut i = skip_ws(buf, 0);
    if *buf.get(i)? != b'{' {
        return None;
    }
    i += 1;
    loop {
        i = skip_ws(buf, i);
        match *buf.get(i)? {
            b'}' => return None, // 对象结束，无 type
            b',' => {
                i += 1;
                continue;
            }
            b'"' => {} // 顶层键起始
            _ => return None,
        }
        let (key, after_key) = parse_json_string(buf, i)?;
        i = skip_ws(buf, after_key);
        if *buf.get(i)? != b':' {
            return None;
        }
        i = skip_ws(buf, i + 1);
        if key == b"type" {
            if *buf.get(i)? != b'"' {
                return None; // type 值非字符串，视为未知
            }
            let (val, _) = parse_json_string(buf, i)?;
            return String::from_utf8(val.to_vec()).ok();
        }
        i = skip_value(buf, i)?; // 跳过非目标键的值
    }
}

/// 跳过空白，返回首个非空白字节下标
fn skip_ws(buf: &[u8], mut i: usize) -> usize {
    while let Some(&c) = buf.get(i) {
        if matches!(c, b' ' | b'\t' | b'\n' | b'\r') {
            i += 1;
        } else {
            break;
        }
    }
    i
}

/// 解析 JSON 字符串：buf[i] 须为开引号。返回(内部原始字节, 闭引号后下标)。
/// 正确处理 \" 转义以定位真正闭引号；不解码（键名与 type 值均无转义）。
fn parse_json_string(buf: &[u8], i: usize) -> Option<(&[u8], usize)> {
    let start = i + 1;
    let mut j = start;
    while let Some(&c) = buf.get(j) {
        match c {
            b'\\' => j += 2, // 跳过转义对（含 \" \\ 等）
            b'"' => return Some((&buf[start..j], j + 1)),
            _ => j += 1,
        }
    }
    None // 字符串未闭合（被前缀截断）
}

/// 跳过一个 JSON 值，返回结束后下标；被前缀截断返回 None。
fn skip_value(buf: &[u8], i: usize) -> Option<usize> {
    match *buf.get(i)? {
        b'"' => parse_json_string(buf, i).map(|(_, end)| end),
        b'{' | b'[' => skip_container(buf, i),
        _ => {
            // 数字/true/false/null：读到分隔符为止
            let mut j = i;
            while let Some(&c) = buf.get(j) {
                if matches!(c, b',' | b'}' | b']' | b' ' | b'\t' | b'\n' | b'\r') {
                    break;
                }
                j += 1;
            }
            if j >= buf.len() {
                None // 标量被前缀截断
            } else {
                Some(j)
            }
        }
    }
}

/// 跳过 {…} 或 […]：字符串感知地匹配闭括号；未闭合返回 None。
fn skip_container(buf: &[u8], i: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut j = i;
    while let Some(&c) = buf.get(j) {
        match c {
            b'"' => {
                j = parse_json_string(buf, j)?.1;
                continue;
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(j + 1);
                }
            }
            _ => {}
        }
        j += 1;
    }
    None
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

    #[test]
    fn 提取顶层type_各种键序与嵌套() {
        let t = |s: &str| extract_top_level_type(s.as_bytes());
        // 紧凑/带空白/type 非首键
        assert_eq!(t(r#"{"type":"技能卡"}"#).as_deref(), Some("技能卡"));
        assert_eq!(t("{\n  \"type\" : \"事件卡\" ,\n \"name\":\"x\"}").as_deref(), Some("事件卡"));
        assert_eq!(t(r#"{"name":"x","level":0,"type":"支援卡"}"#).as_deref(), Some("支援卡"));
        // 关键：嵌套对象/字符串里的 \"type\"（如 tts_script.GMNotes）绝不误判
        let nested = r#"{"tts_script":{"GMNotes":"{\"type\":\"AgendaReference\"}"},"deck":[{"type":"x"}],"type":"诡计卡"}"#;
        assert_eq!(t(nested).as_deref(), Some("诡计卡"));
        // 仅嵌套层有 type、顶层无 → None
        assert_eq!(t(r#"{"a":{"type":"x"},"b":[1,2]}"#), None);
        // type 值非字符串 / 坏 JSON / 顶层非对象 → None
        assert_eq!(t(r#"{"type":123}"#), None);
        assert_eq!(t("not json"), None);
        assert_eq!(t(r#"["type","x"]"#), None);
    }

    #[test]
    fn 大文件type在前缀内_前缀外回退整读() {
        let tmp = tempfile::tempdir().unwrap();
        let r = tmp.path();
        // 内嵌大图在 type 之后：前缀即可命中（模拟真实卡键序）
        let big = "A".repeat(200 * 1024);
        std::fs::write(
            r.join("early.card"),
            format!(r#"{{"name":"x","type":"敌人卡","picture_base64":"{big}"}}"#),
        )
        .unwrap();
        // 超大字段在 type 之前、把 type 挤出 64KB 前缀：走整读回退仍能取到
        std::fs::write(
            r.join("late.card"),
            format!(r#"{{"picture_base64":"{big}","type":"地点卡"}}"#),
        )
        .unwrap();

        let tree = scan(r, false).unwrap();
        let by = |name: &str| {
            tree.children
                .iter()
                .find(|c| c.name == name)
                .and_then(|c| c.card_type.clone())
        };
        assert_eq!(by("early.card").as_deref(), Some("敌人卡"));
        assert_eq!(by("late.card").as_deref(), Some("地点卡"));
    }
}
