//! 字形栅格化：逐行移植 Pillow _imagingft.c 的 raqm 文本管线。
//!
//! 对应关系（行为契约 = fixtures/glyphs 1020 条度量全等 + 渲染图一致）：
//! - PilFont::new      ← getfont（FT_New_Face + FT_Request_Size NOMINAL size*64）
//! - layout            ← text_layout_raqm（raqm: UCS4 → harfbuzz shaping，26.6 度量）
//! - getlength         ← font_getlength（Σ x_advance / 64）
//! - getbbox/getmetrics← bounding_box_and_anchors / PIXEL(ascender|descender)
//! - render_mask       ← font_render 的 L 蒙版路径（getmask2，stroke=0）
//!
//! golden 环境 = Pillow 12.1.1 捆绑 FreeType 2.14.1 + raqm 0.10.3（已实测走
//! raqm 分数 advance 路径，BASIC 布局有 540/1020 条偏差，必须经 raqm）。

use std::ffi::{c_int, c_uint, c_void};
use std::path::Path;

use anyhow::{bail, Context, Result};
use freetype as ft;
use image::GrayImage;

// ============================================
// libraqm FFI（系统 libraqm.so.0，build.rs 建符号链接）
// ============================================

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RaqmGlyph {
    index: c_uint,
    x_advance: c_int,
    y_advance: c_int,
    x_offset: c_int,
    y_offset: c_int,
    cluster: u32,
    ftface: *mut c_void,
}

const RAQM_DIRECTION_DEFAULT: c_int = 0;

extern "C" {
    fn raqm_create() -> *mut c_void;
    fn raqm_destroy(rq: *mut c_void);
    fn raqm_set_text(rq: *mut c_void, text: *const u32, len: usize) -> bool;
    fn raqm_set_par_direction(rq: *mut c_void, dir: c_int) -> bool;
    fn raqm_set_freetype_face(rq: *mut c_void, face: ft::ffi::FT_Face) -> bool;
    fn raqm_layout(rq: *mut c_void) -> bool;
    fn raqm_get_glyphs(rq: *mut c_void, length: *mut usize) -> *mut RaqmGlyph;
}

/// _imagingft.c PIXEL 宏：26.6 定点四舍五入到整像素
#[inline]
fn pixel_26_6(x: i64) -> i64 {
    ((x + 32) & -64) >> 6
}

/// 布局结果（GlyphInfo，26.6 定点）
#[derive(Debug, Clone, Copy)]
pub struct GlyphInfo {
    pub index: u32,
    pub x_advance: i64,
    pub y_advance: i64,
    pub x_offset: i64,
    pub y_offset: i64,
}

/// FreeType 库句柄（全局复用）
pub struct FtLibrary {
    lib: ft::Library,
}

extern "C" {
    fn setlocale(category: c_int, locale: *const std::ffi::c_char) -> *mut std::ffi::c_char;
}

/// glibc LC_CTYPE
const LC_CTYPE: c_int = 0;

impl FtLibrary {
    pub fn new() -> Result<Self> {
        // Python 解释器启动时执行 setlocale(LC_CTYPE, "")，harfbuzz 的默认
        // language（hb_language_get_default）由此而来，影响字体 locl 特性
        // （实测 SourceHan 全角标点在 zh_CN 与 C locale 下 advance 不同）。
        // 跟随环境 = 与旧引擎在同一台机器上的行为完全一致。
        unsafe {
            setlocale(LC_CTYPE, c"".as_ptr());
        }
        Ok(Self { lib: ft::Library::init().context("初始化 FreeType 失败")? })
    }
}

/// ImageFont.FreeTypeFont 对等：FT face + 像素字号
pub struct PilFont {
    face: ft::Face,
    pub size: f64,
}

impl PilFont {
    /// getfont 对等：FT_New_Face + FT_Request_Size(NOMINAL, size*64, 分辨率 0)
    pub fn new(library: &FtLibrary, path: &Path, size: f64) -> Result<Self> {
        let face = library
            .lib
            .new_face(path.as_os_str(), 0)
            .with_context(|| format!("加载字体失败: {}", path.display()))?;
        // C: FT_Long width = size * 64（float→long 截断）
        let width = (size * 64.0) as isize;
        face.set_char_size(width, width, 0, 0)
            .context("FT_Set_Char_Size 失败")?;
        Ok(Self { face, size })
    }

    /// FreeTypeFont.getname()[0] 对等：FT face 的族名
    pub fn family_name(&self) -> Option<String> {
        self.face.family_name()
    }

    /// text_layout_raqm 对等：UCS4 → raqm（fribidi + harfbuzz + FT 度量）
    pub fn layout(&self, text: &str) -> Result<Vec<GlyphInfo>> {
        let ucs4: Vec<u32> = text.chars().map(|c| c as u32).collect();
        if ucs4.is_empty() {
            return Ok(Vec::new());
        }
        unsafe {
            let rq = raqm_create();
            if rq.is_null() {
                bail!("raqm_create() 失败");
            }
            // 确保任何出口都释放 rq
            struct Guard(*mut c_void);
            impl Drop for Guard {
                fn drop(&mut self) {
                    unsafe { raqm_destroy(self.0) }
                }
            }
            let _guard = Guard(rq);

            if !raqm_set_text(rq, ucs4.as_ptr(), ucs4.len()) {
                bail!("raqm_set_text() 失败");
            }
            if !raqm_set_par_direction(rq, RAQM_DIRECTION_DEFAULT) {
                bail!("raqm_set_par_direction() 失败");
            }
            // raqm 只读使用 face（FFI 边界的可变指针转换）
            if !raqm_set_freetype_face(rq, self.face.raw() as *const _ as *mut _) {
                bail!("raqm_set_freetype_face() 失败");
            }
            if !raqm_layout(rq) {
                bail!("raqm_layout() 失败");
            }
            let mut count: usize = 0;
            let glyphs = raqm_get_glyphs(rq, &mut count);
            if glyphs.is_null() {
                bail!("raqm_get_glyphs() 失败");
            }
            let out = std::slice::from_raw_parts(glyphs, count)
                .iter()
                .map(|g| GlyphInfo {
                    index: g.index,
                    x_advance: g.x_advance as i64,
                    y_advance: g.y_advance as i64,
                    x_offset: g.x_offset as i64,
                    y_offset: g.y_offset as i64,
                })
                .collect();
            Ok(out)
        }
    }

    /// FreeTypeFont.getlength 对等：Σ x_advance / 64（保留 1/64 分数精度）
    pub fn getlength(&self, text: &str) -> Result<f64> {
        let glyphs = self.layout(text)?;
        let length: i64 = glyphs.iter().map(|g| g.x_advance).sum();
        Ok(length as f64 / 64.0)
    }

    /// FreeTypeFont.getmetrics 对等：(PIXEL(ascender), -PIXEL(descender))
    pub fn getmetrics(&self) -> (i64, i64) {
        let m = self.face.size_metrics().expect("字号未设置");
        (pixel_26_6(m.ascender), -pixel_26_6(m.descender))
    }

    /// bounding_box_and_anchors 对等（水平方向，anchor 默认 "la"）。
    /// 返回 (width, height, x_offset, y_offset)，全部像素整数。
    fn bounding_box(&self, glyphs: &[GlyphInfo]) -> Result<(i64, i64, i64, i64)> {
        let mut position: i64 = 0;
        let (mut x_min, mut x_max, mut y_min, mut y_max) = (0i64, 0i64, 0i64, 0i64);
        for g in glyphs {
            let px = pixel_26_6(position + g.x_offset);
            let py = pixel_26_6(g.y_offset);
            position += g.x_advance;
            let advanced = pixel_26_6(position);
            if advanced > x_max {
                x_max = advanced;
            }
            self.face
                .load_glyph(g.index as u32, ft::face::LoadFlag::DEFAULT)
                .context("FT_Load_Glyph 失败")?;
            let glyph = self.face.glyph().get_glyph().context("FT_Get_Glyph 失败")?;
            // FT_GLYPH_BBOX_PIXELS：grid-fit 后取整像素
            let bbox = glyph.get_cbox(ft::ffi::FT_GLYPH_BBOX_PIXELS);
            x_max = x_max.max(bbox.xMax as i64 + px);
            x_min = x_min.min(bbox.xMin as i64 + px);
            y_max = y_max.max(bbox.yMax as i64 + py);
            y_min = y_min.min(bbox.yMin as i64 + py);
        }
        // anchor "la"：x_anchor=0，y_anchor=PIXEL(ascender)
        let mut y_anchor = 0i64;
        if !glyphs.is_empty() {
            y_anchor = pixel_26_6(self.face.size_metrics().expect("字号未设置").ascender);
        }
        let width = x_max - x_min;
        let height = y_max - y_min;
        let x_offset = x_min;
        let y_offset = y_anchor - y_max;
        Ok((width, height, x_offset, y_offset))
    }

    /// FreeTypeFont.getbbox 对等（stroke=0）：(left, top, right, bottom)
    pub fn getbbox(&self, text: &str) -> Result<(i64, i64, i64, i64)> {
        let glyphs = self.layout(text)?;
        let (width, height, x_offset, y_offset) = self.bounding_box(&glyphs)?;
        Ok((x_offset, y_offset, x_offset + width, y_offset + height))
    }

    /// font_render 的 L 蒙版路径对等（getmask2，stroke=0，anchor 默认）。
    /// (x_start, y_start) 为 ImageDraw.text 坐标的小数部分。
    /// 返回 (蒙版, x_offset, y_offset)：蒙版应贴在 (int(x)+x_offset, int(y)+y_offset)。
    pub fn render_mask(
        &self,
        text: &str,
        x_start: f64,
        y_start: f64,
    ) -> Result<(GrayImage, i64, i64)> {
        let glyphs = self.layout(text)?;
        let (mut width, mut height, x_offset, y_offset) = self.bounding_box(&glyphs)?;

        // width += ceil(stroke*2 + x_start)（C 中 int += double 截断）
        width += x_start.ceil() as i64;
        height += y_start.ceil() as i64;
        let x_offset = (x_offset as f64).round() as i64;
        let y_offset = (y_offset as f64).round() as i64;

        if glyphs.is_empty() || width <= 0 || height <= 0 {
            return Ok((
                GrayImage::new(width.max(0) as u32, height.max(0) as u32),
                x_offset,
                y_offset,
            ));
        }
        let mut mask = GrayImage::new(width as u32, height as u32);

        // 第一遍：用渲染位图的 bitmap_left/top 求 x_min/y_max（与 font_render 一致）
        let mut x: i64 = 0;
        let (mut x_min, mut y_max) = (0i64, 0i64);
        let render_flags = ft::face::LoadFlag::DEFAULT | ft::face::LoadFlag::RENDER;
        for g in &glyphs {
            let px = pixel_26_6(x + g.x_offset);
            let py = pixel_26_6(g.y_offset);
            self.face.load_glyph(g.index as u32, render_flags).context("FT_Load_Glyph 失败")?;
            let slot = self.face.glyph();
            if slot.bitmap_top() as i64 + py > y_max {
                y_max = slot.bitmap_top() as i64 + py;
            }
            if (slot.bitmap_left() as i64) + px < x_min {
                x_min = slot.bitmap_left() as i64 + px;
            }
            x += g.x_advance;
        }

        // 笔位置回到文本原点（26.6）
        let mut x: i64 = ((-x_min as f64 + x_start) * 64.0).round() as i64;
        let mut y: i64 = ((-y_max as f64 - y_start) * 64.0).round() as i64;

        for g in &glyphs {
            let px = pixel_26_6(x + g.x_offset);
            let py = pixel_26_6(y + g.y_offset);
            self.face.load_glyph(g.index as u32, render_flags).context("FT_Load_Glyph 失败")?;
            let slot = self.face.glyph();
            let bitmap = slot.bitmap();
            let xx = px + slot.bitmap_left() as i64;
            let yy0 = -(py + slot.bitmap_top() as i64);

            if bitmap.rows() > 0
                && !matches!(bitmap.pixel_mode(), Ok(ft::bitmap::PixelMode::Gray))
            {
                bail!("暂不支持的位图模式（仅支持 8bpp 灰度）");
            }

            // 列裁剪后逐行合成
            let buffer = bitmap.buffer();
            let pitch = bitmap.pitch() as i64;
            let bw = bitmap.width() as i64;
            let mut x0 = 0i64;
            let mut x1 = bw;
            if xx < 0 {
                x0 = -xx;
            }
            if xx + x1 > width {
                x1 = width - xx;
            }
            for by in 0..bitmap.rows() as i64 {
                let yy = yy0 + by;
                if yy < 0 || yy >= height {
                    continue;
                }
                let row = &buffer[(by * pitch) as usize..];
                for k in x0..x1 {
                    let src_alpha = row[k as usize] as u32;
                    if src_alpha > 0 {
                        let t = mask.get_pixel_mut((xx + k) as u32, yy as u32);
                        t[0] = if t[0] > 0 {
                            // CLIP8(src + MULDIV255(target, 255-src))
                            let tmp = t[0] as u32 * (255 - src_alpha) + 128;
                            let blended = src_alpha + (((tmp >> 8) + tmp) >> 8);
                            blended.min(255) as u8
                        } else {
                            src_alpha as u8
                        };
                    }
                }
            }
            x += g.x_advance;
            y += g.y_advance;
        }
        Ok((mask, x_offset, y_offset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::fill_mask_l;
    use image::RgbaImage;
    use serde_json::Value;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn 字形夹具度量与渲染全部一致() {
        let manifest: Vec<Value> = serde_json::from_str(
            &std::fs::read_to_string(root().join("fixtures/glyphs/manifest.json")).unwrap(),
        )
        .unwrap();

        let lib = FtLibrary::new().unwrap();
        let mut metric_fail = 0usize;
        let mut render_fail = 0usize;
        let mut first_fails: Vec<String> = Vec::new();
        let mut font_cache: std::collections::HashMap<String, PilFont> =
            std::collections::HashMap::new();

        for e in &manifest {
            let font_name = e["font"].as_str().unwrap();
            let size = e["size"].as_i64().unwrap();
            let text = e["text"].as_str().unwrap();
            let key = format!("{font_name}@{size}");
            let font = font_cache.entry(key.clone()).or_insert_with(|| {
                PilFont::new(&lib, &root().join("assets/fonts").join(font_name), size as f64)
                    .unwrap()
            });

            // 硬门：度量完全一致
            let mut why = String::new();
            let got_len = font.getlength(text).unwrap();
            if got_len != e["getlength"].as_f64().unwrap() {
                why = format!("len {got_len} vs {}", e["getlength"]);
            }
            let bb = font.getbbox(text).unwrap();
            let want_bb: Vec<i64> =
                e["getbbox"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
            if why.is_empty() && [bb.0, bb.1, bb.2, bb.3] != want_bb[..] {
                why = format!("bbox {bb:?} vs {want_bb:?}");
            }
            let (asc, desc) = font.getmetrics();
            let want_m: Vec<i64> = e["ascent_descent"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            if why.is_empty() && [asc, desc] != want_m[..] {
                why = format!("metrics {asc},{desc} vs {want_m:?}");
            }
            if why.is_empty() {
                let per_char: Vec<f64> =
                    text.chars().map(|c| font.getlength(&c.to_string()).unwrap()).collect();
                let want_pc: Vec<f64> = e["per_char_length"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap())
                    .collect();
                if per_char != want_pc {
                    why = "per_char".to_string();
                }
            }
            if !why.is_empty() {
                metric_fail += 1;
                if first_fails.len() < 5 {
                    first_fails.push(format!("{key}/{}: {why}", e["case"].as_str().unwrap()));
                }
                continue;
            }

            // 渲染：ImageDraw.text((10,10)) 在透明底上 fill 黑 → 重建并比较 alpha
            let ref_img =
                image::open(root().join("fixtures/glyphs").join(e["png"].as_str().unwrap()))
                    .unwrap()
                    .to_rgba8();
            let (mask, xo, yo) = font.render_mask(text, 0.0, 0.0).unwrap();
            let mut img = RgbaImage::new(ref_img.width(), ref_img.height());
            fill_mask_l(&mut img, &mask, [0, 0, 0, 255], 10 + xo, 10 + yo);
            let diff =
                img.pixels().zip(ref_img.pixels()).filter(|(a, b)| a[3] != b[3]).count();
            if diff > 0 {
                render_fail += 1;
                if first_fails.len() < 5 {
                    first_fails.push(format!(
                        "{key}/{} 渲染 {diff} 像素不一致",
                        e["case"].as_str().unwrap()
                    ));
                }
            }
        }
        assert!(
            metric_fail == 0 && render_fail == 0,
            "度量失败 {metric_fail} 条，渲染失败 {render_fail} 条（共 {}）；示例：{first_fails:?}",
            manifest.len()
        );
    }
}

#[cfg(test)]
mod fail_dump {
    use super::*;
    use serde_json::Value;
    use std::path::PathBuf;

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// 辅助诊断：打印全部失败条目的分布（cargo test fail_dump -- --ignored --nocapture）
    #[test]
    #[ignore]
    fn 打印失败分布() {
        let manifest: Vec<Value> = serde_json::from_str(
            &std::fs::read_to_string(root().join("fixtures/glyphs/manifest.json")).unwrap(),
        )
        .unwrap();
        let lib = FtLibrary::new().unwrap();
        let mut fonts: std::collections::BTreeMap<String, (usize, usize, usize)> =
            Default::default();
        for e in &manifest {
            let font_name = e["font"].as_str().unwrap();
            let size = e["size"].as_i64().unwrap();
            let text = e["text"].as_str().unwrap();
            let font =
                PilFont::new(&lib, &root().join("assets/fonts").join(font_name), size as f64)
                    .unwrap();
            let entry = fonts.entry(font_name.to_string()).or_default();
            entry.0 += 1;
            let len_ok = font.getlength(text).unwrap() == e["getlength"].as_f64().unwrap();
            let bb = font.getbbox(text).unwrap();
            let want_bb: Vec<i64> =
                e["getbbox"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect();
            let bb_ok = [bb.0, bb.1, bb.2, bb.3] == want_bb[..];
            if !(len_ok && bb_ok) {
                entry.1 += 1;
                continue;
            }
            let ref_img =
                image::open(root().join("fixtures/glyphs").join(e["png"].as_str().unwrap()))
                    .unwrap()
                    .to_rgba8();
            let (mask, xo, yo) = font.render_mask(text, 0.0, 0.0).unwrap();
            let mut img = image::RgbaImage::new(ref_img.width(), ref_img.height());
            crate::effects::fill_mask_l(&mut img, &mask, [0, 0, 0, 255], 10 + xo, 10 + yo);
            let max_d = img
                .pixels()
                .zip(ref_img.pixels())
                .map(|(a, b)| (a[3] as i32 - b[3] as i32).abs())
                .max()
                .unwrap_or(0);
            if max_d > 0 {
                entry.2 += 1;
                println!("  渲染差: {font_name}@{size}/{} 最大差 {max_d}", e["case"].as_str().unwrap());
            }
        }
        println!("字体: 总数 / 度量失败 / 渲染失败");
        for (f, (n, m, r)) in &fonts {
            if *m > 0 || *r > 0 {
                println!("{f}: {n} / {m} / {r}");
            }
        }
    }
}
