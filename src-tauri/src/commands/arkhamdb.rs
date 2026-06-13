//! ArkhamDB 导入命令：把外部传入的 ArkhamDB 单卡 JSON 转换为 .card 数据。
//!
//! 本命令不发起任何网络请求——ArkhamDB JSON 由前端提供（粘贴或前端自行抓取），
//! 后端仅做纯转换与基本校验，符合“禁止真实调用外部服务”的约束。

use arkham_core::arkhamdb::ArkhamDbConverter;
use serde_json::{Map, Value};

/// 导入结果：正面（必有）与可选背面
#[derive(serde::Serialize)]
pub struct ArkhamDbImport {
    pub front: Value,
    pub back: Option<Value>,
}

/// 转换单张 ArkhamDB 卡牌为 .card 数据；不支持的类型返回错误。
/// encounter_index 为可选遭遇组编号索引（card code → "x/总"）。
#[tauri::command]
pub fn import_arkhamdb_card(
    card_data: Value,
    encounter_index: Option<Value>,
) -> Result<ArkhamDbImport, String> {
    let index: Map<String, Value> = match encounter_index {
        Some(Value::Object(m)) => m,
        _ => Map::new(),
    };
    let conv = ArkhamDbConverter::with_index(card_data, index);
    let front = conv
        .convert_front()
        .ok_or_else(|| "无法转换：缺少 type_code 或该卡牌类型尚未支持导入".to_string())?;
    let back = conv.convert_back();
    Ok(ArkhamDbImport { front, back })
}
