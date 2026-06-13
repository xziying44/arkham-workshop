//! 导出命令：单卡出血导出落盘（对等旧 /api/export-card + export_card_with_params）

use crate::state::AppState;
use arkham_render::export::{ExportFormat, ExportParams};
use image::RgbaImage;
use std::path::Path;
use tauri::State;

/// 按格式保存导出成品（JPG 转 RGB + 质量参数；PNG 原样）
fn save_export(img: &RgbaImage, path: &Path, params: &ExportParams) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("创建导出目录失败: {e}"))?;
    }
    match params.format {
        ExportFormat::Jpg => {
            let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
            let file = std::fs::File::create(path).map_err(|e| format!("创建文件失败: {e}"))?;
            let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
                std::io::BufWriter::new(file),
                params.quality,
            );
            enc.encode_image(&rgb).map_err(|e| format!("JPG 编码失败: {e}"))?;
        }
        ExportFormat::Png => {
            let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
            rgb.save(path).map_err(|e| format!("PNG 保存失败: {e}"))?;
        }
    }
    Ok(())
}

/// 导出卡牌到工作区 export/ 目录（单面 `<名>.<扩展名>`，双面 `<名>_a/_b`）。
/// 返回保存的文件相对路径列表。
#[tauri::command]
pub fn export_card(
    state: State<'_, AppState>,
    card_path: String,
    export_filename: String,
    export_params: serde_json::Value,
) -> Result<Vec<String>, String> {
    let mut inner = state.inner.lock().unwrap();
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let abs = ws.resolve(&card_path).map_err(|e| e.to_string())?;
    let json_data: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&abs).map_err(|e| format!("读取卡牌失败: {e}"))?,
    )
    .map_err(|e| format!("卡牌 JSON 解析失败: {e}"))?;

    let params = ExportParams::from_json(&export_params).map_err(|e| e.to_string())?;
    let export_dir = ws.root().join("export");
    let ext = match params.format {
        ExportFormat::Png => "png",
        ExportFormat::Jpg => "jpg",
    };

    let version = json_data
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let mut saved = vec![];
    if version == "2.0" {
        let (front, back) = inner
            .pipeline
            .export_double_sided_card_image(&json_data, &params)
            .map_err(|e| e.to_string())?;
        let front_path = export_dir.join(format!("{export_filename}_a.{ext}"));
        save_export(&front, &front_path, &params)?;
        saved.push(format!("export/{export_filename}_a.{ext}"));
        if let Some(back) = back {
            let back_path = export_dir.join(format!("{export_filename}_b.{ext}"));
            save_export(&back, &back_path, &params)?;
            saved.push(format!("export/{export_filename}_b.{ext}"));
        }
    } else {
        let img = inner
            .pipeline
            .export_card_image(&json_data, &params)
            .map_err(|e| e.to_string())?;
        let path = export_dir.join(format!("{export_filename}.{ext}"));
        save_export(&img, &path, &params)?;
        saved.push(format!("export/{export_filename}.{ext}"));
    }
    Ok(saved)
}
