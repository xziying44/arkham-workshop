//! 牌组 PDF 冒烟测试：语料卡完整渲染 + silence 底图 + 矢量文字层组装为 PDF，
//! 读回校验页数与页面尺寸（语料缺失时跳过）

use arkham_render::export::pdf::{text_layer_metadata, PdfRotation, PdfVectorDrawer};
use arkham_render::pipeline::Pipeline;
use std::path::Path;

#[test]
fn 语料卡组装pdf并读回() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = root.join("assets");
    let corpus = root.join("../render-parity-fixtures/corpus");
    if !corpus.exists() {
        eprintln!("语料缺失，跳过: {}", corpus.display());
        return;
    }

    // 取一张纵向卡与一张横向卡（密谋/场景类为横图）
    let mut cards: Vec<_> = std::fs::read_dir(&corpus)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "card"))
        .collect();
    cards.sort();
    assert!(!cards.is_empty(), "语料目录为空");

    let mut pipeline = Pipeline::new(&assets);
    let mut drawer = PdfVectorDrawer::new();
    let mut expect_sizes = vec![];
    for path in cards.iter().take(2) {
        let json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let card_full = pipeline.generate_card_image(&json).unwrap();
        let card_bottom = pipeline.generate_card_bottom_map(&json).unwrap();
        let metadata = text_layer_metadata(&card_full);
        assert!(!metadata.is_empty(), "渲染列表应有文本项: {}", path.display());
        let img = card_bottom.image.pixels;
        let landscape = img.width() > img.height();
        let rotation = if landscape { PdfRotation::Right } else { PdfRotation::Normal };
        // 旋转页 MediaBox 交换宽高
        expect_sizes.push(if landscape {
            (img.height() as f64, img.width() as f64)
        } else {
            (img.width() as f64, img.height() as f64)
        });
        drawer.add_page(img, metadata, rotation);
    }

    let out = std::env::temp_dir().join("arkham_deck_smoke.pdf");
    drawer.save(&pipeline.font_manager, &out).unwrap();

    let doc = lopdf::Document::load(&out).unwrap();
    let pages: Vec<_> = doc.get_pages().into_iter().collect();
    assert_eq!(pages.len(), expect_sizes.len());
    for ((_, page_id), (ew, eh)) in pages.iter().zip(&expect_sizes) {
        let page = doc.get_object(*page_id).unwrap().as_dict().unwrap();
        let mb = page.get(b"MediaBox").unwrap().as_array().unwrap();
        let wh: Vec<f64> = mb.iter().map(|o| o.as_float().unwrap() as f64).collect();
        assert_eq!((wh[2], wh[3]), (*ew, *eh));
    }
    println!("PDF 已生成: {}", out.display());
}
