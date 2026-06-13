//! 卡图命令：generate_card（预览）/ save_card（落盘）

use crate::state::AppState;
use arkham_render::card::Card;
use base64::Engine;
use tauri::State;

#[derive(serde::Serialize)]
pub struct GenerateCardResult {
    pub image: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub back_image: Option<String>,
    /// 升级卡复选框坐标（last_render_list 派生，供预览定位与 TTS 升级表采集）
    pub box_position: Vec<[i64; 2]>,
}

/// Card → PNG dataURL
fn encode_png(card: &Card) -> Result<String, String> {
    let mut buf = std::io::Cursor::new(Vec::new());
    card.image
        .pixels
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {e}"))?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
    ))
}

#[tauri::command]
pub fn generate_card(
    state: State<'_, AppState>,
    json_data: serde_json::Value,
) -> Result<GenerateCardResult, String> {
    let mut inner = state.inner.lock().unwrap();
    let version = json_data
        .get("version")
        .map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    if version == "2.0" {
        let (front, back) = inner
            .pipeline
            .generate_double_sided_card_image(&json_data)
            .map_err(|e| e.to_string())?;
        Ok(GenerateCardResult {
            image: encode_png(&front)?,
            back_image: back.as_ref().map(encode_png).transpose()?,
            box_position: front.get_upgrade_card_box_position(),
        })
    } else {
        let card = inner
            .pipeline
            .generate_card_image(&json_data)
            .map_err(|e| e.to_string())?;
        Ok(GenerateCardResult {
            image: encode_png(&card)?,
            back_image: None,
            box_position: card.get_upgrade_card_box_position(),
        })
    }
}

#[tauri::command]
pub fn save_card(
    state: State<'_, AppState>,
    json_data: serde_json::Value,
    filename: String,
    parent_path: String,
    format: Option<String>,
    quality: Option<u8>,
) -> Result<Vec<String>, String> {
    let mut inner = state.inner.lock().unwrap();
    // 先渲后存：渲染借 pipeline（可变），存盘路径经 workspace 校验
    let version = json_data
        .get("version")
        .map(|v| match v {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    let (front, back) = if version == "2.0" {
        let (f, b) = inner
            .pipeline
            .generate_double_sided_card_image(&json_data)
            .map_err(|e| e.to_string())?;
        (f, b)
    } else {
        let f = inner
            .pipeline
            .generate_card_image(&json_data)
            .map_err(|e| e.to_string())?;
        (f, None)
    };

    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let fmt = format.unwrap_or_else(|| "PNG".into()).to_uppercase();
    let ext = if fmt == "JPG" { "jpg" } else { "png" };
    let _ = quality; // JPG 质量参数随导出链阶段接入压缩器
    let mut saved = Vec::new();
    let mut save_one = |card: &Card, suffix: &str| -> Result<(), String> {
        let rel = if parent_path.is_empty() {
            format!("{filename}{suffix}.{ext}")
        } else {
            format!("{parent_path}/{filename}{suffix}.{ext}")
        };
        let abs = ws.resolve(&rel).map_err(|e| e.to_string())?;
        if ext == "jpg" {
            let rgb = image::DynamicImage::ImageRgba8(card.image.pixels.clone()).to_rgb8();
            rgb.save(&abs).map_err(|e| e.to_string())?;
        } else {
            card.image.pixels.save(&abs).map_err(|e| e.to_string())?;
        }
        saved.push(rel);
        Ok(())
    };
    save_one(&front, "")?;
    if let Some(b) = &back {
        save_one(b, "_back")?;
    }
    Ok(saved)
}
