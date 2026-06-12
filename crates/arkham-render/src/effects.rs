//! 文字特效层：逐行移植 enhanced_draw.py 的 PIL 回退路径（golden 环境无 OpenCV）。
//!
//! 对应关系（行为契约 = fixtures/effects 逐像素相等）：
//! - expand_mask          ← MaxFilter(3) × n 次迭代（3×3 窗口最大值，边界夹紧）
//! - gaussian_blur_*      ← BoxBlur.c（3 趟滑动盒滤波 + Gwosdek 半径公式，24 位定点权重）
//! - paste_color_mask_l   ← Paste.c paste_mask_L（四通道统一 BLEND，无 alpha 特判）
//! - fill_mask_l          ← Paste.c fill_mask_L（ImageDraw 文字/位图合成，目标 alpha=0 特判）
//! - lighter_*            ← ImageChops.lighter（逐通道 max）
//! - Stroke/Shadow/Glow/EnhancedDraw ← enhanced_draw.py 同名类

use anyhow::{bail, Context, Result};
use image::{GrayImage, RgbaImage};
use serde_json::Value;

use crate::compose::{alpha_composite, blend};

// ===== 蒙版膨胀（PIL MaxFilter(3) 迭代）=====

/// MaxFilter(3) 单趟：3×3 窗口最大值，窗口越界部分夹紧到图内
/// （PIL 先 expand 复制边缘再滤波，对 max 等价于夹紧窗口）
fn max_filter3(src: &GrayImage) -> GrayImage {
    let (w, h) = src.dimensions();
    let mut out = GrayImage::new(w, h);
    for y in 0..h {
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(h - 1);
        for x in 0..w {
            let x0 = x.saturating_sub(1);
            let x1 = (x + 1).min(w - 1);
            let mut m = 0u8;
            for yy in y0..=y1 {
                for xx in x0..=x1 {
                    m = m.max(src.get_pixel(xx, yy)[0]);
                }
            }
            out.put_pixel(x, y, image::Luma([m]));
        }
    }
    out
}

/// enhanced_draw._expand_mask_fast PIL 回退路径：MaxFilter(3) 迭代 size 次
pub fn expand_mask(mask: &GrayImage, size: i64) -> GrayImage {
    if size <= 0 {
        return mask.clone();
    }
    let mut cur = mask.clone();
    for _ in 0..size {
        cur = max_filter3(&cur);
    }
    cur
}

// ===== 盒滤波 / 高斯模糊（BoxBlur.c）=====

/// ImagingLineBoxBlur8：单通道一行的滑动盒滤波（u32 回绕运算与 C 无符号一致）
fn line_box_blur8(
    line_out: &mut [u8],
    line_in: &[u8],
    radius: i32,
    edge_a: i32,
    edge_b: i32,
    ww: u32,
    fw: u32,
) {
    let lastx = line_in.len() as i32 - 1;
    let pix = |i: i32| line_in[i as usize] as u32;
    let save = |bulk: u32| ((bulk.wrapping_add(1 << 23)) >> 24) as u8;

    // 计算 x=-1 处的累加器：[-radius-1, -1] 取首像素，越过右端取尾像素
    let mut acc: u32 = pix(0).wrapping_mul((radius + 1) as u32);
    for x in 0..(edge_a - 1) {
        acc = acc.wrapping_add(pix(x));
    }
    acc = acc.wrapping_add(pix(lastx).wrapping_mul((radius - edge_a + 1) as u32));

    let mut move_acc = |acc: &mut u32, subtract: i32, add: i32| {
        *acc = acc.wrapping_add(pix(add)).wrapping_sub(pix(subtract));
    };
    let add_far =
        |acc: u32, left: i32, right: i32| acc.wrapping_mul(ww).wrapping_add((pix(left) + pix(right)).wrapping_mul(fw));

    if edge_a <= edge_b {
        for x in 0..edge_a {
            move_acc(&mut acc, 0, x + radius);
            line_out[x as usize] = save(add_far(acc, 0, x + radius + 1));
        }
        for x in edge_a..edge_b {
            move_acc(&mut acc, x - radius - 1, x + radius);
            line_out[x as usize] = save(add_far(acc, x - radius - 1, x + radius + 1));
        }
        for x in edge_b..=lastx {
            move_acc(&mut acc, x - radius - 1, lastx);
            line_out[x as usize] = save(add_far(acc, x - radius - 1, lastx));
        }
    } else {
        for x in 0..edge_b {
            move_acc(&mut acc, 0, x + radius);
            line_out[x as usize] = save(add_far(acc, 0, x + radius + 1));
        }
        for x in edge_b..edge_a {
            move_acc(&mut acc, 0, lastx);
            line_out[x as usize] = save(add_far(acc, 0, lastx));
        }
        for x in edge_a..=lastx {
            move_acc(&mut acc, x - radius - 1, lastx);
            line_out[x as usize] = save(add_far(acc, x - radius - 1, lastx));
        }
    }
}

/// ImagingHorizontalBoxBlur 单平面版：对每行做一趟水平盒滤波（就地）
fn horizontal_box_blur_plane(plane: &mut [u8], w: usize, h: usize, float_radius: f32) {
    let radius = float_radius as i32;
    // C: ww = (UINT32)(1<<24) / float → float 除法后截断
    let ww = ((1u32 << 24) as f32 / (float_radius * 2.0 + 1.0)) as u32;
    let fw = ((1u32 << 24) - (radius as u32 * 2 + 1) * ww) / 2;
    let edge_a = (radius + 1).min(w as i32);
    let edge_b = (w as i32 - radius - 1).max(0);

    let mut line = vec![0u8; w];
    for y in 0..h {
        let row = &mut plane[y * w..(y + 1) * w];
        line.copy_from_slice(row);
        line_box_blur8(row, &line, radius, edge_a, edge_b, ww, fw);
    }
}

/// 平面转置（ImagingTranspose）
fn transpose_plane(plane: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            out[x * h + y] = plane[y * w + x];
        }
    }
    out
}

/// ImagingBoxBlur 单平面版：水平 n 趟 → 转置 → 水平 n 趟 → 转置回
fn box_blur_plane(plane: &mut Vec<u8>, w: usize, h: usize, xradius: f32, yradius: f32, n: i32) {
    if w == 0 || h == 0 {
        return;
    }
    if xradius != 0.0 {
        for _ in 0..n {
            horizontal_box_blur_plane(plane, w, h, xradius);
        }
    }
    if yradius != 0.0 {
        let mut t = transpose_plane(plane, w, h);
        for _ in 0..n {
            horizontal_box_blur_plane(&mut t, h, w, yradius);
        }
        *plane = transpose_plane(&t, h, w);
    }
}

/// BoxBlur.c _gaussian_blur_radius：Gwosdek 公式，f32/f64 混合精度与 C 一致
fn gaussian_blur_box_radius(radius: f32, passes: i32) -> f32 {
    let sigma2: f32 = radius * radius / passes as f32;
    let l_box: f32 = (12.0_f64 * sigma2 as f64 + 1.0).sqrt() as f32;
    let l: f32 = ((l_box as f64 - 1.0) / 2.0).floor() as f32;
    let mut a: f32 = (2.0 * l + 1.0) * (l * (l + 1.0) - 3.0 * sigma2);
    a /= 6.0 * (sigma2 - (l + 1.0) * (l + 1.0));
    l + a
}

/// PIL ImageFilter.GaussianBlur 对等（L 模式）：radius=0 原样返回，否则 3 趟盒滤波
pub fn gaussian_blur_gray(src: &GrayImage, radius: f32) -> GrayImage {
    if radius == 0.0 {
        return src.clone();
    }
    let (w, h) = (src.width() as usize, src.height() as usize);
    let r = gaussian_blur_box_radius(radius, 3);
    let mut plane = src.as_raw().clone();
    box_blur_plane(&mut plane, w, h, r, r, 3);
    GrayImage::from_raw(w as u32, h as u32, plane).unwrap()
}

/// PIL ImageFilter.GaussianBlur 对等（RGBA 模式）：四通道独立滤波（C 为交错存储，数值等价）
pub fn gaussian_blur_rgba(src: &RgbaImage, radius: f32) -> RgbaImage {
    if radius == 0.0 {
        return src.clone();
    }
    let (w, h) = (src.width() as usize, src.height() as usize);
    let r = gaussian_blur_box_radius(radius, 3);
    let raw = src.as_raw();
    let mut planes: Vec<Vec<u8>> = (0..4)
        .map(|c| raw.iter().skip(c).step_by(4).copied().collect())
        .collect();
    for plane in planes.iter_mut() {
        box_blur_plane(plane, w, h, r, r, 3);
    }
    let mut out = vec![0u8; raw.len()];
    for (c, plane) in planes.iter().enumerate() {
        for (i, v) in plane.iter().enumerate() {
            out[i * 4 + c] = *v;
        }
    }
    RgbaImage::from_raw(w as u32, h as u32, out).unwrap()
}

// ===== 图层合并原语 =====

/// ImageChops.lighter（L 模式）：逐像素 max
pub fn lighter_gray(a: &GrayImage, b: &GrayImage) -> GrayImage {
    assert_eq!(a.dimensions(), b.dimensions(), "lighter 尺寸必须一致");
    let mut out = a.clone();
    for (o, p) in out.pixels_mut().zip(b.pixels()) {
        o[0] = o[0].max(p[0]);
    }
    out
}

/// ImageChops.lighter（RGBA 模式）：逐通道 max
pub fn lighter_rgba(a: &RgbaImage, b: &RgbaImage) -> RgbaImage {
    assert_eq!(a.dimensions(), b.dimensions(), "lighter 尺寸必须一致");
    let mut out = a.clone();
    for (o, p) in out.pixels_mut().zip(b.pixels()) {
        for c in 0..4 {
            o[c] = o[c].max(p[c]);
        }
    }
    out
}

/// layer.paste(纯色图, (0,0), L 蒙版) 对等：Paste.c paste_mask_L
/// 四通道（含 alpha）统一 BLEND(mask, out, color)，蒙版与图层同尺寸
pub fn paste_color_mask_l(layer: &mut RgbaImage, color: [u8; 4], mask: &GrayImage) {
    assert_eq!(layer.dimensions(), mask.dimensions(), "paste 蒙版尺寸必须一致");
    for (p, m) in layer.pixels_mut().zip(mask.pixels()) {
        let mv = m[0];
        for c in 0..4 {
            p[c] = blend(mv, p[c], color[c]);
        }
    }
}

/// ImageDraw 文字/位图合成对等：Paste.c fill_mask_L 的 RGBA 分支。
/// 非 alpha 通道在目标 alpha=0 时蒙版强制取 255（C 整数除法 (255-out[3])/255 仅此时为 1），
/// 即透明像素的 RGB 直接取墨色；alpha 通道始终用原始蒙版 BLEND。
/// (x, y) 为蒙版粘贴位置，越界部分裁剪。
pub fn fill_mask_l(layer: &mut RgbaImage, mask: &GrayImage, ink: [u8; 4], x: i64, y: i64) {
    let (lw, lh) = (layer.width() as i64, layer.height() as i64);
    let (mw, mh) = (mask.width() as i64, mask.height() as i64);
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + mw).min(lw);
    let dy1 = (y + mh).min(lh);
    if dx0 >= dx1 || dy0 >= dy1 {
        return;
    }
    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let mv = mask.get_pixel((dx - x) as u32, (dy - y) as u32)[0];
            let p = layer.get_pixel_mut(dx as u32, dy as u32);
            let out_a = p[3];
            for c in 0..4 {
                let mut channel_mask = mv;
                if c != 3 && channel_mask != 0 && out_a == 0 {
                    channel_mask = 255;
                }
                p[c] = blend(channel_mask, p[c], ink[c]);
            }
        }
    }
}

/// L 模式图上的 ImageDraw 位图合成对等：Paste.c fill_mask_L 单通道分支。
/// mask_draw.text(pos, text, fill=255) 即此路径（把字形蒙版画进合并大蒙版）。
/// (x, y) 为蒙版粘贴位置，越界部分裁剪。
pub fn fill_mask_l_gray(layer: &mut GrayImage, mask: &GrayImage, ink: u8, x: i64, y: i64) {
    let (lw, lh) = (layer.width() as i64, layer.height() as i64);
    let (mw, mh) = (mask.width() as i64, mask.height() as i64);
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + mw).min(lw);
    let dy1 = (y + mh).min(lh);
    if dx0 >= dx1 || dy0 >= dy1 {
        return;
    }
    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let mv = mask.get_pixel((dx - x) as u32, (dy - y) as u32)[0];
            let p = layer.get_pixel_mut(dx as u32, dy as u32);
            p[0] = blend(mv, p[0], ink);
        }
    }
}

// ===== Python 数值行为辅助 =====

/// Python int(a * b / c)：真除法后向零截断（操作数非负时等价 floor）
fn py_int_muldiv(a: i64, b: i64, c: i64) -> i64 {
    ((a * b) as f64 / c as f64) as i64
}

// ===== 三种特效（enhanced_draw.py 同名类，use_opencv=False 路径）=====

/// StrokeEffect：硬描边
#[derive(Debug, Clone, PartialEq)]
pub struct StrokeEffect {
    pub size: i64,
    /// 已换算为 0-255（构造时 int(opacity*255/100)）
    pub opacity: u8,
    pub color: [u8; 3],
}

impl StrokeEffect {
    pub fn new(size: i64, opacity_percent: i64, color: [u8; 3]) -> Self {
        Self { size, opacity: py_int_muldiv(opacity_percent, 255, 100) as u8, color }
    }

    pub fn apply(&self, image: &RgbaImage, mask: &GrayImage) -> RgbaImage {
        let mut stroke_layer = RgbaImage::new(image.width(), image.height());
        let expanded = expand_mask(mask, self.size);
        let c = [self.color[0], self.color[1], self.color[2], self.opacity];
        paste_color_mask_l(&mut stroke_layer, c, &expanded);
        alpha_composite(image, &stroke_layer)
    }
}

/// ShadowEffect：投影（软描边）
#[derive(Debug, Clone, PartialEq)]
pub struct ShadowEffect {
    pub size: i64,
    pub spread: i64,
    /// 已换算为 0-255
    pub opacity: i64,
    pub color: [u8; 3],
}

impl ShadowEffect {
    pub fn new(size: i64, spread: i64, opacity_percent: i64, color: [u8; 3]) -> Self {
        Self { size, spread, opacity: py_int_muldiv(opacity_percent, 255, 100), color }
    }

    pub fn apply(&self, image: &RgbaImage, mask: &GrayImage) -> RgbaImage {
        let mut working = mask.clone();
        if self.spread > 0 && self.size > 0 {
            let spread_pixels = py_int_muldiv(self.size, self.spread, 100).max(1);
            working = expand_mask(&working, spread_pixels);
        }
        // 阴影增强：min(255, int(opacity * 2.2))
        let enhanced_opacity = ((self.opacity as f64 * 2.2) as i64).min(255) as u8;
        let mut shadow_layer = RgbaImage::new(image.width(), image.height());
        let c = [self.color[0], self.color[1], self.color[2], enhanced_opacity];
        paste_color_mask_l(&mut shadow_layer, c, &working);
        if self.size > 0 {
            let blur_radius = self.size as f32 / 2.0;
            shadow_layer = gaussian_blur_rgba(&shadow_layer, blur_radius);
        }
        alpha_composite(image, &shadow_layer)
    }
}

/// OuterGlowEffect：外发光（spread 控制硬边/模糊比例）
#[derive(Debug, Clone, PartialEq)]
pub struct OuterGlowEffect {
    pub size: i64,
    pub spread: i64,
    /// 已换算为 0-255
    pub opacity: u8,
    pub color: [u8; 3],
}

impl OuterGlowEffect {
    pub fn new(size: i64, spread: i64, opacity_percent: i64, color: [u8; 3]) -> Self {
        Self { size, spread, opacity: py_int_muldiv(opacity_percent, 255, 100) as u8, color }
    }

    pub fn apply(&self, image: &RgbaImage, mask: &GrayImage) -> RgbaImage {
        // 第一步：完全扩展 size 像素
        let full_expanded = expand_mask(mask, self.size);

        // 第二步：按 spread 求最终蒙版
        let final_mask = if self.spread == 100 {
            full_expanded
        } else if self.spread == 0 {
            gaussian_blur_gray(&full_expanded, self.size as f32)
        } else {
            let hard_px = py_int_muldiv(self.size, self.spread, 100);
            let hard = expand_mask(mask, hard_px);
            let blur_radius = self.size - hard_px;
            let blurred = if blur_radius > 0 {
                gaussian_blur_gray(&full_expanded, blur_radius as f32)
            } else {
                full_expanded
            };
            // 硬边区域保持 100%，外围用模糊渐变
            lighter_gray(&hard, &blurred)
        };

        let mut glow_layer = RgbaImage::new(image.width(), image.height());
        let c = [self.color[0], self.color[1], self.color[2], self.opacity];
        paste_color_mask_l(&mut glow_layer, c, &final_mask);
        alpha_composite(image, &glow_layer)
    }
}

/// 特效配置（与旧实现的字典形式一一对应，type: stroke/shadow/glow）
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Stroke(StrokeEffect),
    Shadow(ShadowEffect),
    Glow(OuterGlowEffect),
}

/// dict.get 风格读取整数（JSON 数字可能是浮点，按 Python int() 截断）
fn cfg_i64(cfg: &Value, key: &str) -> Result<i64> {
    let v = cfg.get(key).with_context(|| format!("特效配置缺少字段: {key}"))?;
    if let Some(i) = v.as_i64() {
        Ok(i)
    } else if let Some(f) = v.as_f64() {
        Ok(f as i64)
    } else {
        bail!("特效字段 {key} 不是数字")
    }
}

/// 读取 RGB 颜色（JSON 数组形式）
fn cfg_color(cfg: &Value) -> Result<[u8; 3]> {
    let arr = cfg
        .get("color")
        .and_then(|v| v.as_array())
        .context("特效配置缺少 color 数组")?;
    if arr.len() < 3 {
        bail!("color 数组长度不足 3");
    }
    let mut c = [0u8; 3];
    for (i, v) in arr.iter().take(3).enumerate() {
        c[i] = v.as_i64().context("color 分量不是整数")? as u8;
    }
    Ok(c)
}

impl Effect {
    /// EnhancedDraw._create_effect 对等：按配置字典构造特效
    pub fn from_config(cfg: &Value) -> Result<Self> {
        let ty = cfg
            .get("type")
            .and_then(|v| v.as_str())
            .context("特效配置必须包含 type 字段")?;
        match ty {
            "stroke" => Ok(Effect::Stroke(StrokeEffect::new(
                cfg_i64(cfg, "size")?,
                cfg_i64(cfg, "opacity")?,
                cfg_color(cfg)?,
            ))),
            "shadow" => Ok(Effect::Shadow(ShadowEffect::new(
                cfg_i64(cfg, "size")?,
                cfg_i64(cfg, "spread")?,
                cfg_i64(cfg, "opacity")?,
                cfg_color(cfg)?,
            ))),
            "glow" => Ok(Effect::Glow(OuterGlowEffect::new(
                cfg_i64(cfg, "size")?,
                cfg_i64(cfg, "spread")?,
                cfg_i64(cfg, "opacity")?,
                cfg_color(cfg)?,
            ))),
            other => bail!("不支持的特效类型: {other}"),
        }
    }

    pub fn apply(&self, image: &RgbaImage, mask: &GrayImage) -> RgbaImage {
        match self {
            Effect::Stroke(e) => e.apply(image, mask),
            Effect::Shadow(e) => e.apply(image, mask),
            Effect::Glow(e) => e.apply(image, mask),
        }
    }
}

// ===== EnhancedDraw（图层复用 + 延迟合成）=====

/// EnhancedDraw 对等：特效层/文字层缓存，get_image 时一次性合成。
/// 与 Python 版的差异仅在蒙版来源：Python 由 ImageDraw.text 现场栅格化，
/// Rust 版由调用方（rich_text/raster）先生成整幅 L 蒙版后传入。
pub struct EnhancedDraw {
    pub image: RgbaImage,
    effect_layer: RgbaImage,
    text_layer: RgbaImage,
}

impl EnhancedDraw {
    pub fn new(image: RgbaImage) -> Self {
        let (w, h) = image.dimensions();
        Self {
            image,
            effect_layer: RgbaImage::new(w, h),
            text_layer: RgbaImage::new(w, h),
        }
    }

    /// text() 对等：mask 为与画布同尺寸的整幅文字蒙版。
    /// fill 为 RGB 或 RGBA；opacity 0-100。
    pub fn draw_mask(&mut self, mask: &GrayImage, fill: &[u8], opacity: i64, effects: &[Effect]) {
        self.apply_effects(mask, effects);
        self.draw_text_mask(mask, fill, opacity, 0, 0);
    }

    /// text_batch() 的特效阶段对等：各特效独立成层后 lighter 合并，避免透明度叠加。
    /// mask 为该批次合并后的整幅蒙版（特效按组只计算一次）。
    pub fn apply_effects(&mut self, mask: &GrayImage, effects: &[Effect]) {
        for effect in effects {
            let temp = RgbaImage::new(self.image.width(), self.image.height());
            let temp = effect.apply(&temp, mask);
            self.effect_layer = lighter_rgba(&self.effect_layer, &temp);
        }
    }

    /// text_batch() 的文字阶段对等：text_draw.text(pos, text, fill=RGBA) 到文字缓存层。
    /// mask 为单条文本的局部蒙版，(x, y) 为粘贴位置。
    pub fn draw_text_mask(&mut self, mask: &GrayImage, fill: &[u8], opacity: i64, x: i64, y: i64) {
        // 文字颜色：RGB 用 int(opacity*255/100)，RGBA 用 int(fill_a*opacity/100)
        let ink = if fill.len() == 3 {
            [fill[0], fill[1], fill[2], py_int_muldiv(opacity, 255, 100) as u8]
        } else {
            [
                fill[0],
                fill[1],
                fill[2],
                py_int_muldiv(fill[3] as i64, opacity, 100) as u8,
            ]
        };
        fill_mask_l(&mut self.text_layer, mask, ink, x, y);
    }

    /// get_image() 对等：背景 → 特效层 → 文字层依次 alpha 合成，清空缓存层
    pub fn get_image(&mut self) -> RgbaImage {
        let result = alpha_composite(&self.image, &self.effect_layer);
        self.image = alpha_composite(&result, &self.text_layer);
        let (w, h) = self.image.dimensions();
        self.effect_layer = RgbaImage::new(w, h);
        self.text_layer = RgbaImage::new(w, h);
        self.image.clone()
    }

    /// reset() 对等：放弃未合成的缓存层
    pub fn reset(&mut self) {
        let (w, h) = self.image.dimensions();
        self.effect_layer = RgbaImage::new(w, h);
        self.text_layer = RgbaImage::new(w, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/effects")
    }

    fn load_rgba(name: &str) -> RgbaImage {
        image::open(fixtures_dir().join(name)).unwrap().to_rgba8()
    }

    fn load_gray(name: &str) -> GrayImage {
        // L 模式 PNG 直接读为灰度（不能经 RGB 转换引入权重）
        image::open(fixtures_dir().join(name)).unwrap().to_luma8()
    }

    /// 逐像素断言（输出差异统计便于定位）
    fn assert_rgba_eq(got: &RgbaImage, want: &RgbaImage, name: &str) {
        assert_eq!(got.dimensions(), want.dimensions(), "{name} 尺寸不一致");
        let mut diff = 0usize;
        let mut max_d = 0i32;
        for (a, b) in got.pixels().zip(want.pixels()) {
            for c in 0..4 {
                let d = (a[c] as i32 - b[c] as i32).abs();
                if d > 0 {
                    diff += 1;
                    max_d = max_d.max(d);
                }
            }
        }
        assert_eq!(diff, 0, "{name}: {diff} 个通道值不一致，最大偏差 {max_d}");
    }

    fn assert_gray_eq(got: &GrayImage, want: &GrayImage, name: &str) {
        assert_eq!(got.dimensions(), want.dimensions(), "{name} 尺寸不一致");
        let mut diff = 0usize;
        let mut max_d = 0i32;
        for (a, b) in got.pixels().zip(want.pixels()) {
            let d = (a[0] as i32 - b[0] as i32).abs();
            if d > 0 {
                diff += 1;
                max_d = max_d.max(d);
            }
        }
        assert_eq!(diff, 0, "{name}: {diff} 个像素不一致，最大偏差 {max_d}");
    }

    fn manifest() -> Vec<Value> {
        let data = std::fs::read_to_string(fixtures_dir().join("manifest.json")).unwrap();
        serde_json::from_str(&data).unwrap()
    }

    #[test]
    fn 特效夹具全部逐像素一致() {
        let cases = manifest();
        assert!(!cases.is_empty(), "夹具清单为空");
        for case in &cases {
            let name = case["name"].as_str().unwrap();
            let op = case["op"].as_str().unwrap();
            let params = &case["params"];
            let inputs = &case["inputs"];
            let out_name = case["output"].as_str().unwrap();
            match op {
                "gaussian_blur_l" => {
                    let src = load_gray(inputs["src"].as_str().unwrap());
                    let got = gaussian_blur_gray(&src, params["radius"].as_f64().unwrap() as f32);
                    assert_gray_eq(&got, &load_gray(out_name), name);
                }
                "gaussian_blur_rgba" => {
                    let src = load_rgba(inputs["src"].as_str().unwrap());
                    let got = gaussian_blur_rgba(&src, params["radius"].as_f64().unwrap() as f32);
                    assert_rgba_eq(&got, &load_rgba(out_name), name);
                }
                "max_expand" => {
                    let src = load_gray(inputs["src"].as_str().unwrap());
                    let got = expand_mask(&src, params["size"].as_i64().unwrap());
                    assert_gray_eq(&got, &load_gray(out_name), name);
                }
                "lighter" => {
                    let a = load_rgba(inputs["a"].as_str().unwrap());
                    let b = load_rgba(inputs["b"].as_str().unwrap());
                    assert_rgba_eq(&lighter_rgba(&a, &b), &load_rgba(out_name), name);
                }
                "fill_mask_l" => {
                    let mask = load_gray(inputs["mask"].as_str().unwrap());
                    let mut layer = match inputs.get("bg").and_then(|v| v.as_str()) {
                        Some(bg) => load_rgba(bg),
                        None => RgbaImage::new(mask.width(), mask.height()),
                    };
                    let ink = [
                        params["r"].as_i64().unwrap() as u8,
                        params["g"].as_i64().unwrap() as u8,
                        params["b"].as_i64().unwrap() as u8,
                        params["a"].as_i64().unwrap() as u8,
                    ];
                    fill_mask_l(&mut layer, &mask, ink, 0, 0);
                    assert_rgba_eq(&layer, &load_rgba(out_name), name);
                }
                "stroke" | "shadow" | "glow" => {
                    let base = load_rgba(inputs["base"].as_str().unwrap());
                    let mask = load_gray(inputs["mask"].as_str().unwrap());
                    let mut cfg = params.clone();
                    cfg["type"] = Value::String(op.to_string());
                    let effect = Effect::from_config(&cfg).unwrap();
                    let got = effect.apply(&base, &mask);
                    assert_rgba_eq(&got, &load_rgba(out_name), name);
                }
                other => panic!("未知夹具操作: {other}"),
            }
        }
    }

    #[test]
    fn enhanced_draw_合成语义() {
        // 透明底上画蒙版：fill_mask_L 特判使 RGB 直取墨色、alpha 为覆盖率
        let mut mask = GrayImage::new(8, 8);
        mask.put_pixel(2, 2, image::Luma([200]));
        mask.put_pixel(3, 3, image::Luma([255]));
        let base = RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 255]));
        let mut drawer = EnhancedDraw::new(base);
        drawer.draw_mask(&mask, &[250, 100, 50], 100, &[]);
        let out = drawer.get_image();
        // 全覆盖像素：完全是墨色
        assert_eq!(out.get_pixel(3, 3).0, [250, 100, 50, 255]);
        // 半覆盖像素：alpha_composite(底, [墨色, 200]) 的结果
        let mut text_layer = RgbaImage::new(8, 8);
        fill_mask_l(&mut text_layer, &mask, [250, 100, 50, 255], 0, 0);
        assert_eq!(text_layer.get_pixel(2, 2).0, [250, 100, 50, 200]);
        // reset 后不再有未合成内容
        drawer.draw_mask(&mask, &[1, 2, 3], 100, &[]);
        drawer.reset();
        let again = drawer.get_image();
        assert_eq!(again.get_pixel(3, 3).0, [250, 100, 50, 255]);
    }

    #[test]
    fn 特效配置解析错误() {
        assert!(Effect::from_config(&serde_json::json!({"size": 2})).is_err());
        assert!(Effect::from_config(&serde_json::json!({"type": "unknown"})).is_err());
        assert!(Effect::from_config(
            &serde_json::json!({"type": "stroke", "size": 2, "opacity": 50})
        )
        .is_err());
    }
}
