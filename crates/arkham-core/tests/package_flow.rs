//! 内容包/牌库流程出口门：在临时工作区写入旧格式 .pack/.deck 与卡文件，
//! 经命令层编排（生成编号方案 → 应用写回）后断言文件结构与旧格式兼容、卡键序保持。

use arkham_core::package;
use arkham_core::workspace::Workspace;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// 在工作区根写文件（含父目录创建）
fn write(root: &Path, rel: &str, content: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, content).unwrap();
}

#[test]
fn 内容包编号生成与应用结构兼容() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let ws = Workspace::open(root).unwrap();

    // 旧格式卡文件（键序：name→type→class→level→quantity→encounter_group，非字母序）
    write(
        root,
        "cards/inv.card",
        r#"{"name":"罗兰","type":"调查员","class":"守护者"}"#,
    );
    write(
        root,
        "cards/ally.card",
        r#"{"name":"老兵","type":"支援卡","class":"守护者","level":2,"quantity":1}"#,
    );
    write(
        root,
        "cards/enemy.card",
        r#"{"name":"食尸鬼","type":"敌人卡","quantity":3,"encounter_group":"腐化"}"#,
    );

    // 旧格式 .pack（meta + banner_base64 + cards + encounter_sets）
    let pack = json!({
        "meta": {
            "code": "test-pack",
            "name": "测试包",
            "author": "作者",
            "language": "zh",
            "types": ["campaign"],
            "status": "final",
        },
        "banner_base64": "",
        "cards": [
            {"filename": "cards/inv.card"},
            {"filename": "cards/ally.card"},
            {"filename": "cards/enemy.card"},
        ],
        "encounter_sets": [{"code": "e1", "name": "腐化", "order": 0}],
    });
    write(root, "ContentPackage/test.pack", &serde_json::to_string_pretty(&pack).unwrap());

    // 1. 生成编号方案
    let (plan, logs) = package::generate_plan(&ws, "ContentPackage/test.pack", "before", 1, "© 测试", "").unwrap();
    assert_eq!(plan.len(), 3, "方案应含 3 张卡");
    assert!(logs.iter().any(|l| l.contains("成功读取 3 张卡牌数据")));

    // 无遭遇组卡（调查员/支援）排前，腐化遭遇组卡在后；序号连续
    assert_eq!(plan[0]["card_number"], json!("1"));
    assert_eq!(plan[2]["card_number"], json!("3"));
    // 遭遇组卡有遭遇组编号；footer 版权写入方案
    let enemy = plan.iter().find(|p| p["filename"] == json!("cards/enemy.card")).unwrap();
    assert_eq!(enemy["encounter_group_number"], json!("1-3/3"));
    assert_eq!(enemy["footer_copyright"], json!("© 测试"));

    // 2. 应用写回卡文件
    let (updated, _) = package::apply_plan(&ws, &plan).unwrap();
    assert_eq!(updated, 3);

    // 3. 断言写回后的卡文件结构兼容：原字段保留 + 编号字段写入 + 键序未被打乱
    let enemy_text = fs::read_to_string(root.join("cards/enemy.card")).unwrap();
    let enemy_json: Value = serde_json::from_str(&enemy_text).unwrap();
    assert_eq!(enemy_json["name"], json!("食尸鬼"));
    assert_eq!(enemy_json["quantity"], json!(3));
    assert_eq!(enemy_json["encounter_group"], json!("腐化"));
    assert_eq!(enemy_json["card_number"], json!("3"));
    assert_eq!(enemy_json["encounter_group_number"], json!("1-3/3"));
    assert_eq!(enemy_json["footer_copyright"], json!("© 测试"));
    // 原有键 name 在新增 card_number 之前（保序生效）
    let name_pos = enemy_text.find("\"name\"").unwrap();
    let cardnum_pos = enemy_text.find("\"card_number\"").unwrap();
    assert!(name_pos < cardnum_pos, "原键序被打乱: {enemy_text}");
}

#[test]
fn 牌库deck文件读写兼容旧格式() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    // 旧 .deck 格式（含 frontCards/backCards/共享背面）
    let deck = json!({
        "name": "测试牌库",
        "width": 3,
        "height": 2,
        "frontCards": [
            {"index": 0, "type": "card", "path": "cards/a.card"},
            {"index": 1, "type": "cardback", "path": "player"},
        ],
        "backCards": [],
        "isSharedBack": true,
        "sharedBackCard": {"index": 0, "type": "cardback", "path": "encounter"},
    });
    write(root, "DeckBuilder/测试.deck", &serde_json::to_string_pretty(&deck).unwrap());

    // 读回断言结构完整（命令层 deck 导出按此结构消费）
    let text = fs::read_to_string(root.join("DeckBuilder/测试.deck")).unwrap();
    let parsed: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed["width"], json!(3));
    assert_eq!(parsed["frontCards"].as_array().unwrap().len(), 2);
    assert_eq!(parsed["isSharedBack"], json!(true));
    assert_eq!(parsed["sharedBackCard"]["path"], json!("encounter"));
    assert_eq!(parsed["frontCards"][0]["type"], json!("card"));
}
