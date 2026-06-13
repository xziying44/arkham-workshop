//! 编号方案对等测试：逐场景比对 Rust generate/apply 与旧 Python 夹具的输出。
//! 夹具由 tools/parity/gen_numbering_fixtures.py 从旧 bin/card_numbering.py 生成。

use arkham_core::numbering::{apply_numbering_plan, generate_numbering_plan};
use serde_json::Value;
use std::path::Path;

fn fixtures_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/numbering")
}

fn load(name: &str) -> Value {
    let path = fixtures_dir().join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("缺少夹具: {}", path.display())))
        .unwrap()
}

#[test]
fn 全部场景方案与应用逐字段对等() {
    let index: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(fixtures_dir().join("index.json")).expect("缺少 index.json"),
    )
    .unwrap();
    assert!(!index.is_empty(), "夹具索引为空");

    for name in &index {
        let fx = load(name);
        let cards: Vec<Value> = fx["cards"].as_array().unwrap().clone();
        let sets: Vec<Value> = fx["encounter_sets"].as_array().unwrap().clone();
        let opts = &fx["options"];
        let position = opts.get("no_encounter_position").and_then(|v| v.as_str()).unwrap_or("before");
        let start = opts.get("start_number").and_then(|v| v.as_i64()).unwrap_or(1);
        let footer_copyright = opts.get("footer_copyright").and_then(|v| v.as_str()).unwrap_or("");
        let footer_icon = opts.get("footer_icon_path").and_then(|v| v.as_str()).unwrap_or("");

        let plan = generate_numbering_plan(&cards, &sets, position, start, footer_copyright, footer_icon);
        assert_eq!(
            Value::Array(plan.clone()),
            fx["expected_plan"],
            "场景 {name} 的编号方案不一致",
        );

        let applied = apply_numbering_plan(&cards, &plan);
        assert_eq!(
            Value::Array(applied),
            fx["expected_applied"],
            "场景 {name} 的应用结果不一致",
        );
    }
}
