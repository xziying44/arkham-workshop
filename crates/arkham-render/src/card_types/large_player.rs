//! 大画玩家卡三型：create_skill_large_card / create_event_large_card /
//! create_asset_large_card 对等（无语料卡型，按旧栈逐行照抄）。

use anyhow::{bail, Result};
use serde_json::{json, Value};

use super::common;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::rich_text::ColorSpec;

const WHITE: ColorSpec = ColorSpec::Rgb([255, 255, 255]);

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

fn shadow_effects() -> Option<Vec<Value>> {
    Some(vec![json!({
        "type": "shadow", "size": 8, "spread": 16, "opacity": 100, "color": [3, 0, 0]
    })])
}

fn draw_submit_icons(ctx: &mut CreatorCtx, card: &mut Card, data: &Value) {
    if let Some(icons) = data.get("submit_icon").and_then(|v| v.as_array()).cloned() {
        for icon in icons {
            if let Some(name) = icon.as_str() {
                card.add_submit_icon(ctx.image_manager, name);
            }
        }
    }
}

/// 大画技能卡
pub fn create_skill_large_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    let card_class = s(data, "class").to_string();

    let mut card = Card::new(739, 1049, &card_type, &card_class, false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    if let Some(frame) = ctx
        .image_manager
        .get_image(&format!("{card_type}-文本框-{card_class}"))
        .cloned()
    {
        card.paste_image(&frame, &[-4, -4], "contain", &[], 0);
    }

    let level = data.get("level").and_then(|v| v.as_i64()).unwrap_or(-1);
    card.set_card_level(ctx.image_manager, Some(level));

    let type_text = ctx.font_manager.get_font_text("技能");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (74, 134), &type_text,
        "卡牌类型字体", 22, WHITE, &TextStyle::default(),
    )?;

    let traits = common::integrate_traits_text(
        ctx.font_manager,
        data.get("traits").and_then(|v| v.as_array()),
    );
    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );

    card.draw_left_text(
        ctx.font_manager, ctx.image_manager, (140, 22), s(data, "name"),
        "标题字体", 48, WHITE,
        &TextStyle { max_length: Some(580), effects: shadow_effects(), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 707), &traits,
        "特性字体", 32, WHITE,
        &TextStyle { max_length: Some(580), effects: shadow_effects(), ..TextStyle::default() },
    )?;

    let has_victory = data.get("victory").map(|v| !v.is_null()).unwrap_or(false);
    let vertices: Vec<(f64, f64)> = if has_victory {
        vec![(75.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
             (682.0, 970.0), (77.0, 970.0), (91.0, 920.0), (96.0, 844.0)]
    } else {
        vec![(75.0, 725.0), (682.0, 725.0), (692.0, 770.0), (704.0, 838.0), (701.0, 914.0),
             (679.0, 995.0), (74.0, 995.0), (91.0, 920.0), (96.0, 844.0)]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, WHITE, 15, boundary_offset.as_ref(), 100, shadow_effects(),
    )?;

    if let Some(victory) = super::story::victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (378, 973), &victory,
            "加粗字体", 28, ColorSpec::Rgb([0, 0, 0]),
        )?;
    }

    draw_submit_icons(ctx, &mut card, data);
    Ok(card)
}

/// 大画事件卡
pub fn create_event_large_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    let card_class = s(data, "class").to_string();

    let mut card = Card::new(739, 1049, &card_type, &card_class, false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    if let Some(frame) = ctx
        .image_manager
        .get_image(&format!("{card_type}-文本框-{card_class}"))
        .cloned()
    {
        card.paste_image(&frame, &[-4, 497 - 4], "contain", &[], 0);
    }

    let level = data.get("level").and_then(|v| v.as_i64()).unwrap_or(-1);
    card.set_card_level(ctx.image_manager, Some(level));

    let type_text = ctx.font_manager.get_font_text("事件");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (78, 134), &type_text,
        "卡牌类型字体", 22, WHITE, &TextStyle::default(),
    )?;

    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }

    let traits = common::integrate_traits_text(
        ctx.font_manager,
        data.get("traits").and_then(|v| v.as_array()),
    );
    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );

    let offset = match card_class.as_str() {
        "潜修者" | "中立" => -3,
        "守护者" | "生存者" => -1,
        _ => 0,
    };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 623 + offset), s(data, "name"),
        "标题字体", 48, WHITE,
        &TextStyle { max_length: Some(600), effects: shadow_effects(), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (368, 675), &traits,
        "特性字体", 32, WHITE,
        &TextStyle { max_length: Some(620), effects: shadow_effects(), ..TextStyle::default() },
    )?;

    let has_victory = data.get("victory").map(|v| !v.is_null()).unwrap_or(false);
    let vertices: Vec<(f64, f64)> = if has_victory {
        vec![(45.0, 690.0), (694.0, 690.0), (706.0, 757.0), (704.0, 817.0), (680.0, 887.0),
             (670.0, 960.0), (77.0, 960.0), (61.0, 907.0), (31.0, 793.0)]
    } else {
        vec![(45.0, 690.0), (694.0, 690.0), (706.0, 757.0), (704.0, 817.0), (680.0, 887.0),
             (670.0, 952.0), (598.0, 992.0), (135.0, 992.0), (77.0, 949.0), (61.0, 907.0),
             (31.0, 793.0)]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, WHITE, 18, boundary_offset.as_ref(), 100, shadow_effects(),
    )?;

    if let Some(victory) = super::story::victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (370, 961), &victory,
            "加粗字体", 28, ColorSpec::Rgb([0, 0, 0]),
        )?;
    }

    draw_submit_icons(ctx, &mut card, data);
    Ok(card)
}

/// 大画支援卡
pub fn create_asset_large_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    let card_type = s(data, "type").to_string();
    let card_class = s(data, "class").to_string();

    let mut card = Card::new(739, 1049, &card_type, &card_class, false);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let health = data.get("health").and_then(|v| v.as_i64()).unwrap_or(-1);
    let horror = data.get("horror").and_then(|v| v.as_i64()).unwrap_or(-1);

    let has_subtitle = !s(data, "subtitle").is_empty();
    let title_frame = if has_subtitle {
        format!("{card_type}-标题栏-副标题-{card_class}")
    } else {
        format!("{card_type}-标题栏-{card_class}")
    };
    if let Some(frame) = ctx.image_manager.get_image(&title_frame).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    let mut text_frame = format!("{card_type}-文本框-{card_class}");
    if health != -1 || horror != -1 {
        text_frame.push_str("-BS");
    }
    if let Some(frame) = ctx.image_manager.get_image(&text_frame).cloned() {
        card.paste_image(&frame, &[-4, 564 - 4], "contain", &[], 0);
    }
    if !matches!(card_class.as_str(), "弱点" | "中立") {
        if let Some(icon) = ctx
            .image_manager
            .get_image(&format!("大画-支援卡-职业图标-{card_class}"))
            .cloned()
        {
            card.paste_image(&icon, &[149 - 4, 37 - 4], "contain", &[], 0);
        }
    }

    let level = data.get("level").and_then(|v| v.as_i64()).unwrap_or(-1);
    card.set_card_level(ctx.image_manager, Some(level));

    let type_text = ctx.font_manager.get_font_text("支援");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (78, 134), &type_text,
        "卡牌类型字体", 22, WHITE, &TextStyle::default(),
    )?;

    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }

    // 画槽位
    let mut slots_count = 0;
    if let Some(slots) = data.get("slots").and_then(|v| v.as_str()) {
        card.add_slots(ctx.image_manager, slots);
        slots_count += 1;
    }
    if let Some(slots2) = data.get("slots2").and_then(|v| v.as_str()) {
        card.add_slots(ctx.image_manager, slots2);
        slots_count += 1;
    }

    let traits = common::integrate_traits_text(
        ctx.font_manager,
        data.get("traits").and_then(|v| v.as_array()),
    );
    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );

    let (name_pos, name_max_length) = match slots_count {
        1 => ((385, 55), 475),
        2 => ((370, 55), 430),
        _ => ((410, 55), 520),
    };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, name_pos, s(data, "name"),
        "标题字体", 48, WHITE,
        &TextStyle { max_length: Some(name_max_length), effects: shadow_effects(), ..TextStyle::default() },
    )?;

    if has_subtitle {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (418, 111), s(data, "subtitle"),
            "副标题字体", 32, WHITE,
            &TextStyle { max_length: Some(370), effects: shadow_effects(), ..TextStyle::default() },
        )?;
    }

    let (traits_pos, traits_max_length) = if health != -1 || horror != -1 {
        ((310, 640), 510)
    } else {
        ((368, 640), 620)
    };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, traits_pos, &traits,
        "特性字体", 32, WHITE,
        &TextStyle { max_length: Some(traits_max_length), effects: shadow_effects(), ..TextStyle::default() },
    )?;

    let has_victory = data.get("victory").map(|v| !v.is_null()).unwrap_or(false);
    let max_bottom = if has_victory { 950.0 } else { 970.0 };
    let vertices: Vec<(f64, f64)> = if health != -1 || horror != -1 {
        vec![(19.0, 662.0), (594.0, 662.0), (718.0, 705.0), (718.0, max_bottom), (19.0, max_bottom)]
    } else {
        vec![(19.0, 662.0), (718.0, 662.0), (718.0, max_bottom), (19.0, max_bottom)]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, WHITE, 15, boundary_offset.as_ref(), 100, shadow_effects(),
    )?;

    if let Some(victory) = super::story::victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (370, 961), &victory,
            "加粗字体", 28, ColorSpec::Rgb([0, 0, 0]),
        )?;
    }

    if health != -1 || horror != -1 {
        card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;
    }

    draw_submit_icons(ctx, &mut card, data);
    Ok(card)
}
