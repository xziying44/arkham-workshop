//! 遭遇卡三型：create_enemy_card / create_treachery_card / create_location_card 对等。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::story::victory_from_json;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::json::py_truthy;
use crate::rich_text::ColorSpec;

const BLACK: ColorSpec = ColorSpec::Rgb([0, 0, 0]);

fn check_msg(data: &Value) -> Result<()> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    Ok(())
}

fn s<'a>(data: &'a Value, k: &str) -> &'a str {
    data.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

/// 敌人卡
pub fn create_enemy_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let mut card = Card::new(739, 1049, "敌人卡", "default", false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
        let mut ui_name = s(data, "type").to_string();
        if !s(data, "subtitle").is_empty() {
            ui_name.push_str("-副标题");
        }
        if s(data, "encounter_group").is_empty() {
            ui_name.push_str("-无遭遇");
        }
        if let Some(frame) = ctx.image_manager.get_image(&ui_name).cloned() {
            // 旧实现此处未传 resize_mode（默认 stretch，2 元坐标=原尺寸直贴）
            card.paste_image(&frame, &[0, 0], "stretch", &[], 0);
        }
    }
    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (370, 570, 32), (370, 570, 32));
        }
    }

    let type_label = ctx.font_manager.get_font_text("敌人");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (364, 617), &type_label,
        "卡牌类型字体", 24, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 28), s(data, "name"),
        "标题字体", 48, BLACK, &TextStyle::default(),
    )?;
    if !s(data, "subtitle").is_empty() {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (370, 78), s(data, "subtitle"),
            "副标题字体", 32, BLACK, &TextStyle::default(),
        )?;
    }
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 212), &traits,
        "特性字体", 32, BLACK, &TextStyle::default(),
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    if data.get("victory").map(|v| !v.is_null()).unwrap_or(false) {
        if let Some(victory) = victory_from_json(data.get("victory")) {
            card.draw_victory_points(
                ctx.font_manager, ctx.image_manager, (380, 512), &victory,
                "加粗字体", 28, BLACK,
            )?;
        }
        card.draw_text(
            ctx.font_manager, ctx.image_manager, &body,
            &[(90.0, 234.0), (645.0, 234.0), (716.0, 270.0), (716.0, 458.0),
              (538.0, 510.0), (190.0, 510.0), (20.0, 458.0), (20.0, 270.0)],
            "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
        )?;
    } else {
        card.draw_text(
            ctx.font_manager, ctx.image_manager, &body,
            &[(90.0, 234.0), (645.0, 234.0), (716.0, 270.0), (716.0, 458.0),
              (538.0, 540.0), (190.0, 540.0), (20.0, 458.0), (20.0, 270.0)],
            "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
        )?;
    }

    let health = data.get("enemy_damage").and_then(|v| v.as_i64()).unwrap_or(0);
    let horror = data.get("enemy_damage_horror").and_then(|v| v.as_i64()).unwrap_or(0);
    if health > 0 || horror > 0 {
        card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;
    }
    draw_enemy_numbers(ctx, &mut card, data)?;
    Ok(card)
}

/// 敌人数值三连（敌人卡与弱点敌人卡共用：(370,132)/(232,136)/(508,136)）
pub fn draw_enemy_numbers(ctx: &mut CreatorCtx, card: &mut Card, data: &Value) -> Result<()> {
    let default_fill = ColorSpec::Str("#f8f1e4".into());
    let default_stroke = ColorSpec::Str("#060001".into());
    card.set_number_value(
        ctx.font_manager, (370, 132), s(data, "enemy_health"), 52,
        &default_fill, &default_stroke,
    )?;
    card.set_number_value(
        ctx.font_manager, (232, 136), s(data, "attack"), 44,
        &default_fill, &default_stroke,
    )?;
    card.set_number_value(
        ctx.font_manager, (508, 136), s(data, "evade"), 44,
        &default_fill, &default_stroke,
    )?;
    Ok(())
}

/// 诡计卡
pub fn create_treachery_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let mut card = Card::new(739, 1049, "诡计卡", "default", false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
        let frame_name = s(data, "type").to_string();
        if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
            card.paste_image(&frame, &[0, 0], "contain", &[], 0);
        }
    }
    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (370, 534, 32), (370, 534, 32));
        }
    }

    let type_label = ctx.font_manager.get_font_text("诡计");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 576), &type_label,
        "卡牌类型字体", 24, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 628), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(600), ..TextStyle::default() },
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 686), &traits,
        "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(620), ..TextStyle::default() },
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body,
        &[(38.0, 700.0), (704.0, 700.0), (704.0, 984.0),
          (523.0, 1010.0), (216.0, 1010.0), (38.0, 984.0)],
        "正文字体", 32, BLACK, 18, boundary_offset.as_ref(), 100, None,
    )?;

    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (378, 980), &victory,
            "加粗字体", 28, BLACK,
        )?;
    }
    Ok(card)
}

/// 地点卡
pub fn create_location_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let mut card = Card::new(739, 1049, "地点卡", "default", false);
    let dp = common::open_picture(data, picture.as_ref())?;
    let is_enemy = data.get("enemy_health").map(py_truthy).unwrap_or(false);

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());

        let location_type = match s(data, "location_type") {
            t @ ("未揭示" | "已揭示") => t,
            _ => "已揭示",
        };
        let has_subtitle = !s(data, "subtitle").is_empty();
        let is_virtual = data.get("virtual").cloned().unwrap_or(Value::Bool(false));
        let is_no_encounter = s(data, "encounter_group").is_empty();

        let mut parts: Vec<&str> = vec![s(data, "type"), location_type];
        if is_enemy {
            parts.push("敌人");
            if has_subtitle {
                parts.push("副标题");
            }
        } else {
            if has_subtitle {
                parts.push("副标题");
            }
            if is_virtual.as_str() == Some("半") {
                parts.push("半");
                parts.push("虚拟");
            } else if py_truthy(&is_virtual) {
                parts.push("虚拟");
            }
        }
        if is_no_encounter {
            parts.push("无遭遇");
        }
        let image_name = parts.join("-");
        if let Some(frame) = ctx.image_manager.get_image(&image_name).cloned() {
            card.paste_image(&frame, &[0, 0], "contain", &[], 0);
        }
    }
    if ctx.transparent_encounter {
        if let Some(dp) = dp.as_ref() {
            card.copy_circle_to_image(&dp.pixels, (370, 518, 30), (370, 518, 30));
        }
    }

    let type_label = ctx.font_manager.get_font_text("地点");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 562), &type_label,
        "卡牌类型字体", 26, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 30), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(540), ..TextStyle::default() },
    )?;
    if !s(data, "subtitle").is_empty() {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (370, 88), s(data, "subtitle"),
            "副标题字体", 32, BLACK,
            &TextStyle { max_length: Some(370), ..TextStyle::default() },
        )?;
    }
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager,
        if !is_enemy { (370, 606) } else { (370, 690) },
        &traits, "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(530), ..TextStyle::default() },
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    let vertices: Vec<(f64, f64)> = if !is_enemy {
        vec![(64.0, 620.0), (670.0, 620.0), (712.0, 675.0), (712.0, 900.0),
             (15.0, 900.0), (15.0, 675.0)]
    } else {
        vec![(64.0, 700.0), (670.0, 700.0), (712.0, 750.0), (712.0, 900.0),
             (15.0, 900.0), (15.0, 750.0)]
    };
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, BLACK, 18, boundary_offset.as_ref(), 100, None,
    )?;

    // 隐藏值与线索值（旧实现此处直接索引 location_type，缺失即崩溃）
    let Some(location_type_raw) = data.get("location_type").and_then(|v| v.as_str()) else {
        bail!("地点卡缺少 location_type 字段");
    };
    if location_type_raw == "已揭示" {
        card.set_number_value(
            ctx.font_manager, (62, 557), s(data, "shroud"), 52,
            &ColorSpec::Str("#f8f1e4".into()), &ColorSpec::Str("#060001".into()),
        )?;
        card.set_number_value(
            ctx.font_manager, (675, 557), s(data, "clues"), 52,
            &ColorSpec::Rgb([0, 0, 0]), &ColorSpec::Rgb([255, 255, 255]),
        )?;
    }

    if is_enemy {
        let health = data.get("enemy_damage").and_then(|v| v.as_i64()).unwrap_or(0);
        let horror = data
            .get("enemy_damage_horror")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        if health > 0 || horror > 0 {
            card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;
        }
        // 地点敌人数值：y 全部 +480（132+480 / 132+480 / 132+480；攻击躲避同 132 基准）
        let default_fill = ColorSpec::Str("#f8f1e4".into());
        let default_stroke = ColorSpec::Str("#060001".into());
        card.set_number_value(
            ctx.font_manager, (370, 132 + 480), s(data, "enemy_health"), 52,
            &default_fill, &default_stroke,
        )?;
        card.set_number_value(
            ctx.font_manager, (232, 132 + 480), s(data, "attack"), 44,
            &default_fill, &default_stroke,
        )?;
        card.set_number_value(
            ctx.font_manager, (508, 132 + 480), s(data, "evade"), 44,
            &default_fill, &default_stroke,
        )?;
    }

    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (675, 907), &victory,
            "加粗字体", 28, BLACK,
        )?;
    }

    if !s(data, "location_icon").is_empty() {
        card.set_location_icon(ctx.image_manager, 0, s(data, "location_icon"));
    }
    if let Some(Value::Array(links)) = data.get("location_link") {
        for (i, link) in links.clone().iter().enumerate() {
            if let Some(icon) = link.as_str() {
                card.set_location_icon(ctx.image_manager, i as i64 + 1, icon);
            }
        }
    }
    Ok(card)
}
