//! PDF 矢量绘图器：对等旧 create_pdf.py PDFVectorDrawer（reportlab 输出语义）。
//! 页面尺寸 = 图片像素尺寸（1px = 1pt），底图整页铺放，文字以矢量字形嵌入。
//!
//! 与旧栈的已知差异（修复而非复刻缺陷）：reportlab TTFont 不支持 CFF(OTF) 字体，
//! 旧栈遇到思源黑体等 OTF 会注册失败回退 Helvetica 导致中文缺字；
//! 本实现对 CFF 字体用 CIDFontType0 + FontFile3 正确嵌入。

use crate::card::{Card, CardRenderItem};
use crate::layout::DrawObject;
use crate::resources::FontManager;
use anyhow::{anyhow, bail, Context, Result};
use image::RgbaImage;
use lopdf::{dictionary, Document, Object, ObjectId, Stream};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

/// 字体基线垂直修正表（照抄旧 create_pdf.font_vertical_offset，含「字体----文本」组合键）。
/// 旧表全为整数，`0 < v < 1` 的按比例分支恒不触发，故未移植。
fn font_vertical_offset(key: &str) -> f64 {
    match key {
        "star" => 4.0,
        "Arkhamic" => 8.0,
        "arkham-icons----w" => 8.0,
        "ArnoPro-Smbd" | "ArnoPro-Bold" | "ArnoPro-Regular" | "ArnoPro-Italic"
        | "NimbusRomNo9L-Med" | "NimbusRomNo9L-MedIta" => 5.0,
        _ => 0.0,
    }
}

/// 图片坐标系 y → PDF 坐标系 y（对等旧 pdf_y = height - y - font_size*0.9 + vertical_offset）
fn pdf_y(image_height: f64, y: f64, font_size: f64, font: &str, text: &str) -> f64 {
    let voff = font_vertical_offset(font) + font_vertical_offset(&format!("{font}----{text}"));
    image_height - y - font_size * 0.9 + voff
}

/// reportlab colors.HexColor 对等：'#' 后按十六进制整数取低 24 位拆 RGB
/// （8 位含 alpha 的串同样按位错置，行为即兼容性）
fn hex_color(s: &str) -> Result<(f64, f64, f64)> {
    let t = s.strip_prefix('#').unwrap_or(s);
    let v = u64::from_str_radix(t, 16).with_context(|| format!("非法颜色值: {s}"))?;
    Ok((
        ((v >> 16) & 255) as f64 / 255.0,
        ((v >> 8) & 255) as f64 / 255.0,
        (v & 255) as f64 / 255.0,
    ))
}

/// PDF 数字格式化（去尾零）
fn fmt(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.4}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// 页面旋转方向（对等旧 RotationDirection）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfRotation {
    /// 不旋转
    Normal,
    /// 逆时针 90 度
    Left,
    /// 顺时针 90 度
    Right,
}

/// 文本项（对等旧 get_text_layer_metadata 输出中 PDF 绘制消费的字段）
#[derive(Debug, Clone)]
pub struct PdfTextItem {
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub font: String,
    pub font_size: f64,
    pub color: String,
    pub border_width: i64,
    pub border_color: String,
}

/// 从 Card 渲染列表提取 PDF 文本元数据（对等旧 Card.get_text_layer_metadata；
/// 图片项在旧 PDF 绘制中因无 text/font 字段而被忽略，此处直接跳过）
pub fn text_layer_metadata(card: &Card) -> Vec<PdfTextItem> {
    let mut items = vec![];
    for entry in &card.last_render_list {
        let (obj, x, y) = match entry {
            CardRenderItem::Block(item) => match &item.obj {
                DrawObject::Text(t) => (t, item.x as f64, item.y as f64),
                DrawObject::Image(_) => continue,
            },
            CardRenderItem::Line(item) => (&item.obj, item.x, item.y),
        };
        items.push(PdfTextItem {
            text: obj.text.clone(),
            x,
            y,
            font: obj.font_name.clone(),
            font_size: obj.font_size,
            color: obj.color.clone(),
            border_width: obj.border_width,
            border_color: obj.border_color.clone(),
        });
    }
    items
}

struct PdfPage {
    image: RgbaImage,
    texts: Vec<PdfTextItem>,
    rotation: PdfRotation,
}

/// 已注册字体：嵌入成功持有字符→子集字形映射，失败回退 Helvetica（cmap=None）
struct RegisteredFont {
    resource: String,
    object_id: ObjectId,
    cmap: Option<HashMap<char, u16>>,
}

impl RegisteredFont {
    /// 文本编码为 PDF hex 串：嵌入字体走 Identity-H 双字节字形 ID，
    /// Helvetica 回退走 Latin-1 单字节（超界替换 '?'，对等旧栈回退后的行为）
    fn encode(&self, text: &str) -> String {
        match &self.cmap {
            Some(cmap) => text
                .chars()
                .map(|c| format!("{:04X}", cmap.get(&c).copied().unwrap_or(0)))
                .collect(),
            None => text
                .chars()
                .map(|c| format!("{:02X}", if (c as u32) < 256 { c as u32 } else { b'?' as u32 }))
                .collect(),
        }
    }
}

/// PDF 矢量绘图器：先收集页面，save 时统一做字体子集嵌入与落盘
pub struct PdfVectorDrawer {
    pages: Vec<PdfPage>,
}

impl Default for PdfVectorDrawer {
    fn default() -> Self {
        Self::new()
    }
}

impl PdfVectorDrawer {
    pub fn new() -> Self {
        Self { pages: vec![] }
    }

    pub fn add_page(&mut self, image: RgbaImage, texts: Vec<PdfTextItem>, rotation: PdfRotation) {
        self.pages.push(PdfPage { image, texts, rotation });
    }

    /// 生成并保存 PDF 文件
    pub fn save(&self, font_manager: &FontManager, output: &Path) -> Result<()> {
        if self.pages.is_empty() {
            bail!("没有页面可以保存");
        }
        let mut doc = Document::with_version("1.5");

        // 按字体收集全部待绘制字符（子集化依据）
        let mut font_chars: BTreeMap<String, BTreeSet<char>> = BTreeMap::new();
        for page in &self.pages {
            for t in &page.texts {
                font_chars.entry(t.font.clone()).or_default().extend(t.text.chars());
            }
        }

        // Helvetica 回退字体（reportlab 注册失败时的默认字体）
        let helv_id = doc.add_object(dictionary! {
            "Type" => "Font",
            "Subtype" => "Type1",
            "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });

        let mut fonts: HashMap<String, RegisteredFont> = HashMap::new();
        for (i, (name, chars)) in font_chars.iter().enumerate() {
            let resource = format!("F{i}");
            let embedded = font_manager
                .get_font_path(name)
                .map(|p| p.to_path_buf())
                .ok_or_else(|| anyhow!("字体不存在"))
                .and_then(|path| embed_font(&mut doc, name, &path, chars));
            let font = match embedded {
                Ok((object_id, cmap)) => {
                    RegisteredFont { resource, object_id, cmap: Some(cmap) }
                }
                Err(e) => {
                    eprintln!("警告: 无法注册字体 '{name}': {e}，将使用默认字体代替");
                    RegisteredFont { resource, object_id: helv_id, cmap: None }
                }
            };
            fonts.insert(name.clone(), font);
        }

        // 共享字体资源字典
        let mut font_dict = lopdf::Dictionary::new();
        font_dict.set("Helv", Object::Reference(helv_id));
        for f in fonts.values() {
            font_dict.set(f.resource.as_bytes(), Object::Reference(f.object_id));
        }

        let pages_id = doc.new_object_id();
        let mut kids: Vec<Object> = vec![];
        for page in &self.pages {
            kids.push(Object::Reference(build_page(
                &mut doc, page, pages_id, &fonts, &font_dict,
            )?));
        }

        let count = kids.len() as i64;
        doc.objects.insert(
            pages_id,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => count,
            }),
        );
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => Object::Reference(pages_id),
        });
        doc.trailer.set("Root", Object::Reference(catalog_id));
        doc.save(output).with_context(|| format!("保存 PDF 失败: {}", output.display()))?;
        Ok(())
    }
}

/// 图片以无损 FlateDecode RGB 嵌入为 XObject（对等旧栈临时 PNG 路径，alpha 直接丢弃）
pub(crate) fn image_xobject(doc: &mut Document, image: &RgbaImage) -> Result<ObjectId> {
    let (w, h) = (image.width(), image.height());
    let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
    for px in image.pixels() {
        rgb.extend_from_slice(&px.0[..3]);
    }
    let mut img_stream = Stream::new(
        dictionary! {
            "Type" => "XObject",
            "Subtype" => "Image",
            "Width" => w as i64,
            "Height" => h as i64,
            "ColorSpace" => "DeviceRGB",
            "BitsPerComponent" => 8,
        },
        rgb,
    );
    img_stream.compress().map_err(|e| anyhow!("图片流压缩失败: {e}"))?;
    Ok(doc.add_object(img_stream))
}

/// 构建单个页面对象，返回页面 ObjectId
fn build_page(
    doc: &mut Document,
    page: &PdfPage,
    pages_id: ObjectId,
    fonts: &HashMap<String, RegisteredFont>,
    font_dict: &lopdf::Dictionary,
) -> Result<ObjectId> {
    let (w, h) = (page.image.width(), page.image.height());
    let img_id = image_xobject(doc, &page.image)?;

    let (iw, ih) = (w as f64, h as f64);
    // 旋转页交换宽高（对等旧 add_page）
    let (pw, ph) = match page.rotation {
        PdfRotation::Normal => (iw, ih),
        PdfRotation::Left | PdfRotation::Right => (ih, iw),
    };

    let mut ops = String::new();
    // 页面级旋转（reportlab translate+rotate 的合并矩阵）
    match page.rotation {
        PdfRotation::Left => ops.push_str(&format!("0 -1 1 0 0 {} cm\n", fmt(ph))),
        PdfRotation::Right => ops.push_str(&format!("0 1 -1 0 {} 0 cm\n", fmt(pw))),
        PdfRotation::Normal => {}
    }
    // 底图铺满原始图片尺寸（旋转由 CTM 处理）
    ops.push_str(&format!("q\n{} 0 0 {} 0 0 cm\n/Im0 Do\nQ\n", fmt(iw), fmt(ih)));

    for t in &page.texts {
        let font = fonts.get(&t.font).ok_or_else(|| anyhow!("未收集的字体: {}", t.font))?;
        let y = pdf_y(ih, t.y, t.font_size, &t.font, &t.text);
        let color = hex_color(&t.color)?;
        if t.border_width > 0 {
            // 圆形偏移网格描边：先全部描边，最后正文（对等旧实现）
            let bw = t.border_width;
            let border_color = hex_color(&t.border_color)?;
            ops.push_str("q\n");
            for dx in -bw..=bw {
                for dy in -bw..=bw {
                    if dx * dx + dy * dy <= bw * bw && (dx != 0 || dy != 0) {
                        draw_string(
                            &mut ops, font, t.font_size, border_color,
                            t.x + dx as f64, y + dy as f64, &t.text,
                        );
                    }
                }
            }
            draw_string(&mut ops, font, t.font_size, color, t.x, y, &t.text);
            ops.push_str("Q\n");
        } else {
            draw_string(&mut ops, font, t.font_size, color, t.x, y, &t.text);
        }
    }

    let mut content = Stream::new(dictionary! {}, ops.into_bytes());
    let _ = content.compress();
    let content_id = doc.add_object(content);

    let mut xobjects = lopdf::Dictionary::new();
    xobjects.set("Im0", Object::Reference(img_id));
    Ok(doc.add_object(dictionary! {
        "Type" => "Page",
        "Parent" => Object::Reference(pages_id),
        "MediaBox" => vec![0.into(), 0.into(), pw.into(), ph.into()],
        "Resources" => dictionary! {
            "XObject" => Object::Dictionary(xobjects),
            "Font" => Object::Dictionary(font_dict.clone()),
        },
        "Contents" => Object::Reference(content_id),
    }))
}

/// drawString 对等：独立 BT/ET 块，设置字体、填充色与起点后绘制整串文本
fn draw_string(
    ops: &mut String,
    font: &RegisteredFont,
    size: f64,
    color: (f64, f64, f64),
    x: f64,
    y: f64,
    text: &str,
) {
    ops.push_str(&format!(
        "BT\n/{} {} Tf\n{} {} {} rg\n{} {} Td\n<{}> Tj\nET\n",
        font.resource,
        fmt(size),
        fmt(color.0),
        fmt(color.1),
        fmt(color.2),
        fmt(x),
        fmt(y),
        font.encode(text),
    ));
}

/// 子集化并嵌入一个字体，返回 Type0 字体对象 ID 与「字符 → 子集字形 ID」映射。
/// TrueType 走 CIDFontType2 + FontFile2；CFF(OTF) 走 CIDFontType0 + FontFile3(OpenType)。
fn embed_font(
    doc: &mut Document,
    name: &str,
    path: &Path,
    chars: &BTreeSet<char>,
) -> Result<(ObjectId, HashMap<char, u16>)> {
    let data = std::fs::read(path).with_context(|| format!("读取字体失败: {}", path.display()))?;
    let face = ttf_parser::Face::parse(&data, 0).map_err(|e| anyhow!("字体解析失败: {e}"))?;
    let upem = face.units_per_em() as f64;
    let scale = 1000.0 / upem;

    // 字符 → 原字形 ID → 子集字形 ID（缺字映射 .notdef）
    let mut remapper = subsetter::GlyphRemapper::new();
    let mut cmap: HashMap<char, u16> = HashMap::new();
    let mut widths: BTreeMap<u16, f64> = BTreeMap::new();
    let mut to_unicode: BTreeMap<u16, char> = BTreeMap::new();
    for &ch in chars {
        let gid = face.glyph_index(ch).map(|g| g.0).unwrap_or(0);
        let new_gid = remapper.remap(gid);
        cmap.insert(ch, new_gid);
        let adv = face.glyph_hor_advance(ttf_parser::GlyphId(gid)).unwrap_or(0) as f64 * scale;
        widths.insert(new_gid, (adv * 100.0).round() / 100.0);
        to_unicode.entry(new_gid).or_insert(ch);
    }
    let subset = subsetter::subset(&data, 0, &remapper).map_err(|e| anyhow!("字体子集化失败: {e}"))?;
    let is_cff = face.tables().cff.is_some();

    // BaseFont：子集 tag + 清洗后的字体名（仅用于标识，渲染依赖嵌入字形）
    let clean: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' })
        .collect();
    let base_font = format!("AAAAAA+{clean}");

    // 字体文件流
    let subset_len = subset.len() as i64;
    let mut file_dict = lopdf::Dictionary::new();
    let file_key = if is_cff {
        file_dict.set("Subtype", Object::Name(b"OpenType".to_vec()));
        "FontFile3"
    } else {
        file_dict.set("Length1", Object::Integer(subset_len));
        "FontFile2"
    };
    let mut file_stream = Stream::new(file_dict, subset);
    let _ = file_stream.compress();
    let file_id = doc.add_object(file_stream);

    let bbox = face.global_bounding_box();
    let mut descriptor = dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => Object::Name(base_font.clone().into_bytes()),
        "Flags" => 4,
        "FontBBox" => vec![
            (bbox.x_min as f64 * scale).into(),
            (bbox.y_min as f64 * scale).into(),
            (bbox.x_max as f64 * scale).into(),
            (bbox.y_max as f64 * scale).into(),
        ],
        "ItalicAngle" => face.italic_angle() as f64,
        "Ascent" => face.ascender() as f64 * scale,
        "Descent" => face.descender() as f64 * scale,
        "CapHeight" => face.capital_height().unwrap_or_else(|| face.ascender()) as f64 * scale,
        "StemV" => 80,
    };
    descriptor.set(file_key, Object::Reference(file_id));
    let descriptor_id = doc.add_object(descriptor);

    // W 数组：[子集gid [宽度]]
    let mut w_array: Vec<Object> = vec![];
    for (gid, w) in &widths {
        w_array.push((*gid as i64).into());
        w_array.push(Object::Array(vec![(*w).into()]));
    }

    let mut cid_font = dictionary! {
        "Type" => "Font",
        "Subtype" => if is_cff { "CIDFontType0" } else { "CIDFontType2" },
        "BaseFont" => Object::Name(base_font.clone().into_bytes()),
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
        "FontDescriptor" => Object::Reference(descriptor_id),
        "DW" => 1000,
        "W" => w_array,
    };
    if !is_cff {
        cid_font.set("CIDToGIDMap", Object::Name(b"Identity".to_vec()));
    }
    let cid_font_id = doc.add_object(cid_font);

    let to_unicode_id = doc.add_object(build_to_unicode(&to_unicode));

    let type0_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type0",
        "BaseFont" => Object::Name(base_font.into_bytes()),
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![Object::Reference(cid_font_id)],
        "ToUnicode" => Object::Reference(to_unicode_id),
    });
    Ok((type0_id, cmap))
}

/// ToUnicode CMap 流（bfchar 按规范每段最多 100 条）
fn build_to_unicode(map: &BTreeMap<u16, char>) -> Stream {
    let mut s = String::from(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
         /CIDSystemInfo <</Registry (Adobe) /Ordering (UCS) /Supplement 0>> def\n\
         /CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
         1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n",
    );
    let entries: Vec<(u16, char)> = map.iter().map(|(g, c)| (*g, *c)).collect();
    for chunk in entries.chunks(100) {
        s += &format!("{} beginbfchar\n", chunk.len());
        for (gid, ch) in chunk {
            let mut buf = [0u16; 2];
            let units = ch.encode_utf16(&mut buf);
            let hex: String = units.iter().map(|u| format!("{u:04X}")).collect();
            s += &format!("<{gid:04X}> <{hex}>\n");
        }
        s += "endbfchar\n";
    }
    s += "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
    let mut stream = Stream::new(dictionary! {}, s.into_bytes());
    let _ = stream.compress();
    stream
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_y_对等基线公式与字体修正() {
        // 无修正字体：height - y - font_size*0.9
        assert_eq!(pdf_y(1049.0, 100.0, 20.0, "simfang", "测试"), 1049.0 - 100.0 - 18.0);
        // Arkhamic 修正 +8
        assert_eq!(pdf_y(1049.0, 100.0, 20.0, "Arkhamic", "Title"), 1049.0 - 100.0 - 18.0 + 8.0);
        // 组合键 arkham-icons + 文本 w 修正 +8
        assert_eq!(pdf_y(1049.0, 50.0, 30.0, "arkham-icons", "w"), 1049.0 - 50.0 - 27.0 + 8.0);
        // arkham-icons 其它文本无修正
        assert_eq!(pdf_y(1049.0, 50.0, 30.0, "arkham-icons", "x"), 1049.0 - 50.0 - 27.0);
    }

    #[test]
    fn hex_color_位运算对等() {
        assert_eq!(hex_color("#ff0000").unwrap(), (1.0, 0.0, 0.0));
        assert_eq!(hex_color("#000000").unwrap(), (0.0, 0.0, 0.0));
        let (r, g, b) = hex_color("#336699").unwrap();
        assert!((r - 0x33 as f64 / 255.0).abs() < 1e-9);
        assert!((g - 0x66 as f64 / 255.0).abs() < 1e-9);
        assert!((b - 0x99 as f64 / 255.0).abs() < 1e-9);
        assert!(hex_color("无效").is_err());
    }

    #[test]
    fn fmt_去尾零() {
        assert_eq!(fmt(750.0), "750");
        assert_eq!(fmt(18.5), "18.5");
        assert_eq!(fmt(0.9), "0.9");
    }

    #[test]
    fn 生成并读回单页pdf() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        if !assets.join("fonts").exists() {
            eprintln!("assets 缺失，跳过");
            return;
        }
        let fm = FontManager::new(&assets, "zh");
        let mut drawer = PdfVectorDrawer::new();
        let img = RgbaImage::from_pixel(40, 60, image::Rgba([10, 20, 30, 255]));
        drawer.add_page(
            img.clone(),
            vec![PdfTextItem {
                text: "测试Aa".into(),
                x: 5.0,
                y: 12.0,
                font: "simfang".into(),
                font_size: 10.0,
                color: "#112233".into(),
                border_width: 0,
                border_color: "#000000".into(),
            }],
            PdfRotation::Normal,
        );
        // 第二页：横图右旋（页面宽高交换）
        drawer.add_page(RgbaImage::from_pixel(60, 40, image::Rgba([0, 0, 0, 255])), vec![], PdfRotation::Right);

        let dir = std::env::temp_dir().join("arkham_pdf_test");
        std::fs::create_dir_all(&dir).unwrap();
        let out = dir.join("unit.pdf");
        drawer.save(&fm, &out).unwrap();

        let doc = Document::load(&out).unwrap();
        let pages: Vec<_> = doc.get_pages().into_iter().collect();
        assert_eq!(pages.len(), 2);
        // 第一页 MediaBox 40×60；第二页旋转后 40×60（原图 60×40 交换）
        for (i, (_, page_id)) in pages.iter().enumerate() {
            let page = doc.get_object(*page_id).unwrap().as_dict().unwrap();
            let mb = page.get(b"MediaBox").unwrap().as_array().unwrap();
            let wh: Vec<f64> = mb.iter().map(|o| o.as_float().unwrap() as f64).collect();
            assert_eq!((wh[2], wh[3]), (40.0, 60.0), "第 {} 页尺寸", i + 1);
        }
        // 第一页内容流含 pdf_y = 60 - 12 - 9 = 39 的 Td
        let content = doc.get_page_content(pages[0].1).unwrap();
        let text = String::from_utf8_lossy(&content);
        assert!(text.contains("5 39 Td"), "内容流缺少期望坐标: {text}");
        assert!(text.contains("/Im0 Do"));
    }
}
