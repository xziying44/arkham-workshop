//! 调查员卡：create_investigators_card / create_investigators_card_back 对等。

use anyhow::{bail, Result};
use serde_json::{Map, Value};

use super::common;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::json::py_truthy;
use crate::rich_text::ColorSpec;

const CLASSES: [&str; 6] = ["守护者", "探求者", "流浪者", "潜修者", "生存者", "中立"];

fn s<'a>(data: &'a Value, k: &str) -> &'a str {
    data.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

fn check_common(data: &Value) -> Result<String> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    let class = data.get("class").and_then(|v| v.as_str()).unwrap_or("");
    if !CLASSES.contains(&class) {
        bail!("职业类型错误");
    }
    Ok(class.to_string())
}

/// 调查员卡正面
pub fn create_investigators_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    let class = check_common(data)?;
    let card_type = s(data, "type").to_string();

    let mut card = Card::new(1049, 739, "调查员卡", &class, false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if let Some(img) = ctx
        .image_manager
        .get_image(&format!("{card_type}-{class}-底图"))
        .cloned()
    {
        card.paste_image(&img, &[0, 0], "contain", &[], 0);
    }

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let parallel = data.get("subtype").and_then(|v| v.as_str()) == Some("平行");
    let title_color = if parallel {
        ColorSpec::Rgb([255, 255, 255])
    } else {
        ColorSpec::Rgb([0, 0, 0])
    };
    let ui_name = if parallel {
        format!("{card_type}-{class}-平行")
    } else {
        format!("{card_type}-{class}-UI")
    };
    if let Some(img) = ctx.image_manager.get_image(&ui_name).cloned() {
        card.paste_image(&img, &[0, 0], "contain", &[], 0);
    }

    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (320, 36), s(data, "name"),
        "标题字体", 48, title_color.clone(),
        &TextStyle { max_length: Some(460), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (320, 88), s(data, "subtitle"),
        "副标题字体", 32, title_color.clone(),
        &TextStyle { max_length: Some(340), ..TextStyle::default() },
    )?;

    // 写四维
    if let Some(attrs) = data.get("attribute").and_then(|v| v.as_array()) {
        for (i, attr) in attrs.iter().enumerate() {
            let text = match attr {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            card.draw_centered_text(
                ctx.font_manager, ctx.image_manager,
                (600 + 120 * i as i64, 57), &text,
                "Bolton", 48, title_color.clone(), &TextStyle::default(),
            )?;
        }
    }

    let traits = common::integrate_traits_text(
        ctx.font_manager,
        data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (810, 160), &traits,
        "特性字体", 32, ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(400), ..TextStyle::default() },
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body,
        &[(596.0, 178.0), (1016.0, 178.0), (1016.0, 600.0), (596.0, 600.0)],
        "正文字体", 32, ColorSpec::Rgb([0, 0, 0]), 10, boundary_offset.as_ref(), 100, None,
    )?;

    let health = data.get("health").and_then(|v| v.as_i64()).unwrap_or(0);
    let horror = data.get("horror").and_then(|v| v.as_i64()).unwrap_or(0);
    card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;

    Ok(card)
}

/// 调查员卡背面
pub fn create_investigators_card_back(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    let class = check_common(data)?;

    // card_back 缺省构造（other 取 body）
    let default_back: Map<String, Value>;
    let card_back: &Map<String, Value> = match data.get("card_back").and_then(|v| v.as_object()) {
        Some(m) => m,
        None => {
            let mut m = Map::new();
            m.insert("size".into(), Value::from(30));
            m.insert("option".into(), Value::Array(vec![]));
            m.insert("requirement".into(), Value::String(String::new()));
            m.insert("other".into(), Value::String(s(data, "body").to_string()));
            m.insert("story".into(), Value::String(String::new()));
            default_back = m;
            &default_back
        }
    };
    let mut card_back = card_back.clone();

    let mut card = Card::new(1049, 739, "调查员卡", &class, true);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let parallel = data.get("subtype").and_then(|v| v.as_str()) == Some("平行");
    let title_color = if parallel {
        ColorSpec::Rgb([255, 255, 255])
    } else {
        ColorSpec::Rgb([0, 0, 0])
    };
    let mut ui_name = format!("调查员卡-{class}");
    if parallel {
        ui_name.push_str("-平行");
    }
    ui_name.push_str("-卡背");
    if let Some(img) = ctx.image_manager.get_image(&ui_name).cloned() {
        card.paste_image(&img, &[0, 0], "contain", &[], 0);
    }

    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (750, 32), s(data, "name"),
        "标题字体", 48, title_color.clone(),
        &TextStyle { max_length: Some(520), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (750, 86), s(data, "subtitle"),
        "副标题字体", 32, title_color,
        &TextStyle { max_length: Some(340), ..TextStyle::default() },
    )?;

    // body 非空覆盖 other
    let body = s(data, "body");
    if !body.is_empty() {
        card_back.insert("other".into(), Value::String(body.to_string()));
    }

    // 构建卡背文本（与旧栈 create_investigators_card_back 内联版一致：
    // requirement 行结尾无句号，区别于 build_investigators_card_back_test）
    let t = |fm: &crate::resources::FontManager, key: &str| fm.get_font_text(key);
    let mut test_text = String::new();
    if let Some(size) = card_back.get("size") {
        let positive = size
            .as_f64()
            .map(|f| f > 0.0)
            .ok_or_else(|| anyhow::anyhow!("card_back.size 非数字类型"))?;
        if positive {
            test_text.push_str(&format!(
                "【{}】{}{}{}\n",
                t(ctx.font_manager, "牌库卡牌张数"),
                t(ctx.font_manager, "："),
                size,
                t(ctx.font_manager, "。"),
            ));
        }
    }
    if let Some(option) = card_back.get("option").filter(|v| py_truthy(v)) {
        let option_text = match option {
            Value::Array(items) => {
                let mut parts = Vec::with_capacity(items.len());
                for item in items {
                    let Some(text) = item.as_str() else {
                        bail!("card_back.option 含非字符串项");
                    };
                    parts.push(text);
                }
                parts.join("，") + "。"
            }
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        test_text.push_str(&format!(
            "【{}】{}{}\n",
            t(ctx.font_manager, "牌库构筑选项"),
            t(ctx.font_manager, "："),
            option_text,
        ));
    }
    match card_back.get("requirement") {
        None => {}
        Some(Value::String(req)) if req.is_empty() => {}
        Some(Value::String(req)) => {
            test_text.push_str(&format!(
                "【{}】({}){}{}\n",
                t(ctx.font_manager, "牌库构筑需求"),
                t(ctx.font_manager, "不计入卡牌张数"),
                t(ctx.font_manager, "："),
                req,
            ));
        }
        Some(_) => bail!("card_back.requirement 非字符串类型"),
    }
    match card_back.get("other") {
        None => {}
        Some(Value::String(other)) if other.is_empty() => {}
        Some(Value::String(other)) => {
            test_text.push_str(other);
            test_text.push('\n');
        }
        Some(_) => bail!("card_back.other 非字符串类型"),
    }
    match card_back.get("story") {
        None => {}
        Some(Value::String(story)) if story.is_empty() => {}
        Some(Value::String(story)) => {
            test_text = common::tidy_body_flavor(
                &test_text, story, 0, "left", false,
                common::get_flavor_padding(data),
            );
        }
        Some(_) => bail!("card_back.story 非字符串类型"),
    }

    // 各职业文本区域
    let vertices: Vec<(f64, f64)> = match class.as_str() {
        "守护者" => vec![(385.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                          (36.0, 470.0), (220.0, 470.0), (220.0, 430.0), (366.0, 430.0)],
        "探求者" => vec![(385.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                          (36.0, 470.0), (340.0, 470.0)],
        "生存者" => vec![(385.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                          (36.0, 520.0), (114.0, 464.0), (340.0, 464.0)],
        "流浪者" => vec![(385.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                          (36.0, 450.0), (350.0, 450.0)],
        "中立" => vec![(420.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                        (36.0, 410.0), (380.0, 410.0)],
        // 潜修者（与旧栈 vertices_map 缺省取值一致）
        _ => vec![(385.0, 141.0), (1011.0, 141.0), (1011.0, 700.0), (36.0, 700.0),
                  (36.0, 470.0), (170.0, 470.0), (182.0, 430.0), (358.0, 430.0)],
    };

    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &test_text, &vertices,
        "正文字体", 32, ColorSpec::Rgb([0, 0, 0]), 15, boundary_offset.as_ref(), 100, None,
    )?;

    Ok(card)
}
