//! 场景/密谋卡：create_act_card / create_act_back_card / create_large_picture 对等。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::story::victory_from_json;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::json::py_truthy;
use crate::rich_text::ColorSpec;

const BLACK: ColorSpec = ColorSpec::Rgb([0, 0, 0]);

fn s<'a>(data: &'a Value, k: &str) -> &'a str {
    data.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

fn check_msg(data: &Value) -> Result<()> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    Ok(())
}

/// threshold 字段：字符串原样；null/缺失不画；数字对应旧栈 TypeError，如实报错
fn threshold_text(data: &Value) -> Result<Option<String>> {
    match data.get("threshold") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(String::new())),
        Some(Value::String(t)) => Ok(Some(t.clone())),
        Some(other) => bail!("threshold 字段类型不支持: {other}"),
    }
}

/// 场景/密谋卡正面
pub fn create_act_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    if !matches!(card_type.as_str(), "场景卡" | "密谋卡") {
        bail!("卡牌类型错误");
    }
    let mirror = data.get("mirror").map(py_truthy).unwrap_or(false);

    let mut card = Card::new(1049, 739, &card_type, "default", false);
    card.is_mirror = mirror;
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let frame_name = if mirror {
        format!("{card_type}-镜像")
    } else {
        card_type.clone()
    };
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }

    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            let encounter_list: [((i64, i64, i64), (i64, i64, i64)); 2] =
                if card_type == "场景卡" {
                    [((533, 628, 42), (528, 622, 42)), ((270, 74, 34), (288, 74, 34))]
                } else {
                    [((520, 636, 44), (500, 630, 44)), ((288 + 473, 76, 34), (288 + 473, 76, 34))]
                };
            for (src, tgt) in encounter_list {
                card.copy_circle_to_image(&dp.pixels, src, tgt);
            }
        }
    }

    // 序列号
    let serial = s(data, "serial_number").to_string();
    let (label_key, serial_pos) = if card_type == "场景卡" {
        ("场景", if mirror { (740 + 26, 30) } else { (280, 30) })
    } else {
        ("密谋", if mirror { (280 + 26, 38) } else { (740, 38) })
    };
    let label = ctx.font_manager.get_font_text(label_key);
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, serial_pos,
        &format!("{label}{serial}"), "卡牌类型字体", 28, BLACK, &TextStyle::default(),
    )?;

    // 标题
    let title_x = if mirror {
        if card_type == "场景卡" { 740 + 26 } else { 280 + 26 }
    } else if card_type == "场景卡" {
        280
    } else {
        740
    };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (title_x, 140), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(520), ..TextStyle::default() },
    )?;

    // 正文区多边形
    let vertices: Vec<(f64, f64)> = if mirror {
        let ox = 12.0;
        if card_type == "密谋卡" {
            vec![(10.0 + ox, 185.0), (560.0 + ox, 185.0), (560.0 + ox, 574.0),
                 (470.0 + ox, 574.0), (470.0 + ox, 678.0), (10.0 + ox, 678.0)]
        } else {
            let ox = 2.0;
            vec![(10.0 + 480.0 + ox, 185.0), (560.0 + 480.0 + ox, 185.0),
                 (560.0 + 480.0 + ox, 678.0), (10.0 + 480.0 + 80.0 + ox, 678.0),
                 (10.0 + 480.0 + 80.0 + ox, 574.0), (10.0 + 480.0 + ox, 574.0)]
        }
    } else if card_type == "场景卡" {
        vec![(10.0, 185.0), (560.0, 185.0), (560.0, 574.0),
             (470.0, 574.0), (470.0, 678.0), (10.0, 678.0)]
    } else {
        let ox = -20.0;
        vec![(10.0 + 480.0 + ox, 185.0), (560.0 + 480.0 + ox, 185.0),
             (560.0 + 480.0 + ox, 678.0), (10.0 + 480.0 + 80.0 + ox, 678.0),
             (10.0 + 480.0 + 80.0 + ox, 574.0), (10.0 + 480.0 + ox, 574.0)]
    };

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 1, "left", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;

    // 阈值
    if let Some(threshold) = threshold_text(data)? {
        let threshold_pos = if mirror {
            if card_type == "场景卡" { (498 + 24, 624) } else { (523 + 22, 624) }
        } else if card_type == "场景卡" {
            (523, 626)
        } else {
            (498, 624)
        };
        card.set_number_value(
            ctx.font_manager, threshold_pos, &threshold, 54,
            &ColorSpec::Str("#f8f1e4".into()), &ColorSpec::Str("#060001".into()),
        )?;
    }
    Ok(card)
}

/// 场景/密谋卡背面
pub fn create_act_back_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    if !matches!(card_type.as_str(), "场景卡" | "密谋卡") {
        bail!("卡牌类型错误");
    }
    let mut card = Card::new(1049, 739, &card_type, "default", true);
    let dp = common::open_picture(data, picture.as_ref())?;

    // 旧实现的贴底图条件就是 transparent_encounter（非 transparent_background）
    if ctx.transparent_encounter && dp.is_some() {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    if let Some(frame) = ctx.image_manager.get_image(&format!("{card_type}-卡背")).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }

    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (90, 144, 42), (97, 138, 42));
        }
    }

    // 序列号
    let label_key = if card_type == "场景卡" { "场景" } else { "密谋" };
    let small_words = ctx.font_manager.get_font_text(label_key).to_uppercase();
    let lang = ctx.font_manager.lang.clone().unwrap_or_default();
    let lang_is_zh = matches!(lang.as_str(), "zh" | "zh-CHT");
    let serial = s(data, "serial_number").to_string();
    if !lang_is_zh && card_type != "场景卡" {
        let mut font_size = 21;
        if lang == "pl" {
            font_size -= 4;
        }
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (98, 60), small_words.trim(),
            "卡牌类型字体", font_size, BLACK, &TextStyle::default(),
        )?;
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (98, 78), &serial,
            "卡牌类型字体", font_size, BLACK, &TextStyle::default(),
        )?;
    } else {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (98, 68),
            &format!("{small_words}{serial}"),
            "卡牌类型字体", 28, BLACK, &TextStyle::default(),
        )?;
    }

    // 标题（zh 竖排；非 zh 画到临时卡再旋转）
    if lang_is_zh {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (98, 422), s(data, "name"),
            "标题字体", 48, BLACK,
            &TextStyle { vertical: true, ..TextStyle::default() },
        )?;
    } else {
        let mut title = Card::new(450, 100, "default", "default", false);
        title.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (225, 50), s(data, "name"),
            "标题字体", 48, BLACK, &TextStyle::default(),
        )?;
        // rotate(90, expand=True)：逆时针
        let title_img = crate::resources::PilImage {
            mode: title.image.mode,
            pixels: image::imageops::rotate270(&title.image.pixels),
        };
        card.paste_image(&title_img, &[40, 208], "cover", &[], 0);
    }

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 1, "left", true,
        common::get_flavor_padding(data),
    );
    let off = -8.0;
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body,
        &[(210.0 + off, 67.0), (977.0 + off, 67.0), (977.0 + off, 672.0), (210.0 + off, 672.0)],
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;

    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (590, 680), &victory,
            "加粗字体", 28, BLACK,
        )?;
    }
    Ok(card)
}

/// 场景/密谋大画卡
pub fn create_large_picture(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    if !matches!(card_type.as_str(), "场景卡-大画" | "密谋卡-大画") {
        bail!("卡牌类型错误");
    }
    let mut card = Card::new(1049, 739, &card_type, "default", false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let transparency: Vec<(i64, i64, i64)> = if ctx.transparent_encounter {
        if card_type == "场景卡-大画" {
            vec![(105, 499, 42)]
        } else {
            vec![(105, 459, 42), (953, 447, 52)]
        }
    } else {
        vec![]
    };
    if let Some(frame) = ctx.image_manager.get_image(&card_type).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &transparency, 0);
    }

    let title_y = if card_type == "场景卡-大画" { 510 } else { 461 };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (520, title_y), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(660), ..TextStyle::default() },
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 1, "center", false,
        common::get_flavor_padding(data),
    );
    let text_y = if card_type == "场景卡-大画" { 556.0 } else { 512.0 };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body,
        &[(28.0, text_y), (1016.0, text_y), (1016.0, 686.0), (28.0, 686.0)],
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;

    if card_type == "密谋卡-大画" {
        if let Some(threshold) = threshold_text(data)? {
            card.set_number_value(
                ctx.font_manager, (953, 447), &threshold, 54,
                &ColorSpec::Str("#f8f1e4".into()), &ColorSpec::Str("#060001".into()),
            )?;
        }
    }
    Ok(card)
}
