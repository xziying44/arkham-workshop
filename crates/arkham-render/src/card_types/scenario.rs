//! create_scenario_card 对等：冒险参考卡版式。

use anyhow::{bail, Result};
use serde_json::{Map, Value};

use super::common;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::rich_text::ColorSpec;

pub fn create_scenario_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    if data.get("type").and_then(|v| v.as_str()) != Some("冒险参考卡") {
        bail!("卡牌类型错误");
    }

    let mut card = Card::new(739, 1049, "冒险参考卡", "default", true);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        // 贴底图
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());

        let scenario_type = data.get("scenario_type").and_then(|v| v.as_i64()).unwrap_or(0);
        let frame_name = if scenario_type == 1 {
            "冒险参考卡-资源区"
        } else {
            "冒险参考卡"
        };
        if let Some(frame) = ctx.image_manager.get_image(frame_name).cloned() {
            card.paste_image(&frame, &[0, 0], "contain", &[], 0);
        }
    }

    // 透明遭遇组（语料不走此分支）
    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (368, 144, 34), (368, 147, 34));
        }
    }

    let name = data.get("name").and_then(|v| v.as_str()).unwrap_or("");
    card.draw_centered_text(
        ctx.font_manager,
        ctx.image_manager,
        (369, 210),
        name,
        "标题字体",
        48,
        ColorSpec::Rgb([0, 0, 0]),
        &TextStyle {
            underline: true,
            max_length: Some(600),
            ..TextStyle::default()
        },
    )?;

    if data.get("scenario_type").and_then(|v| v.as_i64()) == Some(2) {
        // 辅助卡：正文模式
        let body = data.get("body").and_then(|v| v.as_str()).unwrap_or("");
        let flavor = data.get("flavor").and_then(|v| v.as_str()).unwrap_or("");
        let body = common::tidy_body_flavor(
            body,
            flavor,
            0,
            "center",
            false,
            common::get_flavor_padding(data),
        );
        let vertices: Vec<(f64, f64)> = if name.is_empty() {
            vec![(56.0, 210.0), (685.0, 210.0), (685.0, 920.0), (56.0, 920.0)]
        } else {
            vec![(56.0, 250.0), (685.0, 250.0), (685.0, 920.0), (56.0, 920.0)]
        };
        let boundary_offset = common::get_text_boundary_offset(data, "body");
        card.draw_text(
            ctx.font_manager,
            ctx.image_manager,
            &body,
            &vertices,
            "正文字体",
            32,
            ColorSpec::Rgb([0, 0, 0]),
            15,
            boundary_offset.as_ref(),
            100,
            None,
        )?;
    } else {
        // 写副标题
        let subtitle = data.get("subtitle").and_then(|v| v.as_str()).unwrap_or("");
        if !subtitle.is_empty() {
            let lang_is_zh = matches!(
                ctx.font_manager.lang.as_deref(),
                Some("zh") | Some("zh-CHT")
            );
            card.draw_centered_text(
                ctx.font_manager,
                ctx.image_manager,
                (369, 265),
                subtitle,
                "副标题字体",
                if lang_is_zh { 26 } else { 30 },
                ColorSpec::Rgb([0, 0, 0]),
                &TextStyle {
                    max_length: Some(600),
                    ..TextStyle::default()
                },
            )?;
        }
        // 画正文（混沌标记区）
        let empty = Map::new();
        let scenario_card = data
            .get("scenario_card")
            .and_then(|v| v.as_object())
            .unwrap_or(&empty);
        let resource_name = scenario_card
            .get("resource_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        card.draw_scenario_card(
            ctx.font_manager,
            ctx.image_manager,
            scenario_card,
            &resource_name,
        )?;
    }

    Ok(card)
}
