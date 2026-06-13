//! 工作区与文件命令（路径校验集中在 arkham-core::Workspace）

use crate::state::AppState;
use arkham_core::{file_tree, FileNode, Workspace};
use tauri::State;

#[derive(serde::Serialize)]
pub struct WorkspaceInfo {
    pub directory: String,
    pub name: String,
}

/// 取已打开的工作区，未打开返回中文错误
macro_rules! ws {
    ($inner:expr) => {
        $inner.workspace.as_ref().ok_or("尚未打开工作区")?
    };
}

#[tauri::command]
pub fn open_workspace(
    state: State<'_, AppState>,
    directory: String,
) -> Result<WorkspaceInfo, String> {
    let workspace =
        Workspace::open(std::path::Path::new(&directory)).map_err(|e| e.to_string())?;
    let info = WorkspaceInfo {
        directory: workspace.root().display().to_string(),
        name: workspace
            .root()
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| directory.clone()),
    };
    arkham_core::recent::add(&info.directory).map_err(|e| e.to_string())?;
    let mut inner = state.inner.lock().unwrap();
    inner.workspace = Some(workspace);
    // 工作区配置接线到渲染管线（遭遇组目录）
    crate::state::sync_pipeline_config(&mut inner);
    Ok(info)
}

#[tauri::command]
pub fn get_file_tree(
    state: State<'_, AppState>,
    include_hidden: Option<bool>,
) -> Result<FileNode, String> {
    let inner = state.inner.lock().unwrap();
    let ws = ws!(inner);
    file_tree::scan(ws.root(), include_hidden.unwrap_or(false)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_directory(
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<(), String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).create_directory(&parent, &name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn create_file(
    state: State<'_, AppState>,
    parent: String,
    name: String,
    content: Option<String>,
) -> Result<(), String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner)
        .create_file(&parent, &name, content.as_deref().unwrap_or(""))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn rename_item(
    state: State<'_, AppState>,
    old_path: String,
    new_name: String,
) -> Result<(), String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).rename(&old_path, &new_name).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_item(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).delete(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn read_file(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_file(
    state: State<'_, AppState>,
    path: String,
    content: String,
) -> Result<(), String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).write_string(&path, &content).map_err(|e| e.to_string())
}

/// 读图片为 dataURL（按扩展名定 MIME）
#[tauri::command]
pub fn read_image(state: State<'_, AppState>, path: String) -> Result<String, String> {
    use base64::Engine;
    let inner = state.inner.lock().unwrap();
    let bytes = ws!(inner).read_bytes(&path).map_err(|e| e.to_string())?;
    let mime = match path.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    };
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

#[tauri::command]
pub fn get_file_info(
    state: State<'_, AppState>,
    path: String,
) -> Result<arkham_core::workspace::FileInfo, String> {
    let inner = state.inner.lock().unwrap();
    ws!(inner).file_info(&path).map_err(|e| e.to_string())
}
