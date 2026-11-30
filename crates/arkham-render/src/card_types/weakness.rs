//! create_weakness_back 对等：弱点卡五型（事件/支援/技能/诡计/敌人）。

use anyhow::{bail, Result};
use serde_json::Value;

use super::common;
use super::story::victory_from_json;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::json::py_truthy;
use crate::resources::PilImage;
use crate::rich_text::ColorSpec;

const BLACK: ColorSpec = ColorSpec::Rgb([0, 0, 0]);

fn s<'a>(data: &'a Value, k: &str) -> &'a str {
    data.get(k).and_then(|v| v.as_str()).unwrap_or("")
}

pub fn create_weakness_back(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    if let Some(msg) = data.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    if s(data, "class") != "弱点" {
        bail!("职业类型错误");
    }
    let card_type = s(data, "type").to_string();
    let mut card = Card::new(739, 1049, &card_type, "弱点", false);
    card.art_version = if common::art_version_suffix(data) == "-1.0" {
        "1.0".to_string()
    } else {
        "2.0".to_string()
    };
    if !matches!(
        card_type.as_str(),
        "事件卡" | "支援卡" | "技能卡" | "诡计卡" | "敌人卡"
    ) {
        bail!("卡牌类型错误");
    }

    let body = common::tidy_body_flavor(
        s(data, "body"),
        s(data, "flavor"),
        0,
        "center",
        false,
        common::get_flavor_padding(data),
    );
    let dp = common::open_picture(data, picture.as_ref())?;

    match card_type.as_str() {
        "事件卡" => weakness_event(ctx, &mut card, data, &body, dp.as_ref())?,
        "支援卡" => weakness_support(ctx, &mut card, data, &body, dp.as_ref())?,
        "技能卡" => weakness_skill(ctx, &mut card, data, &body, dp.as_ref())?,
        "诡计卡" => weakness_treachery(ctx, &mut card, data, &body, dp.as_ref())?,
        _ => weakness_enemy(ctx, &mut card, data, &body, dp.as_ref())?,
    }

    if s(data, "weakness_type") == "基础弱点" {
        card.set_basic_weakness_icon(ctx.image_manager);
    }
    Ok(card)
}

fn weakness_event(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    body: &str,
    dp: Option<&PilImage>,
) -> Result<()> {
    if dp.is_some() {
        common::paste_background_image(card, ctx.image_mode, data, dp);
    }
    let frame_name = format!(
        "{}-{}{}",
        s(data, "class"),
        s(data, "type"),
        common::art_version_suffix(data)
    );
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    let label = ctx.font_manager.get_font_text("事件");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (76, 133), &label,
        "卡牌类型字体", 22, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 618), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(600), ..TextStyle::default() },
    )?;
    let wt = ctx.font_manager.get_font_text(s(data, "weakness_type"));
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 673), &wt,
        "副标题字体", 28, BLACK, &TextStyle::default(),
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 705), &traits,
        "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(620), ..TextStyle::default() },
    )?;
    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, body,
        &[(38.0, 720.0), (704.0, 720.0), (706.0, 757.0), (704.0, 817.0), (680.0, 887.0),
          (670.0, 952.0), (598.0, 980.0), (135.0, 980.0), (77.0, 949.0), (61.0, 907.0),
          (31.0, 793.0)],
        "正文字体", 32, BLACK, 18, boundary_offset.as_ref(), 100, None,
    )?;
    Ok(())
}

fn weakness_support(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    body: &str,
    dp: Option<&PilImage>,
) -> Result<()> {
    if dp.is_some() {
        common::paste_background_image(card, ctx.image_mode, data, dp);
    }
    let has_subtitle = !s(data, "subtitle").is_empty();
    let frame_name = if has_subtitle {
        format!("{}-{}-副标题", s(data, "class"), s(data, "type"))
    } else {
        format!("{}-{}", s(data, "class"), s(data, "type"))
    };
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    let label = ctx.font_manager.get_font_text("支援");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (76, 131), &label,
        "卡牌类型字体", 22, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 48), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(500), ..TextStyle::default() },
    )?;
    if has_subtitle {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (370, 103), s(data, "subtitle"),
            "副标题字体", 31, BLACK,
            &TextStyle { max_length: Some(400), ..TextStyle::default() },
        )?;
    }
    let wt = ctx.font_manager.get_font_text(s(data, "weakness_type"));
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 609), &wt,
        "卡牌类型字体", 28, BLACK, &TextStyle::default(),
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 642), &traits,
        "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(700), ..TextStyle::default() },
    )?;
    if let Some(cost) = data.get("cost").and_then(|v| v.as_i64()) {
        card.set_card_cost(ctx.font_manager, ctx.image_manager, cost)?;
    }
    let lang_is_zh = matches!(
        ctx.font_manager.lang.as_deref(),
        Some("zh") | Some("zh-CHT")
    );
    let flavor_truthy = data.get("flavor").map(py_truthy).unwrap_or(false);
    let vertices: Vec<(f64, f64)> = if flavor_truthy || !lang_is_zh {
        vec![(19.0, 658.0), (718.0, 658.0), (718.0, 920.0), (19.0, 920.0)]
    } else {
        vec![(19.0, 658.0), (718.0, 658.0), (718.0, 908.0), (290.0, 908.0),
             (73.0, 950.0), (19.0, 950.0)]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, body, &vertices,
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;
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
    Ok(())
}

fn weakness_skill(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    body: &str,
    dp: Option<&PilImage>,
) -> Result<()> {
    if dp.is_some() {
        common::paste_background_image(card, ctx.image_mode, data, dp);
    }
    let has_subtitle = !s(data, "subtitle").is_empty();
    let frame_name = if has_subtitle {
        format!("{}-{}-副标题", s(data, "class"), s(data, "type"))
    } else {
        format!("{}-{}", s(data, "class"), s(data, "type"))
    };
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    let label = ctx.font_manager.get_font_text("技能");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (76, 130), &label,
        "卡牌类型字体", 22, BLACK, &TextStyle::default(),
    )?;
    card.draw_left_text(
        ctx.font_manager, ctx.image_manager, (140, 28), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(580), ..TextStyle::default() },
    )?;
    if has_subtitle {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (378, 101), s(data, "subtitle"),
            "副标题字体", 32, BLACK,
            &TextStyle { max_length: Some(400), ..TextStyle::default() },
        )?;
    }
    let wt = ctx.font_manager.get_font_text(s(data, "weakness_type"));
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (368, 703), &wt,
        "副标题字体", 28, BLACK, &TextStyle::default(),
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (368, 742), &traits,
        "特性字体", 30, BLACK,
        &TextStyle { max_length: Some(580), ..TextStyle::default() },
    )?;
    let off = 16.0;
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, body,
        &[(75.0, 758.0), (682.0 + off, 758.0), (692.0 + off, 770.0), (704.0 + off, 838.0),
          (701.0 + off, 914.0), (679.0 + off, 989.0), (74.0, 989.0), (91.0, 920.0),
          (96.0, 844.0)],
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;
    if let Some(Value::Array(icons)) = data.get("submit_icon") {
        for icon in icons.clone() {
            if let Some(name) = icon.as_str() {
                card.add_submit_icon(ctx.image_manager, name);
            }
        }
    }
    Ok(())
}

fn weakness_treachery(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    body: &str,
    dp: Option<&PilImage>,
) -> Result<()> {
    if dp.is_some() {
        common::paste_background_image(card, ctx.image_mode, data, dp);
    }
    let frame_name = format!("{}-{}", s(data, "class"), s(data, "type"));
    if let Some(frame) = ctx.image_manager.get_image(&frame_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    let label = ctx.font_manager.get_font_text("诡计");
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 580), &label,
        "卡牌类型字体", 24, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 625), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(600), ..TextStyle::default() },
    )?;
    let wt = ctx.font_manager.get_font_text(s(data, "weakness_type"));
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 681), &wt,
        "副标题字体", 28, BLACK, &TextStyle::default(),
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 715), &traits,
        "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(620), ..TextStyle::default() },
    )?;
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, body,
        &[(38.0, 726.0), (704.0, 726.0), (704.0, 960.0),
          (519.0, 1010.0), (219.0, 1010.0), (38.0, 960.0)],
        "正文字体", 32, BLACK, 18, boundary_offset.as_ref(), 100, None,
    )?;
    Ok(())
}

fn weakness_enemy(
    ctx: &mut CreatorCtx,
    card: &mut Card,
    data: &Value,
    body: &str,
    dp: Option<&PilImage>,
) -> Result<()> {
    if dp.is_some() {
        common::paste_background_image(card, ctx.image_mode, data, dp);
    }
    let mut ui_name = format!("{}-{}", s(data, "class"), s(data, "type"));
    let is_basic = s(data, "weakness_type") == "基础弱点";
    let encounter_art =
        data.get("is_encounter").map(py_truthy).unwrap_or(false) || is_basic;
    let is_legacy = common::art_version_suffix(data) == "-1.0";
    if encounter_art {
        ui_name.push_str("-遭遇");
    }
    ui_name.push_str(common::art_version_suffix(data));
    if let Some(frame) = ctx.image_manager.get_image(&ui_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &[], 0);
    }
    if is_legacy && encounter_art {
        // 1.0 遭遇版底部是空白圆槽，基础弱点图标仍由代码绘制
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (367, 572), "0",
            "arkham-icons", 50, BLACK, &TextStyle::default(),
        )?;
    }
    let label = ctx.font_manager.get_font_text("敌人");
    // 旧版标签页 618；新版上移到 594
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, if is_legacy { 618 } else { 594 }), &label,
        "卡牌类型字体", 24, BLACK, &TextStyle::default(),
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 28), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(520), ..TextStyle::default() },
    )?;
    let wt = ctx.font_manager.get_font_text(s(data, "weakness_type"));
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 79), &wt,
        "副标题字体", 28, BLACK, &TextStyle::default(),
    )?;
    let traits = common::integrate_traits_text(
        ctx.font_manager, data.get("traits").and_then(|v| v.as_array()),
    );
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (370, 212), &traits,
        "特性字体", 32, BLACK,
        &TextStyle { max_length: Some(530), ..TextStyle::default() },
    )?;

    let has_victory = data.get("victory").map(|v| !v.is_null()).unwrap_or(false);
    if has_victory {
        if let Some(victory) = victory_from_json(data.get("victory")) {
            card.draw_victory_points(
                ctx.font_manager, ctx.image_manager, (380, if is_legacy { 512 } else { 486 }), &victory,
                "加粗字体", 28, BLACK,
            )?;
        }
    }
    // 1.0 旧版正文框 540/510；2.0 徽标上移后 510/484
    let vertices: Vec<(f64, f64)> = if has_victory {
        let bottom = if is_legacy { 510.0 } else { 484.0 };
        vec![(90.0, 234.0), (645.0, 234.0), (716.0, 270.0), (716.0, 458.0),
             (538.0, bottom), (190.0, bottom), (20.0, 458.0), (20.0, 270.0)]
    } else {
        let bottom = if is_legacy { 540.0 } else { 510.0 };
        vec![(90.0, 234.0), (645.0, 234.0), (716.0, 270.0), (716.0, 458.0),
             (538.0, bottom), (190.0, bottom), (20.0, 458.0), (20.0, 270.0)]
    };
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, body, &vertices,
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;

    let health = data.get("enemy_damage").and_then(|v| v.as_i64()).unwrap_or(0);
    let horror = data
        .get("enemy_damage_horror")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    if health > 0 || horror > 0 {
        // 1.0 旧版斜向扇形；2.0 水平排在“敌人”徽标左右两侧
        card.enemy_icon_horizontal = !is_legacy;
        card.set_health_and_horror(ctx.font_manager, ctx.image_manager, health, horror)?;
    }
    super::encounter::draw_enemy_numbers(ctx, card, data)?;
    Ok(())
}
