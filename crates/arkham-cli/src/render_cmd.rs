//! render 子命令：渲染语料目录全部 .card 到候选图目录。
//!
//! 与 gen_golden.py 同语义：version 2.0 走双面（<id>.png + <id>_back.png），
//! 其余单面；逐卡 try，失败如实记录到 render_report.json，绝不伪装成功。

use anyhow::Result;
use arkham_render::pipeline::Pipeline;
use arkham_render::resources::{ImageMode, PilImage};
use serde_json::{json, Value};
use std::path::Path;

/// 按 PIL 模式保存（RGB 模式存 RGB PNG，与旧引擎 Image.save 一致）
fn save_pil(img: &PilImage, path: &Path) -> Result<()> {
    match img.mode {
        ImageMode::Rgba => img.pixels.save(path)?,
        ImageMode::Rgb => {
            let rgb = image::DynamicImage::ImageRgba8(img.pixels.clone()).to_rgb8();
            rgb.save(path)?;
        }
    }
    Ok(())
}

pub fn run(corpus: &str, assets: &str, out: &str, workspace: Option<&str>) -> Result<i32> {
    let corpus_dir = Path::new(corpus);
    let out_dir = Path::new(out);
    std::fs::create_dir_all(out_dir)?;

    let mut entries: Vec<_> = std::fs::read_dir(corpus_dir)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "card").unwrap_or(false))
        .collect();
    entries.sort();
    anyhow::ensure!(!entries.is_empty(), "语料目录为空: {corpus}");

    let mut pipeline = Pipeline::new(Path::new(assets));
    if let Some(ws) = workspace {
        pipeline.image_manager.set_working_directory(Path::new(ws));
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
                .map(|v| match v {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                })
                .unwrap_or_default();
            if version == "2.0" {
                let (front, back) = pipeline.generate_double_sided_card_image(&data)?;
                save_pil(&front.image, &out_dir.join(format!("{cid}.png")))?;
                if let Some(back) = back {
                    save_pil(&back.image, &out_dir.join(format!("{cid}_back.png")))?;
                }
            } else {
                let card = pipeline.generate_card_image(&data)?;
                save_pil(&card.image, &out_dir.join(format!("{cid}.png")))?;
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

    let report = json!({
        "total": entries.len(),
        "ok": ok,
        "fail": failures.len(),
        "failures": failures,
    });
    std::fs::write(
        out_dir.join("render_report.json"),
        serde_json::to_string_pretty(&report)?,
    )?;
    println!("\n渲染完成：成功 {ok} / {}，失败 {}", entries.len(), failures.len());
    Ok(if failures.is_empty() { 0 } else { 1 })
}
