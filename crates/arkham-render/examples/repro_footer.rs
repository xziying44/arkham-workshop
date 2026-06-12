//! 一次性工具：复现页脚 illustrator 行渲染（连字/重音 shaping 对照）。
use arkham_render::card::{Card, TextStyle};
use arkham_render::resources::{FontManager, ImageManager};
use arkham_render::rich_text::ColorSpec;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let assets = Path::new("assets");
    let mut fm = FontManager::new(assets, "zh");
    let im = ImageManager::new(assets);
    let mut card = Card::new(1049, 739, "密谋卡", "default", false);
    let label = fm.get_font_text("插画");
    let text = format!("{label} Matthew Cowdery");
    println!("text: {text:?}");
    card.draw_left_text(
        &mut fm,
        &im,
        (440, 711),
        &text,
        "收藏信息字体",
        20,
        ColorSpec::Rgb([255, 255, 255]),
        &TextStyle::default(),
    )?;
    card.image.pixels.save("/tmp/tth_rust.png")?;
    use arkham_render::card::CardRenderItem;
    use arkham_render::layout::DrawObject;
    for item in &card.last_render_list {
        match item {
            CardRenderItem::Block(ri) => {
                if let DrawObject::Text(t) = &ri.obj {
                    println!("{:?} x={} w={} font={}", t.text, ri.x, t.width, t.font_name);
                }
            }
            CardRenderItem::Line(li) => {
                println!("{:?} x={} w={} font={}", li.obj.text, li.x, li.obj.width, li.obj.font_name);
            }
        }
    }
    Ok(())
}
