//! 内容包命令（薄封装 arkham_core::package 的编号编排）：
//! 编号方案生成 + 应用写回卡文件。TTS/ArkhamDB/PNP 导出属阶段 D，不在此模块。

use crate::state::AppState;
use arkham_core::package;
use serde_json::Value;
use tauri::State;

/// 编号方案生成结果
#[derive(serde::Serialize)]
pub struct NumberingPlanResult {
    pub numbering_plan: Vec<Value>,
    pub logs: Vec<String>,
}

/// 生成卡牌编号方案（读内容包收录卡 + 遭遇组集）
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
    let (numbering_plan, logs) = package::generate_plan(
        ws,
        &package_path,
        no_encounter_position.as_deref().unwrap_or("before"),
        start_number.unwrap_or(1),
        footer_copyright.as_deref().unwrap_or(""),
        footer_icon_path.as_deref().unwrap_or(""),
    )
    .map_err(|e| e.to_string())?;
    Ok(NumberingPlanResult { numbering_plan, logs })
}

/// 编号应用结果
#[derive(serde::Serialize)]
pub struct ApplyNumberingResult {
    pub updated_count: usize,
    pub logs: Vec<String>,
}

/// 应用编号方案写回卡文件
#[tauri::command]
pub fn apply_card_numbering(
    state: State<'_, AppState>,
    numbering_plan: Vec<Value>,
) -> Result<ApplyNumberingResult, String> {
    let inner = state.inner.lock().unwrap();
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let (updated_count, logs) = package::apply_plan(ws, &numbering_plan).map_err(|e| e.to_string())?;
    Ok(ApplyNumberingResult { updated_count, logs })
}
