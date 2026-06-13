//! 多语言卡牌配置命令（对等旧 /api/language-config GET/PUT）。
//!
//! GET：优先读用户配置（配置目录/language_config.json），否则读默认模板
//! （assets/fonts/language_config.json）；并返回可用字体显示名、字体目录信息。
//! PUT：把配置写回用户配置文件（pretty，indent 2）。

use crate::state::AppState;
use arkham_render::resources::FontManager;
use serde_json::{json, Value};
use std::path::PathBuf;
use tauri::State;

/// 用户语言配置文件路径（配置目录/language_config.json）
fn user_config_path() -> Result<PathBuf, String> {
    arkham_core::config::config_dir()
        .map(|d| d.join("language_config.json"))
        .map_err(|e| format!("定位配置目录失败: {e}"))
}

/// 读取多语言配置 + 可用字体 + 字体目录信息
#[tauri::command]
pub fn get_language_config(state: State<'_, AppState>) -> Result<Value, String> {
    let inner = state.inner.lock().unwrap();
    let assets_root = inner.pipeline.assets_root.clone();

    // 配置数据：用户配置优先，其次默认模板，再次空数组
    let user_path = user_config_path()?;
    let default_path = assets_root.join("fonts/language_config.json");
    let config_data: Value = if user_path.exists() {
        read_json_array(&user_path)
    } else if default_path.exists() {
        read_json_array(&default_path)
    } else {
        json!([])
    };

    // 字体目录：工作区 fonts 优先
    let default_fonts_dir = assets_root.join("fonts");
    let workspace_fonts_dir = inner
        .workspace
        .as_ref()
        .map(|ws| ws.root().join("fonts"))
        .filter(|p| p.is_dir());
    let fonts_dir_is_workspace = workspace_fonts_dir.is_some();

    // 字体显示名：构建 FontManager（附加工作区字体目录）后取显示名
    let mut fm = FontManager::new(&assets_root, "zh");
    if let Some(ws_fonts) = &workspace_fonts_dir {
        fm.add_font_folder(ws_fonts);
    }
    let fonts = fm.get_available_font_display_names();

    let fonts_dir = workspace_fonts_dir
        .clone()
        .unwrap_or(default_fonts_dir);

    Ok(json!({
        "config": config_data,
        "fonts": fonts,
        "fontsDir": fonts_dir.to_string_lossy(),
        "fontsDirIsWorkspace": fonts_dir_is_workspace,
    }))
}

/// 保存多语言配置到用户配置文件
#[tauri::command]
pub fn save_language_config(config: Value) -> Result<(), String> {
    let path = user_config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let text = serde_json::to_string_pretty(&config).map_err(|e| format!("序列化配置失败: {e}"))?;
    std::fs::write(&path, text).map_err(|e| format!("写入配置失败: {e}"))?;
    Ok(())
}

/// 读取 JSON 文件并确保为数组，失败回退空数组
fn read_json_array(path: &PathBuf) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .filter(Value::is_array)
        .unwrap_or_else(|| json!([]))
}
