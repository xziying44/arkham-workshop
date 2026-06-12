//! create_story_card 对等：故事卡版式。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle, VictoryValue};
use crate::rich_text::ColorSpec;

/// JSON victory 字段 → VictoryValue（None 表示不画）
pub fn victory_from_json(v: Option<&Value>) -> Option<VictoryValue> {
    match v {
        Some(Value::Number(n)) => n.as_i64().map(VictoryValue::Int),
        Some(Value::String(s)) => Some(VictoryValue::Str(s.clone())),
        _ => None,
    }
}

pub fn create_story_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    if data.get("type").and_then(|v| v.as_str()) != Some("故事卡") {
        bail!("卡牌类型错误");
    }

    let mut card = Card::new(739, 1049, "故事卡", "default", true);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
        if let Some(frame) = ctx.image_manager.get_image("故事卡").cloned() {
            card.paste_image(&frame, &[0, 0], "contain", &[], 0);
        }
    }

    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (643, 92, 42), (643, 99, 42));
        }
    }

    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (328, 90),
        name,
        "标题字体",
        48,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle { max_length: Some(500), ..TextStyle::default() },
    )?;
    let type_text = ctx.font_manager.get_font_text("剧情");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (370, 1012),
        &type_text,
        "卡牌类型字体",
        30,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle::default(),
    )?;

    let body = common::tidy_body_flavor(
        data.get("body").and_then(|v| v.as_str()).unwrap_or(""),
        data.get("flavor").and_then(|v| v.as_str()).unwrap_or(""),
        1,
        "left",
        true,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager,
        ctx.image_manager,
        &body,
        &[(50.0, 207.0), (685.0, 207.0), (685.0, 960.0), (50.0, 960.0)],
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
            (386, 970),
            &victory,
            "加粗字体",
            28,
            ColorSpec::Rgb([0, 0, 0]),
        )?;
    }

    Ok(card)
}
