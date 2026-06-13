//! TTS 命令（对等旧 /api/tts/generate）：为卡牌生成 GMNotes 与 LuaScript。
//! 工作区用于解析签名卡/绑定卡相对路径；模板取自 assets/templates。

use crate::state::AppState;
use arkham_core::tts::{TtsGenerator, TtsScripts};
use serde_json::Value;
use tauri::State;

/// 生成卡牌 TTS 脚本（v2 走 tts_config 生成，否则回传旧 tts_script 字段）
#[tauri::command]
pub fn generate_tts_scripts(
    state: State<'_, AppState>,
    card_data: Value,
) -> Result<TtsScripts, String> {
    let inner = state.inner.lock().unwrap();
    let templates_dir = inner.pipeline.assets_root.join("templates");
    let gen = TtsGenerator::new(templates_dir, inner.workspace.as_ref());
    Ok(gen.generate(&card_data))
}
