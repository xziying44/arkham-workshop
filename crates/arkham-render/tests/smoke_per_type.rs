//! 阶段 A 出口门冒烟：语料每卡型取 1 张经管线渲染无错；
//! 升级卡（语料卡型名"定制卡"）断言 box_position 非空。
//! 语料目录不存在时跳过（render-parity-fixtures 仅在门控机检出）。

use arkham_render::pipeline::Pipeline;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn load(path: &std::path::Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn 每卡型渲染冒烟与升级卡复选框坐标() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let corpus = root.join("../render-parity-fixtures/corpus");
    if !corpus.is_dir() {
        eprintln!("跳过冒烟：语料目录不存在 {}", corpus.display());
        return;
    }

    // 每卡型取排序后的首张
    let mut files: Vec<_> = std::fs::read_dir(&corpus)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "card").unwrap_or(false))
        .collect();
    files.sort();
    let mut by_type: BTreeMap<String, PathBuf> = BTreeMap::new();
    for f in files {
        let t = load(&f)
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("?")
            .to_string();
        by_type.entry(t).or_insert(f);
    }
    assert!(!by_type.is_empty(), "语料中没有任何 .card 文件");

    let mut pipeline = Pipeline::new(&root.join("assets"));
    pipeline
        .image_manager
        .set_working_directory(&root.join("fixtures/workspace-assets"));

    for (card_type, path) in &by_type {
        let data = load(path);
        let version = data
            .get("version")
            .map(|v| match v {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .unwrap_or_default();
        // 与 generate_card 命令同语义：V2 双面取正面，其余单面
        let card = if version == "2.0" {
            pipeline
                .generate_double_sided_card_image(&data)
                .unwrap_or_else(|e| panic!("卡型 {card_type} 渲染失败: {e}"))
                .0
        } else {
            pipeline
                .generate_card_image(&data)
                .unwrap_or_else(|e| panic!("卡型 {card_type} 渲染失败: {e}"))
        };
        if card_type == "定制卡" {
            assert!(
                !card.get_upgrade_card_box_position().is_empty(),
                "升级卡 box_position 不应为空"
            );
        }
        println!("[冒烟 OK] {card_type}");
    }
}
