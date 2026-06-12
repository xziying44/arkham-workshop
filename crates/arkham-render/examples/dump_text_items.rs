//! 一次性工具：打印指定语料卡渲染列表中文本项（定位换行/字号差异用）。
//! 用法：dump_text_items <corpus> <assets> <id> [起始字符]
use arkham_render::card::CardRenderItem;
use arkham_render::layout::DrawObject;
use arkham_render::pipeline::Pipeline;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let corpus = &args[1];
    let assets = &args[2];
    let id = &args[3];
    let start_char = args.get(4).cloned().unwrap_or_else(|| "(".to_string());
    let warm = args.get(5).map(|s| s.starts_with("warm")).unwrap_or(false);
    let seed = args.get(5).map(|s| s == "warm-seed").unwrap_or(false);
    let mut pipeline = Pipeline::new(Path::new(assets));
    if seed {
        // 与 render --cache-seed 一致：加载正式种子文件（勿再硬编码扩展条目，
        // 31/32 号实验条目已实证破坏已过线卡）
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
    // warm 模式：先按序渲染 id 之前的所有卡，复刻全量渲染的缓存累积状态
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
                    // 与 render_cmd 一致：2.0 走双面管线（背面也写缓存）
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
    let card = pipeline.generate_card_image(&data)?;
    let mut hit = false;
    let mut count = 0;
    for item in &card.last_render_list {
        if let CardRenderItem::Block(ri) = item {
            if let DrawObject::Text(t) = &ri.obj {
                if t.text == start_char {
                    hit = true;
                }
                if hit {
                    println!(
                        "{:?} x={} y={} w={} font={} size={}",
                        t.text, ri.x, ri.y, t.width, t.font_name, t.font_size
                    );
                    count += 1;
                }
                if count > 8 {
                    break;
                }
            }
        }
    }
    Ok(())
}
