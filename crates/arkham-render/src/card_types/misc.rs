//! 无语料杂项卡型：行动卡 / 规则小卡 / 特殊图片 / 调查员小卡。

use anyhow::{bail, Result};
use serde_json::{Map, Value};

use super::common;
use super::story::victory_from_json;
use super::{CreatorCtx, Picture};
use crate::card::{Card, TextStyle};
use crate::compose;
use crate::resources::{ImageMode, PilImage};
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

/// 行动卡
pub fn create_action_card(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    check_msg(data)?;
    if s(data, "type") != "行动卡" {
        bail!("卡牌类型错误");
    }

    let action_type = data.get("action_type").and_then(|v| v.as_i64()).unwrap_or(0);
    let (ui_name, vertices): (String, Vec<(f64, f64)>) = match action_type {
        1 => (
            "行动卡-中".into(),
            vec![(56.0, 400.0), (685.0, 400.0), (685.0, 750.0), (56.0, 750.0)],
        ),
        2 => (
            "行动卡-小".into(),
            vec![(56.0, 470.0), (685.0, 470.0), (685.0, 670.0), (56.0, 670.0)],
        ),
        _ => (
            "行动卡".into(),
            vec![(56.0, 225.0), (685.0, 225.0), (685.0, 900.0), (56.0, 900.0)],
        ),
    };

    let mut card = Card::new(747, 1043, "行动卡", "default", true);
    let dp = common::open_picture(data, picture.as_ref())?;

    if !ctx.transparent_background {
        common::paste_background_image(&mut card, ctx.image_mode, data, dp.as_ref());
    }

    let transparency: Vec<(i64, i64, i64)> = if ctx.transparent_encounter {
        vec![(374, 180, 32)]
    } else {
        vec![]
    };
    if let Some(frame) = ctx.image_manager.get_image(&ui_name).cloned() {
        card.paste_image(&frame, &[0, 0], "contain", &transparency, 0);
    }

    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (374, 85), s(data, "name"),
        "标题字体", 48, BLACK,
        &TextStyle { max_length: Some(540), ..TextStyle::default() },
    )?;
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (372, 980), "行动",
        "卡牌类型字体", 24, BLACK, &TextStyle::default(),
    )?;

    let body = common::tidy_body_flavor(
        s(data, "body"), s(data, "flavor"), 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;

    if let Some(victory) = victory_from_json(data.get("victory")) {
        card.draw_victory_points(
            ctx.font_manager, ctx.image_manager, (386, 970), &victory,
            "加粗字体", 28, BLACK,
        )?;
    }
    Ok(card)
}

/// 规则小卡（无插画参数）
pub fn create_rule_mini_card(ctx: &mut CreatorCtx, data: &Value) -> Result<Card> {
    check_msg(data)?;
    if s(data, "type") != "规则小卡" {
        bail!("卡牌类型错误");
    }

    let mut card = Card::new(739, 1049, "规则小卡", "default", true);

    if let Some(base) = ctx.image_manager.get_image("规则小卡").cloned() {
        card.paste_image(&base, &[0, 0, 739, 1049], "contain", &[], 0);
    }

    // 页码框 + 页码
    let mut max_height = 950.0;
    let page_number = data.get("page_number").filter(|v| crate::json::py_truthy(v));
    if let Some(page) = page_number {
        if let Some(frame) = ctx.image_manager.get_image("规则小卡-页码").cloned() {
            card.paste_image(&frame, &[0, 0, 739, 1049], "contain", &[], 0);
        }
        max_height = 970.0;
        draw_rule_card_page_number(ctx, &mut card, page)?;
    }

    let title = s(data, "name").trim().to_string();
    let vertices: Vec<(f64, f64)> = if title.is_empty() {
        vec![(76.0, 90.0), (665.0, 90.0), (665.0, max_height), (76.0, max_height)]
    } else {
        card.draw_centered_text(
            ctx.font_manager, ctx.image_manager, (369, 100), &title,
            "标题字体", 48, BLACK,
            &TextStyle { max_length: Some(600), ..TextStyle::default() },
        )?;
        vec![(76.0, 140.0), (665.0, 140.0), (665.0, max_height), (76.0, max_height)]
    };

    let body = common::tidy_body_flavor(
        s(data, "body"), "", 0, "center", false,
        common::get_flavor_padding(data),
    );
    let boundary_offset = common::get_text_boundary_offset(data, "body");
    card.draw_text(
        ctx.font_manager, ctx.image_manager, &body, &vertices,
        "正文字体", 32, BLACK, 15, boundary_offset.as_ref(), 100, None,
    )?;
    Ok(card)
}

/// _draw_rule_card_page_number 对等：按位数选字号
fn draw_rule_card_page_number(ctx: &mut CreatorCtx, card: &mut Card, page: &Value) -> Result<()> {
    let page_text = match page {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        _ => return Ok(()),
    };
    if page_text.is_empty() {
        return Ok(());
    }
    let Ok(page_value) = page_text.parse::<i64>() else {
        return Ok(());
    };
    if page_value <= 0 || page_value > 999 {
        return Ok(());
    }
    let digits = page_value.to_string().len();
    let font_size = match digits {
        1 | 2 => 56,
        3 => 42,
        _ => 48,
    };
    card.draw_centered_text(
        ctx.font_manager, ctx.image_manager, (371, 986), &page_value.to_string(),
        "Arkhamic", font_size, BLACK, &TextStyle::default(),
    )
}

/// 特殊图片（盒子模型图片 / 缩略图 / 原图）
pub fn create_special_pictures(
    ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    let craft_type = s(data, "craft_type");
    let dp = common::open_picture(data, picture.as_ref())?;
    let Some(dp) = dp else {
        bail!("未提供图片");
    };

    match craft_type {
        "盒子模型图片" => {
            let Some(box_cover) = ctx.image_manager.get_image("box-cover").cloned() else {
                bail!("缺少 box-cover 资源图");
            };
            let mut card = Card::from_pil_image(box_cover);
            card.paste_image(&dp, &[420, 420, 780, 782], "cover", &[], 0);
            Ok(card)
        }
        "缩略图" => {
            let thumbnail_type = data
                .get("thumbnail_type")
                .and_then(|v| v.as_str())
                .unwrap_or("支援卡");
            let mut thumbnail = extract_thumbnail(&dp, thumbnail_type);
            let max_size = data
                .get("thumbnail_size")
                .and_then(|v| v.as_i64())
                .unwrap_or(300);
            let (tw, th) = (thumbnail.pixels.width() as i64, thumbnail.pixels.height() as i64);
            if max_size > 0 && tw.max(th) > max_size {
                let (nw, nh) = thumbnail_size((tw, th), max_size);
                thumbnail = PilImage {
                    mode: thumbnail.mode,
                    // PIL thumbnail 的 reducing_gap 两步缩放优化未复刻，直接 LANCZOS；
                    // 缩略图是 UI 辅助资源，不在渲染零回归验收范围
                    pixels: compose::resize_lanczos(&thumbnail.pixels, nw as u32, nh as u32),
                };
            }
            Ok(Card::from_pil_image(thumbnail))
        }
        _ => Ok(Card::from_pil_image(dp)),
    }
}

/// PIL Image.thumbnail 的等比尺寸计算（round_aspect 语义）
fn thumbnail_size((w, h): (i64, i64), max_size: i64) -> (i64, i64) {
    let aspect = w as f64 / h as f64;
    let (x, y) = (max_size as f64, max_size as f64);
    if x / y >= aspect {
        // 高度受限
        let target = y * aspect;
        let floor = target.floor().max(1.0);
        let ceil = target.ceil().max(1.0);
        // round_aspect：取使比例误差更小者
        let err = |n: f64| (aspect - n / y).abs();
        let nx = if err(floor) <= err(ceil) { floor } else { ceil };
        (nx as i64, y as i64)
    } else {
        let target = x / aspect;
        let floor = target.floor().max(1.0);
        let ceil = target.ceil().max(1.0);
        let err = |n: f64| if n == 0.0 { 0.0 } else { (aspect - x / n).abs() };
        let ny = if err(floor) <= err(ceil) { floor } else { ceil };
        (x as i64, ny as i64)
    }
}

/// _extract_thumbnail 对等：按卡型区域裁剪缩略图
fn extract_thumbnail(image: &PilImage, card_type: &str) -> PilImage {
    const MAJOR_AXIS: f64 = 420.0;
    const MINOR_AXIS: f64 = 300.0;

    let (w, h) = (image.pixels.width() as f64, image.pixels.height() as f64);
    let (base_w, base_h) = if w > h {
        (MAJOR_AXIS, MINOR_AXIS)
    } else {
        (MINOR_AXIS, MAJOR_AXIS)
    };

    let card_type_en = match card_type {
        "调查员" | "调查员卡" => "investigator",
        "调查员卡背" | "调查员背面" => "investigator_back",
        "支援卡" => "asset",
        "事件卡" => "event",
        "技能卡" => "skill",
        "敌人卡" => "enemy",
        "地点卡" => "location",
        "诡计卡" => "treachery",
        "冒险参考卡" => "scenario",
        "故事卡" => "story",
        "场景卡" => "act",
        "密谋卡" => "agenda",
        other => other,
    };
    // THUMBNAIL_REGIONS 对等
    let region: Option<(f64, f64, f64, f64)> = match card_type_en {
        "investigator" => Some((3.0, 47.0, 220.0, 220.0)),
        "investigator_back" => Some((2.0, 1.0, 151.0, 151.0)),
        "asset" => Some((64.0, 50.0, 174.0, 174.0)),
        "event" => Some((65.0, 26.0, 174.0, 174.0)),
        "skill" => Some((49.0, 43.0, 217.0, 217.0)),
        "enemy" => Some((78.0, 266.0, 143.0, 143.0)),
        "enemy_swap" => Some((74.0, 2.0, 152.0, 152.0)),
        "location" => Some((85.0, 55.0, 132.0, 132.0)),
        "enemy_location" => Some((77.0, 204.0, 166.0, 166.0)),
        "treachery" => Some((67.0, 2.0, 166.0, 166.0)),
        "scenario" => Some((9.0, 7.0, 283.0, 283.0)),
        "story" => Some((7.0, 3.0, 288.0, 288.0)),
        "key" => Some((70.0, 41.0, 162.0, 162.0)),
        "act" => Some((258.0, 67.0, 164.0, 164.0)),
        "agenda" => Some((0.0, 67.0, 164.0, 164.0)),
        "agenda_back" => Some((3.0, 12.0, 64.0, 64.0)),
        "full" => Some((128.0, 1.0, 164.0, 164.0)),
        _ => None,
    };
    let Some((rx, ry, rw, rh)) = region else {
        return image.clone();
    };

    // Python round 是银行家舍入（py_round）
    let left = crate::layout::py_round(rx * (w / base_w));
    let top = crate::layout::py_round(ry * (h / base_h));
    let mut width = crate::layout::py_round(rw * (w / base_w));
    let mut height = crate::layout::py_round(rh * (h / base_h));

    if top + height > h as i64 {
        let diff = top + height - h as i64;
        height -= diff;
        width -= diff;
    }
    if left + width > w as i64 {
        let diff = left + width - w as i64;
        width -= diff;
        height -= diff;
    }
    if width <= 0 || height <= 0 {
        return image.clone();
    }
    common::crop_rect(
        image,
        (left as f64, top as f64, (left + width) as f64, (top + height) as f64),
    )
}

/// 调查员小卡（固定 484x744，纯图片）
pub fn create_investigator_mini_card(
    _ctx: &mut CreatorCtx,
    data: &Value,
    picture: Option<Picture>,
) -> Result<Card> {
    let (width, height) = (484i64, 744i64);
    let card_type = data
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("调查员小卡");
    let mut card = Card::new(width, height, card_type, "default", false);

    let dp = common::open_picture(data, picture.as_ref())?;
    let Some(dp) = dp else {
        return Ok(card);
    };

    // 应用滤镜（仅支持 grayscale，失败静默回退原图——与旧栈 try/except 一致）
    let image_filter = s(data, "image_filter");
    let dp = apply_image_filter(dp, image_filter);

    let empty = Map::new();
    let picture_layout = data
        .get("picture_layout")
        .and_then(|v| v.as_object())
        .unwrap_or(&empty);
    if picture_layout.get("mode").and_then(|v| v.as_str()) == Some("custom") {
        common::paste_with_layout(&mut card, &dp, (0, 0, width, height), picture_layout);
    } else {
        card.paste_image(&dp, &[0, 0, width, height], "cover", &[], 0);
    }
    Ok(card)
}

/// _apply_image_filter 对等：grayscale 保留 Alpha
fn apply_image_filter(img: PilImage, image_filter: &str) -> PilImage {
    if image_filter.is_empty() || image_filter == "normal" {
        return img;
    }
    if image_filter == "grayscale" {
        // PIL convert('L') 的 C 实现：L24 = R*19595 + G*38470 + B*7471，再 >>16
        let mut pixels = img.pixels.clone();
        for px in pixels.pixels_mut() {
            let l = ((px[0] as u32 * 19595 + px[1] as u32 * 38470 + px[2] as u32 * 7471) >> 16) as u8;
            px[0] = l;
            px[1] = l;
            px[2] = l;
        }
        return PilImage { mode: ImageMode::Rgba, pixels };
    }
    img
}
