//! PNP（Print and Play）导出核心（对等旧 bin/pnp_exporter.py）：
//! 编号解析、图片文件名生成、单卡/打印纸 PDF 排版（含切割辅助线）。
//! 卡图渲染与工作区编排在命令层完成，本模块只做纯排版。

use super::pdf::image_xobject;
use anyhow::{bail, Context, Result};
use image::RgbaImage;
use lopdf::{dictionary, Document, Object, ObjectId};
use std::path::Path;

/// reportlab 单位换算：1mm = 72/25.4 pt
pub const MM_TO_PT: f64 = 72.0 / 25.4;

/// 纸张规格 (宽, 高) 单位 mm（对等旧 PAPER_SIZES）
pub fn paper_size_mm(name: &str) -> Option<(f64, f64)> {
    match name {
        "A4" => Some((210.0, 297.0)),
        "A3" => Some((297.0, 420.0)),
        "Letter" => Some((215.9, 279.4)),
        _ => None,
    }
}

/// 取字符串中第一段连续数字（re.search(r'\d+') 对等），失败返回 1
pub fn extract_card_number(s: &str) -> i64 {
    first_number(s).unwrap_or(1)
}

fn first_number(s: &str) -> Option<i64> {
    let digits: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

/// 从遭遇组编号串解析起始编号（"11-13/20" → 11，"5/20" → 5，无 '/' 或无数字 → None）
pub fn parse_encounter_group_number(s: &str) -> Option<i64> {
    let parts: Vec<&str> = s.split('/').collect();
    if parts.len() < 2 {
        return None;
    }
    let left = parts[0].trim();
    if left.contains('-') {
        first_number(left.split('-').next()?.trim())
    } else {
        first_number(left)
    }
}

/// 从遭遇组编号串解析总数（"11-13/20" → 20），失败 None
pub fn parse_encounter_group_total(s: &str) -> Option<i64> {
    first_number(s.split('/').nth(1)?.trim())
}

/// 图片导出模式文件名：<前缀><编号4位><副本2位>_<面>_<数量>.png
pub fn generate_image_filename(
    prefix: &str,
    card_number: &str,
    copy_index: i64,
    side: &str,
    quantity: i64,
) -> String {
    let card_num = extract_card_number(card_number);
    format!("{prefix}{card_num:04}{copy_index:02}_{side}_{quantity}.png")
}

/// PNP 单元：已渲染好的正反面图与排版元数据
pub struct PnpCard {
    pub front: RgbaImage,
    pub back: RgbaImage,
    pub card_number: String,
    pub quantity: i64,
}

/// 多页图片 PDF 构建器（页面尺寸 pt；图片定位绘制 + 灰色细线）
struct ImagePdfBuilder {
    doc: Document,
    pages_id: ObjectId,
    kids: Vec<Object>,
}

/// 页面上一张图片：位置与尺寸均为 pt
struct PageImage<'a> {
    image: &'a RgbaImage,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

/// 页面上一条切割辅助线（pt 坐标）
struct PageLine {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

fn fmt(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl ImagePdfBuilder {
    fn new() -> Self {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        Self { doc, pages_id, kids: vec![] }
    }

    fn add_page(&mut self, page_w: f64, page_h: f64, images: &[PageImage], lines: &[PageLine]) -> Result<()> {
        let mut xobjects = lopdf::Dictionary::new();
        let mut ops = String::new();
        for (i, img) in images.iter().enumerate() {
            let id = image_xobject(&mut self.doc, img.image)?;
            let name = format!("Im{i}");
            ops.push_str(&format!(
                "q\n{} 0 0 {} {} {} cm\n/{name} Do\nQ\n",
                fmt(img.w), fmt(img.h), fmt(img.x), fmt(img.y),
            ));
            xobjects.set(name, Object::Reference(id));
        }
        if !lines.is_empty() {
            // 切割线：灰色 0.25pt（对等旧 setStrokeColorRGB(0.5,0.5,0.5) + setLineWidth(0.25)）
            ops.push_str("q\n0.5 0.5 0.5 RG\n0.25 w\n");
            for l in lines {
                ops.push_str(&format!(
                    "{} {} m\n{} {} l\nS\n",
                    fmt(l.x1), fmt(l.y1), fmt(l.x2), fmt(l.y2),
                ));
            }
            ops.push_str("Q\n");
        }
        let mut content = lopdf::Stream::new(dictionary! {}, ops.into_bytes());
        let _ = content.compress();
        let content_id = self.doc.add_object(content);
        let page_id = self.doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => Object::Reference(self.pages_id),
            "MediaBox" => vec![0.into(), 0.into(), page_w.into(), page_h.into()],
            "Resources" => dictionary! { "XObject" => Object::Dictionary(xobjects) },
            "Contents" => Object::Reference(content_id),
        });
        self.kids.push(Object::Reference(page_id));
        Ok(())
    }

    fn save(mut self, output: &Path) -> Result<()> {
        if self.kids.is_empty() {
            bail!("没有页面可以保存");
        }
        let count = self.kids.len() as i64;
        self.doc.objects.insert(
            self.pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => self.kids,
                "Count" => count,
            }),
        );
        let catalog_id = self.doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => Object::Reference(self.pages_id),
        });
        self.doc.trailer.set("Root", Object::Reference(catalog_id));
        self.doc
            .save(output)
            .with_context(|| format!("保存 PDF 失败: {}", output.display()))?;
        Ok(())
    }
}

/// 单卡模式 PDF：一张卡一页，每副本正面页+背面页，页面尺寸=卡牌物理尺寸（像素/DPI）
pub fn generate_single_card_pdf(cards: &[PnpCard], dpi: u32, output: &Path) -> Result<()> {
    let mut builder = ImagePdfBuilder::new();
    for card in cards {
        let quantity = card.quantity.max(1);
        for _ in 0..quantity {
            let w_mm = (card.front.width() as f64 / dpi as f64) * 25.4;
            let h_mm = (card.front.height() as f64 / dpi as f64) * 25.4;
            let (pw, ph) = (w_mm * MM_TO_PT, h_mm * MM_TO_PT);
            for img in [&card.front, &card.back] {
                builder.add_page(
                    pw,
                    ph,
                    &[PageImage { image: img, x: 0.0, y: 0.0, w: pw, h: ph }],
                    &[],
                )?;
            }
        }
    }
    builder.save(output)
}

/// 打印纸模式 PDF：按纸张规格排版（5mm 边距、无间隙、内容居中），
/// 每对页为正面页+水平镜像背面页，边缘卡牌画出血位置切割辅助线
pub fn generate_print_sheet_pdf(
    cards: &[PnpCard],
    dpi: u32,
    bleed_mm: f64,
    paper_size: &str,
    output: &Path,
) -> Result<()> {
    let (paper_w_mm, paper_h_mm) =
        paper_size_mm(paper_size).with_context(|| format!("不支持的纸张规格: {paper_size}"))?;
    if cards.is_empty() {
        bail!("没有卡牌可以导出");
    }
    // 卡牌尺寸以第一张为准（对等旧实现）
    let dpi = dpi as f64;
    let card_w_mm = (cards[0].front.width() as f64 / dpi) * 25.4;
    let card_h_mm = (cards[0].front.height() as f64 / dpi) * 25.4;

    let margin_mm = 5.0;
    let gap_mm = 0.0;
    let cards_per_row = ((paper_w_mm - 2.0 * margin_mm) / card_w_mm) as i64;
    let cards_per_col = ((paper_h_mm - 2.0 * margin_mm) / card_h_mm) as i64;
    let cards_per_page = cards_per_row * cards_per_col;
    if cards_per_page == 0 {
        bail!(
            "卡牌尺寸 ({card_w_mm}x{card_h_mm}mm) 超过纸张尺寸 ({paper_w_mm}x{paper_h_mm}mm)"
        );
    }

    // 按 quantity 展开
    let mut all_cards: Vec<&PnpCard> = vec![];
    for card in cards {
        for _ in 0..card.quantity.max(1) {
            all_cards.push(card);
        }
    }

    let mut builder = ImagePdfBuilder::new();
    let (page_w, page_h) = (paper_w_mm * MM_TO_PT, paper_h_mm * MM_TO_PT);
    for chunk in all_cards.chunks(cards_per_page as usize) {
        for mirror in [false, true] {
            let (images, lines) = layout_card_page(
                chunk, mirror, cards_per_row, dpi, bleed_mm,
                card_w_mm, card_h_mm, paper_w_mm, paper_h_mm, margin_mm, gap_mm,
            );
            builder.add_page(page_w, page_h, &images, &lines)?;
        }
    }
    builder.save(output)
}

/// 单页排版（对等旧 _draw_card_page）：内容整体居中，背面页水平镜像列号；
/// 返回 (图片放置列表, 切割线列表)，坐标均为 pt
#[allow(clippy::too_many_arguments)]
fn layout_card_page<'a>(
    cards: &[&'a PnpCard],
    mirror: bool,
    cards_per_row: i64,
    dpi: f64,
    bleed_mm: f64,
    card_w_mm: f64,
    card_h_mm: f64,
    paper_w_mm: f64,
    paper_h_mm: f64,
    margin_mm: f64,
    gap_mm: f64,
) -> (Vec<PageImage<'a>>, Vec<PageLine>) {
    let _ = margin_mm; // 旧实现边距仅参与行列数计算，排版以居中为准
    let actual_cards = cards.len() as i64;
    let actual_rows = (actual_cards + cards_per_row - 1) / cards_per_row;
    let actual_cols = actual_cards.min(cards_per_row);

    let total_w = actual_cols as f64 * card_w_mm + (actual_cols - 1) as f64 * gap_mm;
    let total_h = actual_rows as f64 * card_h_mm + (actual_rows - 1) as f64 * gap_mm;
    let start_x = (paper_w_mm - total_w) / 2.0;
    let start_y = (paper_h_mm - total_h) / 2.0;

    let mut images = vec![];
    let mut lines = vec![];
    for (idx, card) in cards.iter().enumerate() {
        let row = idx as i64 / cards_per_row;
        let mut col = idx as i64 % cards_per_row;
        if mirror {
            col = cards_per_row - 1 - col;
        }
        let x = start_x + col as f64 * (card_w_mm + gap_mm);
        // PDF 原点在左下角，y 从纸张顶部往下排
        let y = paper_h_mm - start_y - (row + 1) as f64 * card_h_mm - row as f64 * gap_mm;

        let image = if mirror { &card.back } else { &card.front };
        let iw_mm = (image.width() as f64 / dpi) * 25.4;
        let ih_mm = (image.height() as f64 / dpi) * 25.4;
        // 单元格内居中，不拉伸（保持正反面对准）
        let draw_x = x + (card_w_mm - iw_mm) / 2.0;
        let draw_y = y + (card_h_mm - ih_mm) / 2.0;
        images.push(PageImage {
            image,
            x: draw_x * MM_TO_PT,
            y: draw_y * MM_TO_PT,
            w: iw_mm * MM_TO_PT,
            h: ih_mm * MM_TO_PT,
        });

        // 边缘判断基于（镜像后的）列号与实际行列数，仅边缘卡牌画外侧切割线
        lines.extend(cut_marks(
            draw_x, draw_y, iw_mm, ih_mm, bleed_mm,
            col == 0,
            col == actual_cols - 1,
            row == 0,
            row == actual_rows - 1,
        ));
    }
    (images, lines)
}

/// 切割辅助线（对等旧 _draw_cut_marks）：在出血线位置、完全画在图片外侧，长度 8mm
fn cut_marks(
    x_mm: f64,
    y_mm: f64,
    width_mm: f64,
    height_mm: f64,
    bleed_mm: f64,
    draw_left: bool,
    draw_right: bool,
    draw_top: bool,
    draw_bottom: bool,
) -> Vec<PageLine> {
    let mark_len = 8.0;
    let bleed_left_x = x_mm + bleed_mm;
    let bleed_right_x = x_mm + width_mm - bleed_mm;
    let bleed_bottom_y = y_mm + bleed_mm;
    let bleed_top_y = y_mm + height_mm - bleed_mm;
    let (image_left, image_right) = (x_mm, x_mm + width_mm);
    let (image_bottom, image_top) = (y_mm, y_mm + height_mm);

    let pt = |v: f64| v * MM_TO_PT;
    let mut lines = vec![];
    // 四角：(出血线x, 出血线y, 是否画水平线, 是否画垂直线, 水平侧, 垂直侧)
    let corners = [
        (bleed_left_x, bleed_bottom_y, draw_left, draw_bottom, true, true),
        (bleed_right_x, bleed_bottom_y, draw_right, draw_bottom, false, true),
        (bleed_left_x, bleed_top_y, draw_left, draw_top, true, false),
        (bleed_right_x, bleed_top_y, draw_right, draw_top, false, false),
    ];
    for (bx, by, draw_h, draw_v, is_left, is_bottom) in corners {
        if draw_h {
            let (x1, x2) = if is_left {
                (image_left - mark_len, image_left)
            } else {
                (image_right, image_right + mark_len)
            };
            lines.push(PageLine { x1: pt(x1), y1: pt(by), x2: pt(x2), y2: pt(by) });
        }
        if draw_v {
            let (y1, y2) = if is_bottom {
                (image_bottom - mark_len, image_bottom)
            } else {
                (image_top, image_top + mark_len)
            };
            lines.push(PageLine { x1: pt(bx), y1: pt(y1), x2: pt(bx), y2: pt(y2) });
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 编号提取() {
        assert_eq!(extract_card_number("12a"), 12);
        assert_eq!(extract_card_number("卡-007/20"), 7);
        assert_eq!(extract_card_number(""), 1);
        assert_eq!(extract_card_number("abc"), 1);
    }

    #[test]
    fn 遭遇组编号解析() {
        assert_eq!(parse_encounter_group_number("11-13/20"), Some(11));
        assert_eq!(parse_encounter_group_number("5/20"), Some(5));
        assert_eq!(parse_encounter_group_number("invalid"), None);
        assert_eq!(parse_encounter_group_number(""), None);
        assert_eq!(parse_encounter_group_total("11-13/20"), Some(20));
        assert_eq!(parse_encounter_group_total("5"), None);
    }

    #[test]
    fn 图片文件名生成() {
        assert_eq!(generate_image_filename("MY_", "5", 1, "front", 3), "MY_000501_front_3.png");
        assert_eq!(generate_image_filename("", "12a", 2, "back", 1), "001202_back_1.png");
    }

    #[test]
    fn 单卡pdf页数与尺寸() {
        let card = PnpCard {
            front: RgbaImage::from_pixel(300, 420, image::Rgba([255, 0, 0, 255])),
            back: RgbaImage::from_pixel(300, 420, image::Rgba([0, 0, 255, 255])),
            card_number: "1".into(),
            quantity: 2,
        };
        let out = std::env::temp_dir().join("arkham_pnp_single.pdf");
        generate_single_card_pdf(&[card], 300, &out).unwrap();
        let doc = Document::load(&out).unwrap();
        // 2 副本 × 正反面 = 4 页
        assert_eq!(doc.get_pages().len(), 4);
        let (_, first) = doc.get_pages().into_iter().next().unwrap();
        let page = doc.get_object(first).unwrap().as_dict().unwrap();
        let mb = page.get(b"MediaBox").unwrap().as_array().unwrap();
        // 300px@300dpi = 25.4mm = 72pt
        let w = mb[2].as_float().unwrap() as f64;
        assert!((w - 72.0).abs() < 0.01, "页面宽度 {w}");
    }

    #[test]
    fn 打印纸pdf分页与镜像() {
        // 63.5×88.9mm 卡 @300dpi = 750×1050px；A4 可放 3×3=9 张
        let mk = |q| PnpCard {
            front: RgbaImage::from_pixel(75, 105, image::Rgba([255, 0, 0, 255])),
            back: RgbaImage::from_pixel(75, 105, image::Rgba([0, 0, 255, 255])),
            card_number: "1".into(),
            quantity: q,
        };
        // 75px@30dpi = 63.5mm：用低分辨率小图等价物理尺寸，A4 3×3
        let cards = vec![mk(5), mk(5)];
        let out = std::env::temp_dir().join("arkham_pnp_sheet.pdf");
        generate_print_sheet_pdf(&cards, 30, 2.0, "A4", &out).unwrap();
        let doc = Document::load(&out).unwrap();
        // 10 张卡，每页 9 张 → 2 组正反 = 4 页
        assert_eq!(doc.get_pages().len(), 4);
    }

    #[test]
    fn 不支持的纸张报错() {
        let card = PnpCard {
            front: RgbaImage::new(10, 10),
            back: RgbaImage::new(10, 10),
            card_number: "1".into(),
            quantity: 1,
        };
        assert!(generate_print_sheet_pdf(&[card], 300, 2.0, "B5", Path::new("/tmp/x.pdf")).is_err());
    }
}
