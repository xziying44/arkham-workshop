//! 内容包命令（对等旧 content_package_manager 的编号方案部分）：
//! 读 .pack 取收录卡与遭遇组集 → 逐卡读 JSON → 生成编号方案 → 应用写回卡文件。
//! TTS/ArkhamDB/PNP 导出属阶段 D，不在此模块。

use crate::state::AppState;
use arkham_core::numbering::generate_numbering_plan;
use serde_json::{json, Value};
use tauri::State;

/// 编号方案生成结果
#[derive(serde::Serialize)]
pub struct NumberingPlanResult {
    pub numbering_plan: Vec<Value>,
    pub logs: Vec<String>,
}

/// 读 .pack 文件，逐卡读取 JSON 并附 filename（对等 generate_card_numbering_plan 前半段）
fn read_package_cards(
    ws: &arkham_core::Workspace,
    package_path: &str,
    logs: &mut Vec<String>,
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let abs = ws.resolve(package_path).map_err(|e| e.to_string())?;
    let package: Value = serde_json::from_str(
        &std::fs::read_to_string(&abs).map_err(|e| format!("读取内容包失败: {e}"))?,
    )
    .map_err(|e| format!("内容包 JSON 解析失败: {e}"))?;

    let cards_meta = package.get("cards").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let encounter_sets =
        package.get("encounter_sets").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    logs.push(format!("找到 {} 张卡牌", cards_meta.len()));

    let mut cards_data = vec![];
    for meta in &cards_meta {
        let filename = meta.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        if filename.is_empty() {
            continue;
        }
        // 读卡 JSON 并合并 filename 字段（对等旧 card_data['filename'] = filename）
        let card_abs = match ws.resolve(filename) {
            Ok(p) => p,
            Err(_) => continue,
        };
        let Ok(text) = std::fs::read_to_string(&card_abs) else { continue };
        let Ok(mut card) = serde_json::from_str::<Value>(&text) else { continue };
        if let Some(obj) = card.as_object_mut() {
            obj.insert("filename".into(), json!(filename));
        }
        cards_data.push(card);
    }
    logs.push(format!("成功读取 {} 张卡牌数据", cards_data.len()));
    logs.push(format!("找到 {} 个遭遇组", encounter_sets.len()));
    Ok((cards_data, encounter_sets))
}

/// 生成卡牌编号方案（读内容包收录卡 + 遭遇组集，对等旧 generate_card_numbering_plan）
#[tauri::command]
pub fn generate_card_numbering_plan(
    state: State<'_, AppState>,
    package_path: String,
    no_encounter_position: Option<String>,
    start_number: Option<i64>,
    footer_copyright: Option<String>,
    footer_icon_path: Option<String>,
) -> Result<NumberingPlanResult, String> {
    let inner = state.inner.lock().unwrap();
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;

    let mut logs = vec!["开始生成卡牌编号方案...".to_string()];
    let (cards_data, encounter_sets) = read_package_cards(ws, &package_path, &mut logs)?;
    if cards_data.is_empty() {
        return Err("内容包中没有卡牌".into());
    }

    let plan = generate_numbering_plan(
        &cards_data,
        &encounter_sets,
        no_encounter_position.as_deref().unwrap_or("before"),
        start_number.unwrap_or(1),
        footer_copyright.as_deref().unwrap_or(""),
        footer_icon_path.as_deref().unwrap_or(""),
    );
    logs.push(format!("成功生成编号方案，共 {} 张卡牌", plan.len()));
    Ok(NumberingPlanResult { numbering_plan: plan, logs })
}

/// 编号应用结果
#[derive(serde::Serialize)]
pub struct ApplyNumberingResult {
    pub updated_count: usize,
    pub logs: Vec<String>,
}

/// 应用编号方案写回卡文件（对等旧 apply_card_numbering：
/// 编号字段仅在方案值非空时写入，footer 字段在方案含键时写入；有改动才落盘）
#[tauri::command]
pub fn apply_card_numbering(
    state: State<'_, AppState>,
    numbering_plan: Vec<Value>,
) -> Result<ApplyNumberingResult, String> {
    let inner = state.inner.lock().unwrap();
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;

    let mut logs = vec!["开始应用卡牌编号方案...".to_string()];
    let mut updated = 0;
    for plan in &numbering_plan {
        let filename = plan.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        if filename.is_empty() {
            continue;
        }
        let Ok(abs) = ws.resolve(filename) else {
            logs.push(format!("跳过: 路径非法 {filename}"));
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&abs) else {
            logs.push(format!("跳过: 无法读取卡牌 {filename}"));
            continue;
        };
        let Ok(mut card) = serde_json::from_str::<Value>(&text) else {
            logs.push(format!("跳过: 卡牌 JSON 解析失败 {filename}"));
            continue;
        };
        let Some(obj) = card.as_object_mut() else { continue };

        let mut changed = false;
        // 编号字段：仅在方案值非空字符串时写入
        for key in ["encounter_group_number", "card_number"] {
            if let Some(v) = plan.get(key).and_then(|v| v.as_str()).filter(|v| !v.is_empty()) {
                obj.insert(key.into(), json!(v));
                changed = true;
            }
        }
        // footer 字段：方案含键即写入（含空串）
        for key in ["footer_copyright", "footer_icon_path"] {
            if let Some(v) = plan.get(key) {
                obj.insert(key.into(), v.clone());
                changed = true;
            }
        }

        if changed {
            // 与旧栈一致：ensure_ascii=False、indent=2 的紧凑中文 JSON
            let serialized =
                serde_json::to_string_pretty(&card).map_err(|e| format!("序列化失败: {e}"))?;
            std::fs::write(&abs, serialized).map_err(|e| format!("保存卡牌失败 {filename}: {e}"))?;
            updated += 1;
            logs.push(format!(
                "更新成功: {filename} (编号: {}, 遭遇组编号: {})",
                plan.get("card_number").and_then(|v| v.as_str()).unwrap_or(""),
                plan.get("encounter_group_number").and_then(|v| v.as_str()).unwrap_or(""),
            ));
        }
    }
    logs.push(format!("编号应用完成，共更新 {updated} 张卡牌"));
    Ok(ApplyNumberingResult { updated_count: updated, logs })
}
