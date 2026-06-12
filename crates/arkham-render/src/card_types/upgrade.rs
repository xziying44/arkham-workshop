//! 升级卡（定制卡）：create_upgrade_card 对等。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::rich_text::ColorSpec;

pub fn create_upgrade_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    _picture: Option<Picture>,
) -> Result<Card> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }

    let mut card = Card::new(739, 1049, "升级卡", "default", false);

    // 贴牌框
    if let Some(frame) = ctx.image_manager.get_image("升级卡").cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }

    // 写标题
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (370, 94),
        data.get("name").and_then(|v| v.as_str()).unwrap_or(""),
        "标题字体",
        52,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle::default(),
    )?;

    // 写正文（不整合 flavor）
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager,
        ctx.image_manager,
        data.get("body").and_then(|v| v.as_str()).unwrap_or(""),
        &[(38.0, 186.0), (700.0, 186.0), (700.0, 1009.0), (38.0, 1009.0)],
        "正文字体",
        32,
        ColorSpec::Rgb([0, 0, 0]),
        18,
        boundary_offset.as_ref(),
        100,
        None,
    )?;

    // 写卡牌类型
    let font_size = if ctx.font_manager.lang.as_deref() == Some("pl") { 19 } else { 22 };
    let type_text = ctx.font_manager.get_font_text("升级项");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (368, 1013),
        &type_text,
        "卡牌类型字体",
        font_size,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle::default(),
    )?;

    Ok(card)
}
