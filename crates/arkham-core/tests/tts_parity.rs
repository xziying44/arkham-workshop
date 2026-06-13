//! TTS 脚本生成对等测试：逐场景比对 Rust 生成的 GMNotes/LuaScript 与旧 Python 夹具，
//! 逐字节相等。夹具由 tools/parity/gen_tts_fixtures.py 从旧 bin/tts_script_generator.py 生成。

use arkham_core::tts::TtsGenerator;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tts")
}

fn templates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/templates")
}

#[test]
fn 全部场景gmnotes与lua逐字节对等() {
    let index: Vec<String> = serde_json::from_str(
        &std::fs::read_to_string(fixtures_dir().join("index.json")).expect("缺少 tts index.json"),
    )
    .unwrap();
    assert!(!index.is_empty(), "TTS 夹具索引为空");

    // 工作区为 None：场景均提供显式 script_id，不触发路径解析
    let gen = TtsGenerator::new(templates_dir(), None);

    for name in &index {
        let fx: Value = serde_json::from_str(
            &std::fs::read_to_string(fixtures_dir().join(format!("{name}.json"))).unwrap(),
        )
        .unwrap();
        let scripts = gen.generate(&fx["card"]);
        assert_eq!(
            scripts.gmnotes,
            fx["expected_gmnotes"].as_str().unwrap(),
            "场景 {name} 的 GMNotes 不一致",
        );
        assert_eq!(
            scripts.lua_script,
            fx["expected_lua"].as_str().unwrap(),
            "场景 {name} 的 LuaScript 不一致",
        );
    }
}
