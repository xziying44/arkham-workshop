//! 文字层重绘（对等旧 ExportHelper._draw_text_layer）：
//! 出血图缩放到目标 DPI 后，把渲染列表的文字/内嵌图按 DPI 比例重绘，
//! 实现高分辨率文字（出血底图来自 silence 渲染，无文字）。

use super::params::{calculate_pixel_dimensions, BleedMode, ExportParams, ExportSize};
use crate::card::{Card, CardRenderItem};
use crate::compose::{paste_masked, paste_overwrite, resize_lanczos};
use crate::effects::{self, Effect, EnhancedDraw};
use crate::layout::DrawObject;
use crate::resources::{FontManager, ImageMode};
use crate::rich_text::{
    compose_effects, normalize_color_str, prepare_effects, sanitize_opacity, split_coord,
};
use anyhow::Result;
use image::{GrayImage, RgbaImage};
use serde_json::json;

fn is_horizontal(img: &RgbaImage) -> bool {
    img.width() > img.height()
}

/// 文字项（已应用 DPI 缩放与出血偏移）
struct TextItem {
    x: f64,
    y: f64,
    text: String,
    font_ref: usize,
    fill: Vec<u8>,
    opacity: i64,
    effects: Vec<Effect>,
    border_width: i64,
    border_fill: Vec<u8>,
    enhanced: bool,
}

/// 渲染列表 → 重绘批次收集（对等旧逐项 try/except：单项失败跳过）
#[allow(clippy::too_many_arguments)]
fn collect_text_item(
    font_manager: &mut FontManager,
    text: &str,
    x: f64,
    y: f64,
    font_name: &str,
    font_size: f64,
    color: &str,
    border_width: i64,
    border_color: &str,
    opacity: i64,
    effects_cfg: &Option<Vec<serde_json::Value>>,
    scale: f64,
) -> Option<TextItem> {
    let font_size = (font_size * scale) as i64;
    let border_width = (border_width as f64 * scale) as i64;
    let font_ref = font_manager.get_font(font_name, font_size)?;
    let opacity = sanitize_opacity(opacity);

    let base = prepare_effects(effects_cfg);
    let mut effs = compose_effects(&base, 0, None);
    let enhanced = opacity != 100 || !effs.is_empty();
    if enhanced && border_width > 0 {
        // 旧实现：enhanced 路径的描边转 stroke 特效插入头部
        let bc = normalize_color_str(border_color);
        effs.insert(
            0,
            json!({
                "type": "stroke",
                "size": border_width.max(1),
                "opacity": 100,
                "color": [bc[0], bc[1], bc[2]],
            }),
        );
    }
    let effects: Vec<Effect> = effs.iter().filter_map(|c| Effect::from_config(c).ok()).collect();

    Some(TextItem {
        x,
        y,
        text: text.to_string(),
        font_ref,
        fill: normalize_color_str(color),
        opacity,
        effects,
        border_width,
        border_fill: normalize_color_str(border_color),
        enhanced,
    })
}

fn ink(v: &[u8]) -> [u8; 4] {
    [v[0], v[1], v[2], *v.get(3).unwrap_or(&255)]
}

/// 单条文本落笔到 RGBA（ImageDraw.text 对等：子像素拆分 + 蒙版填充）
fn draw_text_at(
    font_manager: &FontManager,
    img: &mut RgbaImage,
    x: f64,
    y: f64,
    text: &str,
    font_ref: usize,
    fill: [u8; 4],
) -> Result<()> {
    let (ix, fx) = split_coord(x);
    let (iy, fy) = split_coord(y);
    let (mask, xo, yo) = font_manager.font(font_ref).render_mask(text, fx, fy)?;
    effects::fill_mask_l(img, &mask, fill, ix + xo, iy + yo);
    Ok(())
}

/// 文字层重绘主入口：card_map 为 300dpi 基准出血图，返回目标 DPI 成图
pub fn draw_text_layer(
    params: &ExportParams,
    font_manager: &mut FontManager,
    layer_card: &Card,
    card_map: RgbaImage,
) -> Result<RgbaImage> {
    if layer_card.last_render_list.is_empty() {
        return Ok(card_map);
    }
    let scale = params.dpi as f64 / 300.0;

    // 出血偏移与目标尺寸（拉伸模式固定 61×88 基准——旧实现如此）
    let (base, target) = if params.bleed_mode == BleedMode::Stretch {
        (
            calculate_pixel_dimensions(300, params.bleed, ExportSize::Size61x88),
            calculate_pixel_dimensions(params.dpi, params.bleed, ExportSize::Size61x88),
        )
    } else {
        (
            calculate_pixel_dimensions(300, params.bleed, params.size),
            (params.pixel_width, params.pixel_height),
        )
    };
    let bleed_offset = (
        ((base.0 as i64 - 739) / 2) as f64 * scale,
        ((base.1 as i64 - 1049) / 2) as f64 * scale,
    );

    // 先缩放出血图到目标分辨率（横向交换宽高）
    let mut card_map = if is_horizontal(&card_map) {
        resize_lanczos(&card_map, target.1, target.0)
    } else {
        resize_lanczos(&card_map, target.0, target.1)
    };
    let (ox, oy) = if is_horizontal(&card_map) {
        (bleed_offset.1, bleed_offset.0)
    } else {
        (bleed_offset.0, bleed_offset.1)
    };

    // 收集文字与图片项
    let mut enhanced_items: Vec<TextItem> = vec![];
    let mut fast_items: Vec<TextItem> = vec![];
    let mut image_items: Vec<(i64, i64, RgbaImage, ImageMode)> = vec![];
    for item in &layer_card.last_render_list {
        match item {
            CardRenderItem::Block(ri) => match &ri.obj {
                DrawObject::Text(obj) => {
                    let x = (ri.x + obj.offset_x) as f64 * scale + ox;
                    let y = (ri.y + obj.offset_y) as f64 * scale + oy;
                    if let Some(it) = collect_text_item(
                        font_manager,
                        &obj.text,
                        x,
                        y,
                        &obj.font_name,
                        obj.font_size,
                        &obj.color,
                        obj.border_width,
                        &obj.border_color,
                        obj.opacity,
                        &obj.effects,
                        scale,
                    ) {
                        if it.enhanced {
                            enhanced_items.push(it);
                        } else {
                            fast_items.push(it);
                        }
                    }
                }
                DrawObject::Image(obj) => {
                    let Some(img) = layer_card.last_render_images.get(obj.image_ref) else {
                        continue;
                    };
                    let x = (ri.x + obj.offset_x) as f64 * scale + ox;
                    let y = (ri.y + obj.offset_y) as f64 * scale + oy;
                    let nw = ((obj.width as f64 * scale) as u32).max(1);
                    let nh = ((obj.height as f64 * scale) as u32).max(1);
                    image_items.push((
                        x as i64,
                        y as i64,
                        resize_lanczos(&img.pixels, nw, nh),
                        img.mode,
                    ));
                }
            },
            CardRenderItem::Line(li) => {
                let obj = &li.obj;
                let x = (li.x + obj.offset_x as f64) * scale + ox;
                let y = (li.y + obj.offset_y as f64) * scale + oy;
                if let Some(it) = collect_text_item(
                    font_manager,
                    &obj.text,
                    x,
                    y,
                    &obj.font_name,
                    obj.font_size,
                    &obj.color,
                    obj.border_width,
                    &obj.border_color,
                    obj.opacity,
                    &obj.effects,
                    scale,
                ) {
                    if it.enhanced {
                        enhanced_items.push(it);
                    } else {
                        fast_items.push(it);
                    }
                }
            }
        }
    }

    // 特效路径：一个 EnhancedDraw 实例逐项绘制（对等旧 text_batch 逐项语义）
    if !enhanced_items.is_empty() {
        let (w, h) = card_map.dimensions();
        let mut drawer = EnhancedDraw::new(card_map);
        for it in &enhanced_items {
            let (ix, fx) = split_coord(it.x);
            let (iy, fy) = split_coord(it.y);
            let Ok((mask, xo, yo)) = font_manager.font(it.font_ref).render_mask(&it.text, fx, fy)
            else {
                continue;
            };
            // 局部蒙版铺到整幅（draw_mask 接口为整图蒙版）
            let mut full = GrayImage::new(w, h);
            effects::fill_mask_l_gray(&mut full, &mask, 255, ix + xo, iy + yo);
            drawer.draw_mask(&full, &it.fill, it.opacity, &it.effects);
        }
        card_map = drawer.get_image();
    }

    // 快速路径：描边网格 + 正文落笔
    for it in &fast_items {
        if it.border_width > 0 {
            let bw = it.border_width;
            for dx in -bw..=bw {
                for dy in -bw..=bw {
                    if dx != 0 || dy != 0 {
                        draw_text_at(
                            font_manager,
                            &mut card_map,
                            it.x + dx as f64,
                            it.y + dy as f64,
                            &it.text,
                            it.font_ref,
                            ink(&it.border_fill),
                        )?;
                    }
                }
            }
        }
        draw_text_at(
            font_manager,
            &mut card_map,
            it.x,
            it.y,
            &it.text,
            it.font_ref,
            ink(&it.fill),
        )?;
    }

    // 内嵌图片项（RGBA 带自身 alpha，其余整块覆盖）
    for (x, y, img, mode) in &image_items {
        if *mode == ImageMode::Rgba {
            paste_masked(&mut card_map, img, *x, *y);
        } else {
            paste_overwrite(&mut card_map, img, *x, *y);
        }
    }

    // 拉伸模式：最终拉到用户规格像素
    if params.bleed_mode == BleedMode::Stretch {
        card_map = if is_horizontal(&card_map) {
            resize_lanczos(&card_map, params.pixel_height, params.pixel_width)
        } else {
            resize_lanczos(&card_map, params.pixel_width, params.pixel_height)
        };
    }
    Ok(card_map)
}
