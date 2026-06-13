//! TTS 物品（卡牌对象）导出对等测试：逐场景比对 Rust 组装的对象与旧 Python
//! TTSCardConverter 输出。GUID/Transform 为随机量，从夹具注入后比对其余字段。
//! 比对经 serde_json（preserve_order）序列化为紧凑串，同时校验字段内容与键顺序。

use arkham_core::tts::object::{build_card_object, build_image_object, TtsObjectParams};
use arkham_core::tts::TtsGenerator;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tts_object")
}

fn templates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/templates")
}

fn params_of(p: &Value) -> TtsObjectParams<'_> {
    TtsObjectParams {
        card_id: p["card_id"].as_i64().unwrap(),
        custom_deck_id: p["custom_deck_id"].as_str().unwrap(),
        face_url: p["face_url"].as_str().unwrap(),
        back_url: p["back_url"].as_str().unwrap(),
        num_width: p["num_width"].as_i64().unwrap(),
        num_height: p["num_height"].as_i64().unwrap(),
        unique_back: p["unique_back"].as_bool().unwrap(),
    }
}

#[test]
fn 全部场景物品导出逐字段对等() {
    let index: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(fixtures_dir().join("index.json")).expect("缺少 tts_object index"),
    )
    .unwrap();
    assert!(!index.is_empty(), "TTS 物品夹具索引为空");

    let gen = TtsGenerator::new(templates_dir(), None);

    for name in &index {
        let fx: Value = serde_json::from_str(
            &std::fs::read_to_string(fixtures_dir().join(format!("{name}.json"))).unwrap(),
        )
        .unwrap();
        let expected = &fx["object"];
        let guid = expected["GUID"].as_str().unwrap();
        let transform = expected["Transform"].clone();
        let p = params_of(&fx["params"]);

        let actual = match fx["kind"].as_str().unwrap() {
            "image" => build_image_object(fx["image_name"].as_str().unwrap(), &p, guid, transform),
            _ => build_card_object(&gen, &fx["card"], None, &p, guid, transform),
        };

        assert_eq!(
            serde_json::to_string(&actual).unwrap(),
            serde_json::to_string(expected).unwrap(),
            "场景 {name} 的 TTS 物品对象不一致",
        );
    }
}
