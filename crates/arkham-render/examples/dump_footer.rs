//! 一次性工具：渲指定语料卡后 dump 页脚 Line 项，并在 warm 态补画一次页脚字符串（定位状态差异）。
//! 用法：dump_footer <corpus> <assets> <id> [warm]
use arkham_render::card::{CardRenderItem, TextStyle};
use arkham_render::pipeline::Pipeline;
use arkham_render::rich_text::ColorSpec;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let corpus = &args[1];
    let assets = &args[2];
    let id = &args[3];
    let warm = args.get(4).map(|s| s.starts_with("warm")).unwrap_or(false);
    let seed = args.get(4).map(|s| s == "warm-seed").unwrap_or(false);
    let mut pipeline = Pipeline::new(Path::new(assets));
    if seed {
        // 与 render --cache-seed 一致：加载正式种子文件
        let seed_json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
            "fixtures/golden-env/text-box-cache-seed.json",
        )?)?;
        if let Some(entries) = seed_json.get("entries").and_then(|v| v.as_array()) {
            for e in entries {
                pipeline.font_manager.seed_text_box_cache(
                    e["family"].as_str().unwrap_or_default(),
                    e["size"].as_i64().unwrap_or_default(),
                    e["text"].as_str().unwrap_or_default(),
                    e["w"].as_i64().unwrap_or_default(),
                    e["h"].as_i64().unwrap_or_default(),
                );
            }
        }
    }
    // warm 模式：先按序渲 id 之前的所有卡，复刻全量渲染的状态累积
    if warm {
        let mut paths: Vec<_> = std::fs::read_dir(corpus)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().map(|e| e == "card").unwrap_or(false))
            .collect();
        paths.sort();
        for p in paths {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            if name.starts_with(id.as_str()) {
                break;
            }
            if let Ok(text) = std::fs::read_to_string(&p) {
                if let Ok(d) = serde_json::from_str::<serde_json::Value>(&text) {
                    let version = d
                        .get("version")
                        .map(|v| match v {
                            serde_json::Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default();
                    if version == "2.0" {
                        let _ = pipeline.generate_double_sided_card_image(&d);
                    } else {
                        let _ = pipeline.generate_card_image(&d);
                    }
                }
            }
        }
    }
    let path = std::fs::read_dir(corpus)?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.file_name().unwrap().to_string_lossy().starts_with(id.as_str()))
        .expect("找不到语料卡");
    let data: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
    let mut card = pipeline.generate_card_image(&data)?;
    for item in &card.last_render_list {
        if let CardRenderItem::Line(li) = item {
            println!(
                "{:?} x={} y={} w={} font={} size={}",
                li.obj.text, li.x, li.y, li.obj.width, li.obj.font_name, li.obj.font_size
            );
        }
    }
    // warm 态补画：同页脚字符串画到 (50,300)，与旧栈侧实验对齐
    let label = pipeline.font_manager.get_font_text("插画");
    let text = format!("{label} Matthew Cowdery");
    card.draw_left_text(
        &mut pipeline.font_manager,
        &pipeline.image_manager,
        (50, 300),
        &text,
        "收藏信息字体",
        20,
        ColorSpec::Rgb([255, 255, 255]),
        &TextStyle::default(),
    )?;
    card.image.pixels.save("/tmp/rust015_warm_extra.png")?;
    Ok(())
}
