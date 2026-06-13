//! 目录选择、最近项目与配置命令

use crate::state::AppState;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn select_directory(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let folder = app.dialog().file().blocking_pick_folder();
    Ok(folder.and_then(|p| p.into_path().ok()).map(|p| p.display().to_string()))
}

#[tauri::command]
pub fn get_recent_projects() -> Result<Vec<String>, String> {
    arkham_core::recent::list().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_recent_project(directory: String) -> Result<Vec<String>, String> {
    arkham_core::recent::remove(&directory).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_recent_projects() -> Result<(), String> {
    arkham_core::recent::clear().map_err(|e| e.to_string())
}

/// 遭遇组列表：扫描工作区配置的遭遇组目录（对等旧 /api/encounter-groups）
#[tauri::command]
pub fn list_encounter_groups(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    let inner = state.inner.lock().unwrap();
    let ws = inner.workspace.as_ref().ok_or("未打开工作区")?;
    let config = arkham_core::config::load_workspace(ws.root()).map_err(|e| e.to_string())?;
    Ok(arkham_core::encounter::list_encounter_groups(ws.root(), &config))
}

/// 配置：已打开工作区 → 工作区配置；否则全局配置（对等旧 /api/config 路由）
#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let inner = state.inner.lock().unwrap();
    match &inner.workspace {
        Some(ws) => arkham_core::config::load_workspace(ws.root()).map_err(|e| e.to_string()),
        None => arkham_core::config::load_global().map_err(|e| e.to_string()),
    }
}

#[tauri::command]
pub fn set_config(
    state: State<'_, AppState>,
    config: serde_json::Value,
) -> Result<(), String> {
    let mut inner = state.inner.lock().unwrap();
    let result = match &inner.workspace {
        Some(ws) => {
            arkham_core::config::save_workspace(ws.root(), &config).map_err(|e| e.to_string())
        }
        None => arkham_core::config::save_global(&config).map_err(|e| e.to_string()),
    };
    // 配置变更立即同步到渲染管线（遭遇组目录改动无需重开工作区）
    crate::state::sync_pipeline_config(&mut inner);
    result
}
