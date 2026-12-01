//! create_card.py 顶部共用 helper（开图/贴底图/正文整理/边界偏移）。

use anyhow::{bail, Result};
use serde_json::{Map, Value};

use super::Picture;
use crate::card::Card;
use crate::compose;
use crate::json::py_truthy;
use crate::resources::{FontManager, PilImage};

/// 官网卡图版本后缀：只有显式 2.0 使用新版卡图/版式，其余（含旧存档）使用 1.0。
pub fn art_version_suffix(data: &Value) -> &'static str {
    let is_season2 = match data.get("art_version") {
        Some(Value::String(s)) => s == "2.0",
        Some(Value::Number(n)) => n.as_f64() == Some(2.0),
        _ => false,
    };
    if is_season2 { "" } else { "-1.0" }
}

/// _open_picture 对等：路径或已解码图 → PilImage（失败返回 None，与旧实现吞错一致）
pub fn open_picture(card_json: &Value, picture: Option<&Picture>) -> Result<Option<PilImage>> {
    let Some(picture) = picture else {
        return Ok(None);
    };
    let image = match picture {
        Picture::Image(img) => img.clone(),
        Picture::Path(path) => match crate::jpeg::open_image_path(std::path::Path::new(path)) {
            Ok(pil) => pil,
            Err(_) => return Ok(None),
        },
    };
    if card_json.get("picture_enhanced").map(py_truthy).unwrap_or(false) {
        // ImageEnhance.Brightness(1.7)：语料不含此字段，避免出近似图，如实拒绝
        bail!("picture_enhanced 增亮尚未移植");
    }
    Ok(Some(image))
}

/// _get_paste_area 对等：各卡型底图粘贴区域
pub fn get_paste_area(card_type: &str, card_data: &Value) -> (i64, i64, i64, i64) {
    if card_data.get("special_type").and_then(|v| v.as_i64()) == Some(1) {
        return (0, 0, 739, 1049);
    }
    match card_type {
        "地点卡" => (0, 80, 739, 562),
        "敌人卡" => (0, 456, 739, 593),
        "诡计卡" => (0, 0, 739, 605),
        "技能卡" => (0, 88, 739, 600),
        "事件卡" => (0, 0, 739, 589),
        "支援卡" => (0, 80, 739, 540),
        "故事卡" => (0, 0, 739, 1049),
        "行动卡" => (0, 0, 747, 1043),
        "冒险参考卡" => (0, 0, 739, 1049),
        "调查员卡" => (0, 75, 579, 664),
        "调查员卡背" => (0, 0, 373, 405),
        "场景卡-大画" | "密谋卡-大画" => (0, 0, 1049, 739),
        "场景卡" => (1049 - 626, 0, 626, 739),
        "密谋卡" => (0, 0, 626, 739),
        _ => (0, 0, 739, 1049),
    }
}

/// _paste_background_image 对等：统一贴底图（覆盖/自定义变换/部分覆盖三模式）
pub fn paste_background_image(
    card: &mut Card,
    image_mode: i64,
    card_data: &Value,
    dp: Option<&PilImage>,
) {
    let Some(dp) = dp else { return };
    let card_type = card_data.get("type").and_then(|v| v.as_str()).unwrap_or("");

    let mut image_mode = image_mode;
    let empty = Map::new();
    let picture_layout = card_data
        .get("picture_layout")
        .and_then(|v| v.as_object())
        .unwrap_or(&empty);
    if picture_layout
        .get("mode")
        .and_then(|v| v.as_str())
        .unwrap_or("auto")
        == "custom"
    {
        image_mode = 3;
    }
    // 尺寸与卡面几乎一致 → 覆盖模式
    let (dw, dh) = (dp.pixels.width() as i64, dp.pixels.height() as i64);
    if (dw - card.width).abs() < 3 && (dh - card.height).abs() < 3 {
        image_mode = 1;
    }

    if image_mode == 1 {
        let mut dp = dp.clone();
        if matches!(card_type, "调查员卡" | "调查员卡背") && dw < dh {
            dp = rotate90_expand(&dp);
        } else if matches!(
            card_type,
            "场景卡" | "密谋卡" | "场景卡-大画" | "密谋卡-大画"
        ) && dh > dw
        {
            dp = rotate90_expand(&dp);
        }
        card.paste_image(&dp, &[0, 0, card.width, card.height], "cover", &[], 0);
    } else if image_mode == 3 {
        let mut paste_area = get_paste_area(card_type, card_data);
        if card_type == "调查员卡" {
            paste_area = (0, 0, 1049, 739);
        }
        paste_with_layout(card, dp, paste_area, picture_layout);
    } else {
        let (x, y, w, h) = get_paste_area(card_type, card_data);
        card.paste_image(dp, &[x, y, w, h], "cover", &[], 0);
    }
}

/// PIL rotate(90, expand=True) 对等：逆时针 90 度
fn rotate90_expand(img: &PilImage) -> PilImage {
    PilImage {
        mode: img.mode,
        pixels: image::imageops::rotate270(&img.pixels),
    }
}

/// picture_layout JSON → paste_image_with_transform 参数
pub fn paste_with_layout(
    card: &mut Card,
    img: &PilImage,
    region: (i64, i64, i64, i64),
    layout: &Map<String, Value>,
) {
    let scale = layout.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0);
    let crop: Vec<(String, f64)> = layout
        .get("crop")
        .and_then(|v| v.as_object())
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(0.0)))
                .collect()
        })
        .unwrap_or_default();
    let rotation = layout.get("rotation").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let flip_h = layout
        .get("flip_horizontal")
        .map(py_truthy)
        .unwrap_or(false);
    let flip_v = layout.get("flip_vertical").map(py_truthy).unwrap_or(false);
    let offset = layout
        .get("offset")
        .and_then(|v| v.as_object())
        .map(|m| {
            (
                m.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0),
                m.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0),
            )
        })
        .unwrap_or((0.0, 0.0));
    card.paste_image_with_transform(
        img,
        &[region.0, region.1, region.2, region.3],
        scale,
        &crop,
        rotation,
        flip_h,
        flip_v,
        offset,
    );
}

/// _get_flavor_padding 对等
pub fn get_flavor_padding(card_data: &Value) -> i64 {
    let Some(tb) = card_data.get("text_boundary").filter(|v| py_truthy(v)) else {
        return 20;
    };
    let Some(flavor) = tb.get("flavor").filter(|v| py_truthy(v)) else {
        return 20;
    };
    match flavor.get("padding") {
        None => 20,
        Some(Value::Null) => 0,
        Some(v) => v.as_f64().map(|f| f as i64).unwrap_or(20),
    }
}

/// _get_text_boundary_offset 对等：只保留非零边界
pub fn get_text_boundary_offset(
    card_data: &Value,
    boundary_type: &str,
) -> Option<Map<String, Value>> {
    let tb = card_data.get("text_boundary").filter(|v| py_truthy(v))?;
    let boundary = tb.get(boundary_type).filter(|v| py_truthy(v))?;
    let mut result = Map::new();
    for key in ["top", "bottom", "left", "right"] {
        if let Some(v) = boundary.get(key) {
            if !v.is_null() && v.as_f64() != Some(0.0) {
                result.insert(key.to_string(), v.clone());
            }
        }
    }
    if result.is_empty() {
        None
    } else {
        Some(result)
    }
}

/// _tidy_body_flavor 对等：正文与风味整合（处理 <lr> 分段）
pub fn tidy_body_flavor(
    body: &str,
    flavor: &str,
    flavor_type: i64,
    align: &str,
    quote: bool,
    flavor_padding: i64,
) -> String {
    let mut body = body.trim().to_string();
    let mut tag_name = if align == "left" {
        r#"flavor align="left" flex="false" padding="0""#.to_string()
    } else {
        format!(r#"flavor padding="{flavor_padding}""#)
    };
    if quote {
        tag_name.push_str(r#" quote="true""#);
    }
    if !flavor.is_empty() {
        let flavor_trimmed = flavor.trim();
        let flavor_built = if flavor_trimmed.contains("<lr>") {
            let mut parts: Vec<&str> = vec![];
            let mut remaining = flavor_trimmed;
            while let Some(idx) = remaining.find("<lr>") {
                if idx > 0 {
                    parts.push(&remaining[..idx]);
                }
                parts.push("<lr>");
                remaining = &remaining[idx + 4..];
            }
            if !remaining.is_empty() {
                parts.push(remaining);
            }
            let mut result: Vec<String> = vec![];
            for part in parts {
                if part == "<lr>" {
                    result.push("<lr>".to_string());
                } else if !part.trim().is_empty() {
                    result.push(format!("<{tag_name}>{}</flavor>", part.trim()));
                }
            }
            result.concat()
        } else {
            flavor_trimmed
                .split('\n')
                .filter(|line| !line.trim().is_empty())
                .map(|line| format!("<{tag_name}>{}</flavor>", line.trim()))
                .collect::<Vec<_>>()
                .join("\n")
        };
        if flavor_type == 0 {
            body = format!("{body}\n{flavor_built}");
        } else {
            body = format!("{flavor_built}\n{body}");
        }
    }
    body.replace('·', "﹒")
}

/// _integrate_traits_text 对等：特性数组 → 显示文本
pub fn integrate_traits_text(font_manager: &FontManager, traits: Option<&Vec<Value>>) -> String {
    let Some(traits) = traits else {
        return String::new();
    };
    let lang_is_zh = matches!(font_manager.lang.as_deref(), Some("zh") | Some("zh-CHT"));
    let delimiter = if lang_is_zh { "，" } else { ". " };
    let mut result = traits
        .iter()
        .map(|t| font_manager.get_font_text(t.as_str().unwrap_or("")))
        .collect::<Vec<_>>()
        .join(delimiter);
    if !lang_is_zh && !result.is_empty() {
        result.push('.');
    }
    result
}

/// center_crop_if_larger（pipeline 同款，供卡型函数复用）
pub fn crop_rect(img: &PilImage, rect: (f64, f64, f64, f64)) -> PilImage {
    PilImage {
        mode: img.mode,
        pixels: compose::crop_py(&img.pixels, rect),
    }
}
