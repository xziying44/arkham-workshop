//! ArkhamDB 导入对等测试：逐场景比对 Rust ArkhamDbConverter 与旧 Python
//! ArkhamDBConverter 的 .card 输出。夹具由 tools/parity/gen_arkhamdb_fixtures.py
//! 从本地 db_cards.json 静态库 + 一张合成格式化压力卡生成。
//!
//! 比对方式：双方都经 serde_json（preserve_order）序列化为紧凑串后比较，
//! 因此同时校验字段内容与键插入顺序。

use arkham_core::arkhamdb::ArkhamDbConverter;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/arkhamdb")
}

#[test]
fn 全部场景导入逐字段对等() {
    let index: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(fixtures_dir().join("index.json")).expect("缺少 arkhamdb index.json"),
    )
    .unwrap();
    assert!(!index.is_empty(), "ArkhamDB 夹具索引为空");

    for name in &index {
        let fx: Value = serde_json::from_str(
            &std::fs::read_to_string(fixtures_dir().join(format!("{name}.json"))).unwrap(),
        )
        .unwrap();

        let conv = ArkhamDbConverter::new(fx["source"].clone());
        let actual = match fx["side"].as_str().unwrap() {
            "back" => conv.convert_back(),
            _ => conv.convert_front(),
        }
        .unwrap_or_else(|| panic!("场景 {name} 转换返回 None"));

        let expected = &fx["expected"];
        assert_eq!(
            serde_json::to_string(&actual).unwrap(),
            serde_json::to_string(expected).unwrap(),
            "场景 {name} 的导入结果不一致",
        );
    }
}
