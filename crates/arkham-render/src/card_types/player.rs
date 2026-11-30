//! create_player_cards 对等：技能/事件/支援卡版式。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::story::victory_from_json;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::json::py_truthy;
use crate::rich_text::ColorSpec;

pub fn create_player_cards(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    let card_type = data.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if !matches!(card_type, "技能卡" | "支援卡" | "事件卡") {
        bail!("卡牌类型错误");
    }
    let mut card_class = data
        .get("class")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if !matches!(
        card_class.as_str(),
        "守护者" | "探求者" | "流浪者" | "潜修者" | "生存者" | "中立" | "多职阶" | "神话"
    ) {
        bail!("职业类型错误");
    }
    if card_class == "神话" {
        card_class = "中立".to_string();
    }
    if card_type == "技能卡" && card_class == "多职阶" {
        bail!("技能卡暂时不支持多职阶");
    }

    // 基础结构
    let mut card = match card_type {
        "技能卡" => Card::new(739, 1049, card_type, &card_class, false),
        "事件卡" => Card::new(739, 1046, card_type, &card_class, false),
        _ => Card::new(739, 1049, card_type, &card_class, false),
    };
    let dp = common::open_picture(data, picture.as_ref())?;
    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }
    // 框架与类型角标
    let frame_name = if card_type == "支援卡" {
        let mut name = format!("{card_type}-{card_class}");
        if !data.get("subtitle").and_then(|v| v.as_str()).unwrap_or("").is_empty() {
            name.push_str("-副标题");
        }
        name
    } else {
        format!(
            "{card_type}-{card_class}{}",
            common::art_version_suffix(data)
        )
    };
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        // transparent_encounter 的透明洞列表（语料不触发）
        let transparency: Vec<(i64, i64, i64)> = if ctx.transparent_encounter {
            match card_type {
                "支援卡" => vec![(690, 50, 46)],
                _ => vec![],
            }
        } else {
            vec![]
        };
        card.paste_image(&frame, &[0, 0], "contain", &transparency, 0);
    }
    let type_label = ctx.font_manager.get_font_text(match card_type {
        "技能卡" => "技能",
        "事件卡" => "事件",
        _ => "支援",
    });
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (73, 134),
        &type_label,
        "卡牌类型字体",
        22,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle::default(),
    )?;

    // 内容
    if let Some(Value::Array(icons)) = data.get("submit_icon") {
        for icon in icons.clone() {
            if let Some(name) = icon.as_str() {
                card.add_submit_icon(ctx.image_manager, name);
            }
        }
    }
    let level = data.get("level").and_then(|v| v.as_i64()).unwrap_or(-1);
    card.set_card_level(ctx.image_manager, Some(level));

    let traits = common::integrate_traits_text(
        ctx.font_manager,
        data.get("traits").and_then(|v| v.as_array()),
    );
    let body = common::tidy_body_flavor(
        data.get("body").and_then(|v| v.as_str()).unwrap_or(""),
        data.get("flavor").and_then(|v| v.as_str()).unwrap_or(""),
        0,
        "center",
        false,
        common::get_flavor_padding(data),
    );

    match card_type {
        "技能卡" => setup_skill_content(ctx, &mut card, data, &traits, &body)?,
        "事件卡" => setup_event_content(ctx, &mut card, data, &traits, &body)?,
        _ => setup_support_content(ctx, &mut card, data, &traits, &body)?,
    }

    // 多职阶子职业图标
    if card_class == "多职阶" {
        if let Some(Value::Array(subclass)) = data.get("subclass") {
            let subclass: Vec<String> = subclass
                .iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            card.set_subclass_icon(ctx.image_manager, &subclass);
        }
    }

    Ok(card)
}

/// victory 字段存在且非 null（决定文本框形状）
fn has_victory(data: &Value) -> bool {
    data.get("victory").map(|v| !v.is_null()).unwrap_or(false)
}

fn setup_skill_content(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    traits: &str,
    body: &str,
) -> Result<()> {
    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("");
    let is_legacy = common::art_version_suffix(data) == "-1.0";
    // 1.0 保留旧版内缩文本框；2.0 羊皮纸左侧贴边，各职阶统一 left=22
    card.draw_left_text(
        ctx.font_manager,
        ctx.image_manager,
        (140, 30),
        name,
        "标题字体",
        48,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(if is_legacy { 580 } else { 480 }), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (368, 707),
        traits,
        "特性字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(580), ..TextStyle::default() },
    )?;
    let vertices: Vec<(f64, f64)> = if has_victory(data) {
        if is_legacy {
            vec![
                (75.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
                (682.0, 970.0), (77.0, 970.0), (91.0, 920.0), (96.0, 844.0),
            ]
        } else {
            vec![
                (22.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
                (682.0, 970.0), (22.0, 970.0), (22.0, 920.0), (22.0, 844.0),
            ]
        }
    } else if is_legacy {
        vec![
            (75.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
            (679.0, 995.0), (74.0, 995.0), (91.0, 920.0), (96.0, 844.0),
        ]
    } else {
        vec![
            (22.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
            (679.0, 995.0), (22.0, 995.0), (22.0, 920.0), (22.0, 844.0),
        ]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager,
        ctx.image_manager,
        body,
        &vertices,
        "正文字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        15,
        boundary_offset.as_ref(),
        100,
        None,
    )?;
    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager,
            ctx.image_manager,
            (378, 973),
            &victory,
            "加粗字体",
            28,
            ColorSpec::Rgb([0, 0, 0]),
        )?;
    }
    Ok(())
}

fn setup_event_content(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    traits: &str,
    body: &str,
) -> Result<()> {
    let class = data.get("class").and_then(|v| v.as_str()).unwrap_or("");
    let offset = match class {
        "潜修者" | "中立" => -3,
        "守护者" | "生存者" => -1,
        _ => 0,
    };
    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (370, 621 + offset),
        name,
        "标题字体",
        48,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(600), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (368, 675),
        traits,
        "特性字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(620), ..TextStyle::default() },
    )?;
    let vertices: Vec<(f64, f64)> = if has_victory(data) {
        vec![
            (45.0, 690.0), (694.0, 690.0), (706.0, 757.0), (704.0, 817.0), (680.0, 887.0),
            (670.0, 960.0), (77.0, 960.0), (61.0, 907.0), (31.0, 793.0),
        ]
    } else {
        vec![
            (45.0, 690.0), (694.0, 690.0), (706.0, 757.0), (704.0, 817.0), (680.0, 887.0),
            (670.0, 952.0), (598.0, 992.0), (135.0, 992.0), (77.0, 949.0), (61.0, 907.0),
            (31.0, 793.0),
        ]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager,
        ctx.image_manager,
        body,
        &vertices,
        "正文字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        18,
        boundary_offset.as_ref(),
        100,
        None,
    )?;
    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }
    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager,
            ctx.image_manager,
            (378, 960),
            &victory,
            "加粗字体",
            28,
            ColorSpec::Rgb([0, 0, 0]),
        )?;
    }
    Ok(())
}

fn setup_support_content(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    traits: &str,
    body: &str,
) -> Result<()> {
    let subclass_len = data
        .get("subclass")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let (name_offset, max_length) = match subclass_len {
        3 => (-80, 340),
        2 => (-40, 420),
        _ => (0, 500),
    };
    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (375 + name_offset, 46),
        name,
        "标题字体",
        48,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(max_length), ..TextStyle::default() },
    )?;
    let subtitle = data.get("subtitle").and_then(|v| v.as_str()).unwrap_or("");
    if !subtitle.is_empty() {
        card.draw_centered_text(
            ctx.font_manager,
            ctx.image_manager,
            (378, 98),
            subtitle,
            "副标题字体",
            31,
            ColorSpec::Rgb([0, 0, 0]),
            &TextStyle { max_length: Some(340), ..TextStyle::default() },
        )?;
    }
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (375, 642),
        traits,
        "特性字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(700), ..TextStyle::default() },
    )?;
    let lang_is_zh = matches!(
        ctx.font_manager.lang.as_deref(),
        Some("zh") | Some("zh-CHT")
    );
    let flavor_truthy = data.get("flavor").map(py_truthy).unwrap_or(false);
    let vertices: Vec<(f64, f64)> = if flavor_truthy || !lang_is_zh {
        vec![(19.0, 658.0), (718.0, 658.0), (718.0, 920.0), (19.0, 920.0)]
    } else {
        vec![
            (19.0, 658.0), (718.0, 658.0), (718.0, 908.0), (290.0, 908.0), (73.0, 950.0),
            (19.0, 950.0),
        ]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager,
        ctx.image_manager,
        body,
        &vertices,
        "正文字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        15,
        boundary_offset.as_ref(),
        100,
        None,
    )?;
    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }
    if let Some(slots) = data.get("slots").and_then(|v| v.as_str()) {
        card.add_slots(ctx.image_manager, slots);
    }
    if let Some(slots2) = data.get("slots2").and_then(|v| v.as_str()) {
        card.add_slots(ctx.image_manager, slots2);
    }
    let health = data.get("health").and_then(|v| v.as_i64()).unwrap_or(-1);
    let horror = data.get("horror").and_then(|v| v.as_i64()).unwrap_or(-1);
    if health != -1 || horror != -1 {
        card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;
    }
    if data.get("victory").map(|v| !v.is_null()).unwrap_or(false) {
        let slots_truthy = data.get("slots").map(py_truthy).unwrap_or(false);
        let pos = if !slots_truthy { (675, 933) } else { (379, 885) };
        if let Some(victory) = victory_from_json(data.get("victory")) {
            card.draw_victory_points(
                ctx.font_manager,
                ctx.image_manager,
                pos,
                &victory,
                "加粗字体",
                28,
                ColorSpec::Rgb([0, 0, 0]),
            )?;
        }
    }
    Ok(())
}
