//! export 子命令：按导出参数渲染 .card 出血成品图（verify_bleed.py 验收入口）。
//! 与 render 子命令同环境语义（workspace/cache_seed），逐卡如实报错。

use anyhow::Result;
use arkham_render::export::ExportParams;
use arkham_render::pipeline::Pipeline;
use serde_json::{json, Value};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub fn run(
    corpus: &str,
    assets: &str,
    out: &str,
    workspace: Option<&str>,
    cache_seed: Option<&str>,
    params_json: &str,
    only: Option<&str>,
) -> Result<i32> {
    let corpus_dir = Path::new(corpus);
    let out_dir = Path::new(out);
    std::fs::create_dir_all(out_dir)?;

    let params_value: Value = serde_json::from_str(params_json)?;
    let params = ExportParams::from_json(&params_value)?;

    let mut entries: Vec<_> = std::fs::read_dir(corpus_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "card").unwrap_or(false))
        .collect();
    entries.sort();
    if let Some(only) = only {
        let ids: Vec<&str> = only.split(',').collect();
        entries.retain(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            ids.iter().any(|id| name.starts_with(id))
        });
    }
    anyhow::ensure!(!entries.is_empty(), "没有匹配的 .card 文件: {corpus}");

    let mut pipeline = Pipeline::new(Path::new(assets));
    if let Some(ws) = workspace {
        pipeline.image_manager.set_working_directory(Path::new(ws));
    }
    if let Some(seed_path) = cache_seed {
        let seed: Value = serde_json::from_str(&std::fs::read_to_string(seed_path)?)?;
        if let Some(items) = seed.get("entries").and_then(|v| v.as_array()) {
            for e in items {
                let s = |k: &str| e.get(k).and_then(|v| v.as_str()).unwrap_or("");
                let n = |k: &str| e.get(k).and_then(|v| v.as_i64()).unwrap_or(0);
                pipeline.font_manager.seed_text_box_cache(
                    s("family"), n("size"), s("text"), n("w"), n("h"),
                );
            }
        }
    }

    let mut ok = 0usize;
    let mut failures: Vec<Value> = vec![];
    for path in &entries {
        let file_name = path.file_name().unwrap().to_string_lossy().to_string();
        let cid = file_name.chars().take(3).collect::<String>();
        let result = (|| -> Result<()> {
            let data: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
            let version = data
                .get("version")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if version == "2.0" {
                let (front, back) = pipeline.export_double_sided_card_image(&data, &params)?;
                save_rgb(&front, &out_dir.join(format!("{cid}.png")))?;
                if let Some(back) = back {
                    save_rgb(&back, &out_dir.join(format!("{cid}_back.png")))?;
                }
            } else {
                let img = pipeline.export_card_image(&data, &params)?;
                save_rgb(&img, &out_dir.join(format!("{cid}.png")))?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                ok += 1;
                println!("[OK ] {cid} {file_name}");
            }
            Err(e) => {
                println!("[ERR] {cid} {file_name} -> {e}");
                failures.push(json!({"id": cid, "file": file_name, "error": e.to_string()}));
            }
        }
    }
    let report = json!({"total": entries.len(), "ok": ok, "fail": failures.len(), "failures": failures});
    std::fs::write(
        out_dir.join("export_report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("导出完成：成功 {ok} / {}，失败 {}", entries.len(), failures.len());
    Ok(if failures.is_empty() { 0 } else { 1 })
}

/// 导出成品保存为 RGB PNG（与旧栈 Image.save 前 convert('RGB') 对齐）
fn save_rgb(img: &image::RgbaImage, path: &Path) -> Result<()> {
    let rgb = image::DynamicImage::ImageRgba8(img.clone()).to_rgb8();
    rgb.save(path)?;
    Ok(())
}
