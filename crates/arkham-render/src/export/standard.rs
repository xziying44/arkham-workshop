//! 标准出血编排（对等旧 ExportHelper._bleeding / _standard_bleeding /
//! _bleeding_submit_icon）：出血 UI 贴图 → 投入图标 → 二次镜像扩展。
//! 注意：内部尺寸计算沿用旧实现的 300dpi 基准（行为即兼容性），
//! 最终 DPI 缩放在文字层阶段完成。

use super::bleed::mirror_extend;
use super::params::{
    calculate_pixel_dimensions, physical_to_pixel, BleedMode, BleedModel, ExportParams,
    ExportSize,
};
use crate::compose::paste_masked;
use crate::resources::ImageManager;
use anyhow::{bail, Result};
use image::RgbaImage;
use serde_json::Value;

fn s<'a>(json: &'a Value, key: &str) -> &'a str {
    json.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

fn is_horizontal(img: &RgbaImage) -> bool {
    img.width() > img.height()
}

/// 出血模型分发：镜像本地实现；LaMa 仅接口（对等使命书：不实调外部服务）
fn extend(model: BleedModel, img: &RgbaImage, tw: u32, th: u32) -> Result<RgbaImage> {
    match model {
        BleedModel::Mirror => Ok(mirror_extend(img, tw, th)),
        BleedModel::Lama => bail!("LaMa 出血服务未接入：当前版本仅支持镜像出血"),
    }
}

/// 出血 UI 图名（对等旧 _standard_bleeding 的 ui_name 构建规则）
pub fn bleed_ui_name(card_json: &Value) -> String {
    let card_type = s(card_json, "type");
    let card_class = s(card_json, "class");
    // Python truthiness 对等：非零数字 / 非空字符串 / true 均为真
    let truthy = |key: &str| match card_json.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) != 0.0,
        Some(Value::String(s)) => !s.is_empty(),
        _ => false,
    };
    let is_back = truthy("is_back");
    let mirror = truthy("mirror");

    let mut name = String::from("出血_");
    if card_class == "弱点" {
        name.push_str("弱点");
        name.push_str(card_type);
    } else if card_type == "调查员卡背" {
        name.push_str("调查员卡");
        name.push('-');
        name.push_str(card_class);
        name.push_str("-卡背");
    } else if (card_type == "场景卡" || card_type == "密谋卡") && is_back {
        name.push_str(card_type);
        name.push_str("-卡背");
    } else if (card_type == "场景卡" || card_type == "密谋卡") && !is_back && mirror {
        name.push_str(card_type);
        name.push_str("-镜像");
    } else {
        name.push_str(card_type);
        if matches!(card_type, "事件卡" | "技能卡" | "支援卡" | "调查员卡") {
            name.push('-');
            name.push_str(card_class);
        }
    }
    if card_type == "地点卡" {
        name.push('-');
        let lt = s(card_json, "location_type");
        name.push_str(if lt.is_empty() { "已揭示" } else { lt });
    }
    if matches!(card_type, "地点卡" | "敌人卡") && !s(card_json, "subtitle").is_empty() {
        name.push_str("-副标题");
    }
    if card_type == "调查员卡" {
        name.push_str("-底图");
    }
    name
}

/// 出血投入图标（对等旧 _bleeding_submit_icon：左缘 15px 条带逐个贴回）
fn bleeding_submit_icon(
    image_manager: &mut ImageManager,
    card_json: &Value,
    card_map: &mut RgbaImage,
) {
    if s(card_json, "type").contains("大画") {
        return;
    }
    let Some(icons) = card_json.get("submit_icon").and_then(|v| v.as_array()) else {
        return;
    };
    let card_class = s(card_json, "class").to_string();
    let offset: i64 = if s(card_json, "type") == "事件卡" { 20 } else { 19 };
    for (i, icon) in icons.iter().enumerate() {
        let Some(icon) = icon.as_str() else { continue };
        let Some(img) = image_manager.get_image(&format!("投入-{card_class}-{icon}")) else {
            continue;
        };
        // 裁剪为左缘 15 像素宽条带
        let h = img.pixels.height();
        let strip = image::imageops::crop_imm(&img.pixels, 0, 0, 15, h).to_image();
        paste_masked(card_map, &strip, 0, 167 + i as i64 * 80 + offset);
    }
}

/// 标准出血（对等旧 _standard_bleeding）：有出血 UI 时先扩展到 768×1087 再叠 UI
fn standard_bleeding(
    params: &ExportParams,
    image_manager: &mut ImageManager,
    card_json: &Value,
    image: RgbaImage,
) -> Result<RgbaImage> {
    let ui_name = bleed_ui_name(card_json);
    let ui = image_manager.get_image(&ui_name).map(|p| p.pixels.clone());
    let mut card_map = match ui {
        Some(ui) => {
            // 标准出血尺寸 768×1087（61×88 + 2mm @300dpi），横向交换
            let mut m = if is_horizontal(&image) {
                extend(params.bleed_model, &image, 1087, 768)?
            } else {
                extend(params.bleed_model, &image, 768, 1087)?
            };
            paste_masked(&mut m, &ui, 0, 0);
            m
        }
        None => image,
    };
    bleeding_submit_icon(image_manager, card_json, &mut card_map);
    Ok(card_map)
}

/// 出血主流程（对等旧 _bleeding）：返回 300dpi 基准的出血图
pub fn bleeding(
    params: &ExportParams,
    image_manager: &mut ImageManager,
    card_json: &Value,
    card_map: RgbaImage,
) -> Result<RgbaImage> {
    // 调查员小卡固定 41×63mm（用本次 DPI；其余走 300dpi 基准——旧实现如此）
    let (width, height) = if s(card_json, "type") == "调查员小卡" {
        physical_to_pixel(params.dpi, params.bleed, 41.0, 63.0)
    } else if params.bleed_mode == BleedMode::Stretch {
        calculate_pixel_dimensions(300, params.bleed, ExportSize::Size61x88)
    } else {
        calculate_pixel_dimensions(300, params.bleed, params.size)
    };

    let use_external = card_json
        .get("use_external_image")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let card_map = if use_external != 1 {
        standard_bleeding(params, image_manager, card_json, card_map)?
    } else {
        card_map
    };

    // 二次扩展到目标尺寸（横向交换宽高）
    if is_horizontal(&card_map) {
        extend(params.bleed_model, &card_map, height, width)
    } else {
        extend(params.bleed_model, &card_map, width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 出血图名构建规则() {
        assert_eq!(
            bleed_ui_name(&json!({"type": "技能卡", "class": "守护者"})),
            "出血_技能卡-守护者"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "支援卡", "class": "弱点"})),
            "出血_弱点支援卡"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "场景卡", "is_back": true})),
            "出血_场景卡-卡背"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "密谋卡", "mirror": true})),
            "出血_密谋卡-镜像"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "地点卡", "subtitle": "副"})),
            "出血_地点卡-已揭示-副标题"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "地点卡", "location_type": "未揭示"})),
            "出血_地点卡-未揭示"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "调查员卡", "class": "潜修者"})),
            "出血_调查员卡-潜修者-底图"
        );
        assert_eq!(
            bleed_ui_name(&json!({"type": "调查员卡背", "class": "生存者"})),
            "出血_调查员卡-生存者-卡背"
        );
    }
}
