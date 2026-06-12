//! 一次性工具：打印指定语料卡渲染后 img 对象的贴图坐标（用于从 golden 裁回缺失图标）。
use arkham_render::card::CardRenderItem;
use arkham_render::layout::DrawObject;
use arkham_render::pipeline::Pipeline;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let corpus = &args[1];
    let assets = &args[2];
    let mut pipeline = Pipeline::new(Path::new(assets));
    for id in args[3..].iter() {
        let path = std::fs::read_dir(corpus)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .find(|p| p.file_name().unwrap().to_string_lossy().starts_with(id.as_str()))
            .expect("找不到语料卡");
        let data: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        let card = pipeline.generate_card_image(&data)?;
        println!("== {id} ==");
        for item in &card.last_render_list {
            if let CardRenderItem::Block(ri) = item {
                if let DrawObject::Image(obj) = &ri.obj {
                    println!(
                        "img x={} y={} w={} h={} offx={} offy={}",
                        ri.x, ri.y, obj.width, obj.height, obj.offset_x, obj.offset_y
                    );
                }
            }
        }
    }
    Ok(())
}
