//! PNP 导出命令（对等旧 bin/pnp_exporter.py PNPExporter.export_pnp）：
//! 渲染内容包卡牌正反面（含出血）后按模式输出单卡 PDF / 打印纸 PDF / 独立图片。
//! 日志实时通过 "pnp-export-log" 事件推送，并在结果中完整返回。

use crate::state::AppState;
use arkham_render::compose::rotate_expand;
use arkham_render::export::pnp::{
    extract_card_number, generate_image_filename, generate_print_sheet_pdf,
    generate_single_card_pdf, parse_encounter_group_number, parse_encounter_group_total, PnpCard,
};
use arkham_render::export::ExportParams;
use arkham_render::pipeline::Pipeline;
use serde_json::{json, Value};
use std::path::Path;
use tauri::{Emitter, State};

/// 日志收集器：累积 + 实时事件推送
struct PnpLogger<'a> {
    app: &'a tauri::AppHandle,
    logs: Vec<String>,
}

impl PnpLogger<'_> {
    fn add(&mut self, message: impl Into<String>) {
        let message = message.into();
        // 事件推送失败不阻断主流程
        let _ = self.app.emit("pnp-export-log", &message);
        self.logs.push(message);
    }
}

/// 渲染双面卡（对等 export_card_auto + PNP 双面要求）：
/// V2 双面且正反面齐全才返回 Some；横向卡正面逆时针、背面顺时针旋转 90 度
fn render_double_sided(
    pipeline: &mut Pipeline,
    json_data: &Value,
    params: &ExportParams,
) -> Result<Option<(image::RgbaImage, image::RgbaImage)>, String> {
    if json_data.get("version").and_then(|v| v.as_str()) != Some("2.0") {
        return Ok(None);
    }
    let (front, back) = pipeline
        .export_double_sided_card_image(json_data, params)
        .map_err(|e| e.to_string())?;
    let Some(back) = back else { return Ok(None) };
    if front.width() > front.height() {
        // 横向卡：正面逆时针、背面顺时针旋转（对等旧 _save_card_images）
        Ok(Some((rotate_expand(&front, 90.0), rotate_expand(&back, -90.0))))
    } else {
        Ok(Some((front, back)))
    }
}

/// 导出 PNP（cards 为内容包卡牌列表 [{filename}]；mode: single_card | print_sheet | images）。
/// 返回 { success, mode, output_path?, cards_exported, logs }。
#[tauri::command]
pub fn export_pnp(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    cards: Vec<Value>,
    output_path: String,
    mode: String,
    paper_size: Option<String>,
    export_params: Value,
) -> Result<Value, String> {
    let mut guard = state.inner.lock().unwrap();
    let inner = &mut *guard;
    let ws = inner.workspace.as_ref().ok_or("尚未打开工作区")?;
    let pipeline = &mut inner.pipeline;
    let mut logger = PnpLogger { app: &app, logs: vec![] };

    let params = ExportParams::from_json(&export_params).map_err(|e| e.to_string())?;
    let encounter_group_mode = export_params
        .get("encounter_group_mode")
        .and_then(|v| v.as_str())
        .unwrap_or("range")
        .to_string();
    let prefix = export_params
        .get("prefix")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    logger.add(format!("开始导出 (模式: {mode})..."));
    logger.add(format!("总卡牌数: {}", cards.len()));

    // 1. 渲染全部卡牌（经典模式按遭遇组编号展开为独立单张）
    let mut exported: Vec<PnpCard> = vec![];
    for (i, card_meta) in cards.iter().enumerate() {
        let filename = card_meta.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        if filename.is_empty() {
            logger.add(format!("✗ 跳过卡牌 {}: 缺少文件名", i + 1));
            continue;
        }
        let card_data: Value = match ws
            .resolve(filename)
            .map_err(|e| e.to_string())
            .and_then(|p| std::fs::read_to_string(p).map_err(|e| e.to_string()))
            .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
        {
            Ok(v) => v,
            Err(_) => {
                logger.add(format!("✗ 跳过卡牌 {}: 无法读取卡牌数据", i + 1));
                continue;
            }
        };

        let card_name = card_data
            .get("name")
            .and_then(|v| v.as_str())
            .map(String::from)
            .unwrap_or_else(|| format!("Card_{}", i + 1));
        let card_number = card_data
            .get("card_number")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let quantity = card_data.get("quantity").and_then(|v| v.as_i64()).unwrap_or(1);
        let encounter_group_number = card_data
            .get("encounter_group_number")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        logger.add(format!(
            "正在导出卡牌: {card_name} (编号: {card_number}, 数量: {quantity})"
        ));

        // 经典模式：为每份副本生成独立遭遇组编号
        let start_num = if encounter_group_mode == "classic" && !encounter_group_number.is_empty() {
            parse_encounter_group_number(&encounter_group_number)
        } else {
            None
        };

        if let Some(start) = start_num {
            logger.add(format!("  → 使用经典模式，起始遭遇组编号: {start}"));
            let total = parse_encounter_group_total(&encounter_group_number);
            for copy_idx in 0..quantity {
                let mut data = card_data.clone();
                let current = start + copy_idx;
                let new_number = match total {
                    Some(t) => format!("{current}/{t}"),
                    None => format!("{current}"),
                };
                data["encounter_group_number"] = json!(new_number);
                logger.add(format!(
                    "  → 生成第 {}/{} 张，遭遇组编号: {new_number}",
                    copy_idx + 1,
                    quantity
                ));
                match render_double_sided(pipeline, &data, &params)? {
                    Some((front, back)) => exported.push(PnpCard {
                        front,
                        back,
                        card_number: card_number.clone(),
                        quantity: 1,
                    }),
                    None => {
                        logger.add(format!("✗ 错误: 卡牌 {card_name} 缺少正面或背面图片！"))
                    }
                }
            }
        } else {
            // 范围模式：渲染一次，按 quantity 复制
            match render_double_sided(pipeline, &card_data, &params)? {
                Some((front, back)) => {
                    exported.push(PnpCard { front, back, card_number, quantity });
                    logger.add(format!("✓ 成功导出双面卡牌: {card_name}"));
                }
                None => logger.add(format!("✗ 错误: 卡牌 {card_name} 只有单面，无法导出PNP！")),
            }
        }
    }

    if exported.is_empty() {
        logger.add("导出失败: 没有成功导出任何卡牌图片");
        return Ok(json!({ "success": false, "error": "没有成功导出任何卡牌图片", "logs": logger.logs }));
    }
    logger.add(format!("成功导出 {} 张卡牌图片", exported.len()));

    // 2. 按编号排序
    exported.sort_by_key(|c| extract_card_number(&c.card_number));
    logger.add("卡牌已按编号排序");

    // 3. 按模式输出
    let cards_exported = exported.len();
    let result = match mode.as_str() {
        "images" => {
            export_images_mode(ws.root(), &output_path, &prefix, &exported, &mut logger)?;
            json!({ "success": true, "mode": "images", "cards_exported": cards_exported })
        }
        "single_card" | "print_sheet" => {
            let abs = ws.resolve(&output_path).map_err(|e| e.to_string())?;
            if mode == "single_card" {
                logger.add("生成单卡模式PDF...");
                generate_single_card_pdf(&exported, params.dpi, &abs).map_err(|e| e.to_string())?;
            } else {
                let paper = paper_size.unwrap_or_else(|| "A4".into());
                logger.add(format!("生成打印纸模式PDF (纸张: {paper})..."));
                generate_print_sheet_pdf(&exported, params.dpi, params.bleed.mm(), &paper, &abs)
                    .map_err(|e| e.to_string())?;
            }
            logger.add("导出成功！");
            json!({ "success": true, "mode": mode, "output_path": output_path, "cards_exported": cards_exported })
        }
        other => return Err(format!("不支持的导出模式: {other}")),
    };

    let mut result = result;
    result["logs"] = json!(logger.logs);
    Ok(result)
}

/// 图片导出模式（对等旧 _export_images_mode）：
/// 输出到工作区 <包名>_<日期>/ 目录，每副本一对 front/back PNG
fn export_images_mode(
    ws_root: &Path,
    output_path: &str,
    prefix: &str,
    exported: &[PnpCard],
    logger: &mut PnpLogger,
) -> Result<(), String> {
    logger.add("使用图片导出模式...");
    let pack_name = Path::new(output_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("card_export");
    let date_str = chrono::Local::now().format("%Y%m%d").to_string();
    let export_dir = ws_root.join(format!("{pack_name}_{date_str}"));
    std::fs::create_dir_all(&export_dir).map_err(|e| format!("创建导出目录失败: {e}"))?;
    logger.add(format!("创建导出目录: {}", export_dir.display()));
    if !prefix.is_empty() {
        logger.add(format!("使用文件名前缀: {prefix}"));
    }

    let mut count = 0;
    for card in exported {
        let quantity = card.quantity.max(1);
        for copy_idx in 1..=quantity {
            for (side, img) in [("front", &card.front), ("back", &card.back)] {
                let filename =
                    generate_image_filename(prefix, &card.card_number, copy_idx, side, quantity);
                let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
                rgb.save(export_dir.join(&filename))
                    .map_err(|e| format!("保存图片失败 {filename}: {e}"))?;
                count += 1;
            }
            logger.add(format!("  ✓ 导出副本 {copy_idx}/{quantity}"));
        }
    }
    logger.add(format!("图片导出完成，共导出 {count} 个文件"));
    Ok(())
}
