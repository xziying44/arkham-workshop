//! 验证 apply_numbering_plan 写回后保持原卡键序（preserve_order 生效）
//! 并只改动编号字段——对等旧 Python dict 保序行为。

use arkham_core::numbering::{apply_numbering_plan, generate_numbering_plan};
use serde_json::json;

#[test]
fn 应用编号保持键序且仅改编号字段() {
    // 卡片键序：name → type → class → quantity（非字母序，检验保序）
    let card = json!({
        "name": "守卫",
        "type": "支援卡",
        "class": "守护者",
        "quantity": 1,
        "filename": "g.card",
    });
    let plan = generate_numbering_plan(&[card.clone()], &[], "before", 1, "", "");
    let applied = apply_numbering_plan(&[card], &plan);

    // 序列化后键顺序应保持插入序，且新增 card_number/encounter_group_number 在尾部
    let text = serde_json::to_string_pretty(&applied[0]).unwrap();
    let name_pos = text.find("\"name\"").unwrap();
    let type_pos = text.find("\"type\"").unwrap();
    let class_pos = text.find("\"class\"").unwrap();
    assert!(name_pos < type_pos && type_pos < class_pos, "原键序被打乱: {text}");

    // 编号字段已写入
    assert_eq!(applied[0]["card_number"], json!("1"));
    assert_eq!(applied[0]["encounter_group_number"], json!(""));
    // 原字段值不变
    assert_eq!(applied[0]["name"], json!("守卫"));
    assert_eq!(applied[0]["class"], json!("守护者"));
}
