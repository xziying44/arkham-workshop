//! 牌组导出命令：DeckBuilder 拼图/PDF 导出（对等旧 bin/deck_exporter.py）

use crate::state::AppState;
use arkham_core::Workspace;
use arkham_render::compose::{paste_overwrite, resize_lanczos, rotate_expand};
use arkham_render::export::pdf::{text_layer_metadata, PdfRotation, PdfTextItem, PdfVectorDrawer};
use arkham_render::pipeline::Pipeline;
use image::{Rgba, RgbaImage};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;
use tauri::State;

/// 拼图单元尺寸（旧实现固定 750×1050）
const CARD_W: u32 = 750;
const CARD_H: u32 = 1050;

/// _load_card_image 对等：按卡片类型加载图片（任何失败返回 None，该位置留黑）
fn load_card_image(card: &Value, ws: &Workspace, pipeline: &mut Pipeline) -> Option<RgbaImage> {
    let card_type = card.get("type").and_then(|v| v.as_str()).unwrap_or("");
    let card_path = card.get("path").and_then(|v| v.as_str()).unwrap_or("");
    match card_type {
        // 工作区相对路径的图片文件
        "image" => {
            let abs = ws.resolve(card_path).ok()?;
            Some(image::open(abs).ok()?.to_rgba8())
        }
        // 程序内置卡背（旧版从程序目录读，对应现在的 assets 目录）
        "cardback" => {
            let filename = match card_path {
                "player" => "cardback/player-back.jpg",
                "encounter" => "cardback/encounter-back.jpg",
                _ => return None,
            };
            Some(image::open(pipeline.assets_root.join(filename)).ok()?.to_rgba8())
        }
        // 卡牌对象：读卡 JSON 走渲染管线
        "card" => {
            let abs = ws.resolve(card_path).ok()?;
            let json: Value = serde_json::from_str(&std::fs::read_to_string(abs).ok()?).ok()?;
            Some(pipeline.generate_card_image(&json).ok()?.image.pixels)
        }
        _ => None,
    }
}

/// _process_card_image_for_export 对等：横向图统一顺时针旋转 90 度，再 LANCZOS 拉伸到单元尺寸
fn process_for_export(img: RgbaImage) -> RgbaImage {
    let img = if img.width() > img.height() { rotate_expand(&img, -90.0) } else { img };
    resize_lanczos(&img, CARD_W, CARD_H)
}

/// 取指定位置的卡片并加载图片（index 精确匹配，无默认值——对等旧 _get_card_image_for_position）
fn image_for_position(
    cards: &[Value],
    position: i64,
    ws: &Workspace,
    pipeline: &mut Pipeline,
) -> Option<RgbaImage> {
    let card = cards
        .iter()
        .find(|c| c.get("index").and_then(|v| v.as_i64()) == Some(position))?;
    load_card_image(card, ws, pipeline)
}

/// 按格式落盘（转 RGB；JPG 带质量参数）
fn save_deck_image(img: &RgbaImage, path: &Path, format: &str, quality: u8) -> Result<(), String> {
    let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    if format == "JPG" {
        let file = std::fs::File::create(path).map_err(|e| format!("创建文件失败: {e}"))?;
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(
            std::io::BufWriter::new(file),
            quality,
        );
        enc.encode_image(&rgb).map_err(|e| format!("JPG 编码失败: {e}"))?;
    } else {
        rgb.save(path).map_err(|e| format!("PNG 保存失败: {e}"))?;
    }
    Ok(())
}

/// 导出牌库拼图到 DeckBuilder/<名>_front/_back.<扩展名>。
/// 返回保存的文件相对路径列表（对等旧 export_deck_image：共享背面输出单卡，独立背面输出整版拼图）。
#[tauri::command]
pub fn export_deck_image(
    state: State<'_, AppState>,
    deck_name: String,
    export_format: String,
    quality: u8,
) -> Result<Vec<String>, String> {
    let mut guard = state.inner.lock().unwrap();
    let inner = &mut *guard;
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let pipeline = &mut inner.pipeline;

    // 1. 读取牌库 JSON
    let deck_dir = ws.root().join("DeckBuilder");
    let deck_file = deck_dir.join(&deck_name);
    let deck: Value = serde_json::from_str(
        &std::fs::read_to_string(&deck_file).map_err(|e| format!("读取牌库文件失败: {e}"))?,
    )
    .map_err(|e| format!("牌库 JSON 解析失败: {e}"))?;

    // 2. 底图尺寸（单位：卡格）
    let grid_w = deck.get("width").and_then(|v| v.as_i64()).unwrap_or(1);
    let grid_h = deck.get("height").and_then(|v| v.as_i64()).unwrap_or(1);
    if grid_w <= 0 || grid_h <= 0 {
        return Err("牌库尺寸无效".into());
    }
    let canvas_w = grid_w as u32 * CARD_W;
    let canvas_h = grid_h as u32 * CARD_H;

    let empty = vec![];
    let front_cards = deck.get("frontCards").and_then(|v| v.as_array()).unwrap_or(&empty);
    let back_cards = deck.get("backCards").and_then(|v| v.as_array()).unwrap_or(&empty);
    let is_shared_back = deck.get("isSharedBack").and_then(|v| v.as_bool()).unwrap_or(false);
    let shared_back_card = deck.get("sharedBackCard").cloned().unwrap_or(Value::Null);

    // 待处理位置集合：来自正面卡（index 缺省按 0，对等旧实现）
    let positions: BTreeSet<i64> = front_cards
        .iter()
        .map(|c| c.get("index").and_then(|v| v.as_i64()).unwrap_or(0))
        .collect();

    // 3. 正面拼图（黑底）
    let black = Rgba([0u8, 0, 0, 255]);
    let mut front_image = RgbaImage::from_pixel(canvas_w, canvas_h, black);
    for &position in &positions {
        let x = position.rem_euclid(grid_w) * CARD_W as i64;
        let y = position.div_euclid(grid_w) * CARD_H as i64;
        if let Some(img) = image_for_position(front_cards, position, ws, pipeline) {
            paste_overwrite(&mut front_image, &process_for_export(img), x, y);
        }
    }

    // 4. 背面：共享背面出单卡，独立背面出整版拼图
    let shared_truthy = shared_back_card.as_object().is_some_and(|o| !o.is_empty());
    let back_image = if is_shared_back && shared_truthy {
        match load_card_image(&shared_back_card, ws, pipeline) {
            Some(img) => process_for_export(img),
            // 共享背面加载失败时退化为黑色单卡
            None => RgbaImage::from_pixel(CARD_W, CARD_H, black),
        }
    } else {
        let mut back = RgbaImage::from_pixel(canvas_w, canvas_h, black);
        for &position in &positions {
            let x = position.rem_euclid(grid_w) * CARD_W as i64;
            let y = position.div_euclid(grid_w) * CARD_H as i64;
            if let Some(img) = image_for_position(back_cards, position, ws, pipeline) {
                paste_overwrite(&mut back, &process_for_export(img), x, y);
            }
        }
        back
    };

    // 5. 落盘（去扩展名 + _front/_back 后缀）
    let base = deck_base_name(&deck_name);
    let ext = export_format.to_lowercase();
    let mut saved = vec![];
    for (suffix, img) in [("front", &front_image), ("back", &back_image)] {
        let filename = format!("{base}_{suffix}.{ext}");
        save_deck_image(img, &deck_dir.join(&filename), &export_format, quality)?;
        saved.push(format!("DeckBuilder/{filename}"));
    }
    Ok(saved)
}

/// 去扩展名（os.path.splitext 语义）
fn deck_base_name(deck_name: &str) -> &str {
    match deck_name.rfind('.') {
        Some(0) | None => deck_name,
        Some(i) => &deck_name[..i],
    }
}

/// _get_card_text_metadata 对等：card 类型渲染完整卡取文字层元数据 + silence 底图；
/// 其它类型或失败返回 (None, 空列表)，页面直接用原图无矢量文字
fn text_metadata_for_card(
    card: &Value,
    ws: &Workspace,
    pipeline: &mut Pipeline,
) -> (Option<RgbaImage>, Vec<PdfTextItem>) {
    let fallback = (None, vec![]);
    if card.get("type").and_then(|v| v.as_str()) != Some("card") {
        return fallback;
    }
    let card_path = card.get("path").and_then(|v| v.as_str()).unwrap_or("");
    let Ok(abs) = ws.resolve(card_path) else { return fallback };
    let Ok(text) = std::fs::read_to_string(abs) else { return fallback };
    let Ok(json) = serde_json::from_str::<Value>(&text) else { return fallback };
    let Ok(card_full) = pipeline.generate_card_image(&json) else { return fallback };
    let Ok(card_bottom) = pipeline.generate_card_bottom_map(&json) else { return fallback };
    (Some(card_bottom.image.pixels), text_layer_metadata(&card_full))
}

/// 按位置取卡片定义（index 精确匹配）
fn card_at_position(cards: &[Value], position: i64) -> Option<&Value> {
    cards
        .iter()
        .find(|c| c.get("index").and_then(|v| v.as_i64()) == Some(position))
}

/// 向 PDF 追加一张卡页：横图按指定方向旋转；card 类型用 silence 底图 + 矢量文字层
fn add_card_page(
    drawer: &mut PdfVectorDrawer,
    card: &Value,
    landscape_rotation: PdfRotation,
    ws: &Workspace,
    pipeline: &mut Pipeline,
) {
    let Some(image) = load_card_image(card, ws, pipeline) else { return };
    let rotation =
        if image.width() > image.height() { landscape_rotation } else { PdfRotation::Normal };
    let (bottom, metadata) = text_metadata_for_card(card, ws, pipeline);
    drawer.add_page(bottom.unwrap_or(image), metadata, rotation);
}

/// 导出牌库 PDF 到 DeckBuilder/<名>.pdf（对等旧 export_deck_pdf：
/// 页序为每位置先正面后背面，正面横图顺时针、背面横图逆时针旋转，共享背面每张正面后重复）。
/// 返回保存的文件相对路径。
#[tauri::command]
pub fn export_deck_pdf(state: State<'_, AppState>, deck_name: String) -> Result<String, String> {
    let mut guard = state.inner.lock().unwrap();
    let inner = &mut *guard;
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let pipeline = &mut inner.pipeline;

    let deck_dir = ws.root().join("DeckBuilder");
    let deck: Value = serde_json::from_str(
        &std::fs::read_to_string(deck_dir.join(&deck_name))
            .map_err(|e| format!("读取牌库文件失败: {e}"))?,
    )
    .map_err(|e| format!("牌库 JSON 解析失败: {e}"))?;

    let empty = vec![];
    let front_cards = deck.get("frontCards").and_then(|v| v.as_array()).unwrap_or(&empty);
    let back_cards = deck.get("backCards").and_then(|v| v.as_array()).unwrap_or(&empty);
    let is_shared_back = deck.get("isSharedBack").and_then(|v| v.as_bool()).unwrap_or(false);
    let shared_back_card = deck.get("sharedBackCard").cloned().unwrap_or(Value::Null);
    let shared_truthy = shared_back_card.as_object().is_some_and(|o| !o.is_empty());

    let positions: BTreeSet<i64> = front_cards
        .iter()
        .map(|c| c.get("index").and_then(|v| v.as_i64()).unwrap_or(0))
        .collect();

    let mut drawer = PdfVectorDrawer::new();
    for &position in &positions {
        // 正面（横图顺时针旋转）
        if let Some(card) = card_at_position(front_cards, position) {
            add_card_page(&mut drawer, card, PdfRotation::Right, ws, pipeline);
        }
        // 背面（横图逆时针旋转）：共享背面每张正面后都重复一页
        if is_shared_back && shared_truthy {
            add_card_page(&mut drawer, &shared_back_card, PdfRotation::Left, ws, pipeline);
        } else if let Some(card) = card_at_position(back_cards, position) {
            add_card_page(&mut drawer, card, PdfRotation::Left, ws, pipeline);
        }
    }

    let pdf_filename = format!("{}.pdf", deck_base_name(&deck_name));
    drawer
        .save(&pipeline.font_manager, &deck_dir.join(&pdf_filename))
        .map_err(|e| e.to_string())?;
    Ok(format!("DeckBuilder/{pdf_filename}"))
}
