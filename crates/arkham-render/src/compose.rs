//! 图像操作对等层：逐行移植 Pillow 12.1.1 C 实现（src/libImaging/）。
//!
//! 对应关系（行为契约 = fixtures/image_ops 逐像素相等）：
//! - resize_lanczos  ← Resample.c（PRECISION_BITS=22 定点两趟卷积，先水平后垂直）
//! - paste_masked    ← Paste.c paste_mask_RGBA（BLEND/DIV255 宏，四通道含 alpha）
//! - alpha_composite ← AlphaComposite.c（7 位精度整数路径）
//! - rotate_expand   ← Image.py rotate 矩阵 + Geometry.c affine_fixed（16.16 定点）
//!                     90/180/270 走 transpose 快速路径
//! - crop / to_gray  ← Crop.c / Convert.c L24 宏

use image::{GrayImage, RgbaImage};

/// Resample.c PRECISION_BITS
const PRECISION_BITS: i32 = 32 - 8 - 2;

/// Resample.c clip8：查表语义等价于移位后夹紧 0..255
#[inline]
fn clip8(ss: i32) -> u8 {
    (ss >> PRECISION_BITS).clamp(0, 255) as u8
}

/// 重采样滤波核（Resample.c 的 LANCZOS/BICUBIC/BILINEAR）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResampleFilter {
    Lanczos,
    Bicubic,
    Bilinear,
}

impl ResampleFilter {
    fn support(self) -> f64 {
        match self {
            ResampleFilter::Lanczos => 3.0,
            ResampleFilter::Bicubic => 2.0,
            ResampleFilter::Bilinear => 1.0,
        }
    }

    fn eval(self, x: f64) -> f64 {
        match self {
            ResampleFilter::Lanczos => lanczos_filter(x),
            ResampleFilter::Bicubic => bicubic_filter(x),
            ResampleFilter::Bilinear => bilinear_filter(x),
        }
    }
}

/// lanczos 滤波核（support=3.0）
fn lanczos_filter(x: f64) -> f64 {
    fn sinc(x: f64) -> f64 {
        if x == 0.0 {
            1.0
        } else {
            let x = x * std::f64::consts::PI;
            x.sin() / x
        }
    }
    if (-3.0..3.0).contains(&x) {
        sinc(x) * sinc(x / 3.0)
    } else {
        0.0
    }
}

/// bicubic 滤波核（Keys a=-0.5，support=2.0）
fn bicubic_filter(x: f64) -> f64 {
    const A: f64 = -0.5;
    let x = x.abs();
    if x < 1.0 {
        ((A + 2.0) * x - (A + 3.0)) * x * x + 1.0
    } else if x < 2.0 {
        (((x - 5.0) * x + 8.0) * x - 4.0) * A
    } else {
        0.0
    }
}

/// bilinear 滤波核（support=1.0）
fn bilinear_filter(x: f64) -> f64 {
    let x = x.abs();
    if x < 1.0 {
        1.0 - x
    } else {
        0.0
    }
}

/// Resample.c precompute_coeffs：返回 (ksize, bounds[(xmin,xmax)], 系数)
fn precompute_coeffs(
    in_size: i32,
    in0: f64,
    in1: f64,
    out_size: i32,
    filter: ResampleFilter,
) -> (usize, Vec<(i32, i32)>, Vec<f64>) {
    let support_base: f64 = filter.support();
    let scale = (in1 - in0) / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = support_base * filterscale;
    let ksize = (support.ceil() as usize) * 2 + 1;

    let mut kk = vec![0.0f64; out_size as usize * ksize];
    let mut bounds = Vec::with_capacity(out_size as usize);

    for xx in 0..out_size {
        let center = in0 + (xx as f64 + 0.5) * scale;
        let ss = 1.0 / filterscale;
        let mut xmin = (center - support + 0.5) as i32;
        if xmin < 0 {
            xmin = 0;
        }
        let mut xmax = (center + support + 0.5) as i32;
        if xmax > in_size {
            xmax = in_size;
        }
        xmax -= xmin;

        let k = &mut kk[xx as usize * ksize..(xx as usize + 1) * ksize];
        let mut ww = 0.0;
        for x in 0..xmax {
            let w = filter.eval(((x + xmin) as f64 - center + 0.5) * ss);
            k[x as usize] = w;
            ww += w;
        }
        for x in 0..xmax {
            if ww != 0.0 {
                k[x as usize] /= ww;
            }
        }
        bounds.push((xmin, xmax));
    }
    (ksize, bounds, kk)
}

/// Resample.c normalize_coeffs_8bpc：浮点系数转定点
fn normalize_coeffs_8bpc(kk: &[f64]) -> Vec<i32> {
    kk.iter()
        .map(|&w| {
            if w < 0.0 {
                (-0.5 + w * (1 << PRECISION_BITS) as f64) as i32
            } else {
                (0.5 + w * (1 << PRECISION_BITS) as f64) as i32
            }
        })
        .collect()
}

/// 水平趟（RGBA 四通道）
fn resample_horizontal(src: &RgbaImage, out_w: i32, ksize: usize, bounds: &[(i32, i32)], kk: &[i32]) -> RgbaImage {
    let h = src.height() as i32;
    let mut out = RgbaImage::new(out_w as u32, h as u32);
    for yy in 0..h {
        for xx in 0..out_w {
            let (xmin, xmax) = bounds[xx as usize];
            let k = &kk[xx as usize * ksize..];
            let init = 1i32 << (PRECISION_BITS - 1);
            let (mut s0, mut s1, mut s2, mut s3) = (init, init, init, init);
            for x in 0..xmax {
                let p = src.get_pixel((x + xmin) as u32, yy as u32);
                let c = k[x as usize];
                s0 += p[0] as i32 * c;
                s1 += p[1] as i32 * c;
                s2 += p[2] as i32 * c;
                s3 += p[3] as i32 * c;
            }
            out.put_pixel(xx as u32, yy as u32, image::Rgba([clip8(s0), clip8(s1), clip8(s2), clip8(s3)]));
        }
    }
    out
}

/// 垂直趟（RGBA 四通道）
fn resample_vertical(src: &RgbaImage, out_h: i32, ksize: usize, bounds: &[(i32, i32)], kk: &[i32]) -> RgbaImage {
    let w = src.width() as i32;
    let mut out = RgbaImage::new(w as u32, out_h as u32);
    for yy in 0..out_h {
        let (ymin, ymax) = bounds[yy as usize];
        let k = &kk[yy as usize * ksize..];
        for xx in 0..w {
            let init = 1i32 << (PRECISION_BITS - 1);
            let (mut s0, mut s1, mut s2, mut s3) = (init, init, init, init);
            for y in 0..ymax {
                let p = src.get_pixel(xx as u32, (y + ymin) as u32);
                let c = k[y as usize];
                s0 += p[0] as i32 * c;
                s1 += p[1] as i32 * c;
                s2 += p[2] as i32 * c;
                s3 += p[3] as i32 * c;
            }
            out.put_pixel(xx as u32, yy as u32, image::Rgba([clip8(s0), clip8(s1), clip8(s2), clip8(s3)]));
        }
    }
    out
}

/// ImagingUtils.h MULDIV255
#[inline]
fn muldiv255(a: u8, b: u8) -> u8 {
    let tmp = a as u32 * b as u32 + 128;
    shift_for_div255(tmp) as u8
}

/// Convert.c rgbA2rgba：RGBA → 预乘 alpha（RGBa）
fn premultiply(src: &RgbaImage) -> RgbaImage {
    let mut out = src.clone();
    for p in out.pixels_mut() {
        let a = p[3];
        p[0] = muldiv255(p[0], a);
        p[1] = muldiv255(p[1], a);
        p[2] = muldiv255(p[2], a);
    }
    out
}

/// Convert.c rgba2rgbA：RGBa → RGBA（反预乘；alpha 为 0/255 直拷，
/// 否则 CLIP8(255*v/alpha) 整数除法）
fn unpremultiply(src: &RgbaImage) -> RgbaImage {
    let mut out = src.clone();
    for p in out.pixels_mut() {
        let a = p[3] as u32;
        if a != 255 && a != 0 {
            for c in 0..3 {
                p[c] = ((255 * p[c] as u32) / a).min(255) as u8;
            }
        }
    }
    out
}

/// PIL Image.resize(size, filter) 对等（RGBA）。
/// 注意：Pillow 对 RGBA 先转预乘 alpha（RGBa）再缩放，最后转回；
/// 对 RGB 模式（alpha 恒 255）预乘/反预乘是恒等变换，可统一走此入口。
pub fn resize(src: &RgbaImage, out_w: u32, out_h: u32, filter: ResampleFilter) -> RgbaImage {
    // Image.resize 同尺寸早退（在 RGBa 预乘转换之前，避免有损往返）
    if src.dimensions() == (out_w, out_h) {
        return src.clone();
    }
    let (in_w, in_h) = (src.width() as i32, src.height() as i32);
    // 先水平后垂直（ImagingResampleInner 顺序）
    let need_h = out_w as i32 != in_w;
    let need_v = out_h as i32 != in_h;

    let mut cur = premultiply(src);
    if need_h {
        let (ksize, bounds, kk) = precompute_coeffs(in_w, 0.0, in_w as f64, out_w as i32, filter);
        let kk_fixed = normalize_coeffs_8bpc(&kk);
        cur = resample_horizontal(&cur, out_w as i32, ksize, &bounds, &kk_fixed);
    }
    if need_v {
        let (ksize, bounds, kk) = precompute_coeffs(in_h, 0.0, in_h as f64, out_h as i32, filter);
        let kk_fixed = normalize_coeffs_8bpc(&kk);
        cur = resample_vertical(&cur, out_h as i32, ksize, &bounds, &kk_fixed);
    }
    unpremultiply(&cur)
}

/// PIL Image.resize(size, LANCZOS) 对等（RGBA）
pub fn resize_lanczos(src: &RgbaImage, out_w: u32, out_h: u32) -> RgbaImage {
    resize(src, out_w, out_h, ResampleFilter::Lanczos)
}

/// ImagingUtils.h SHIFTFORDIV255
#[inline]
pub(crate) fn shift_for_div255(a: u32) -> u32 {
    ((a >> 8) + a) >> 8
}

/// ImagingUtils.h BLEND（DIV255(in1*(255-mask) + in2*mask)）
#[inline]
pub(crate) fn blend(mask: u8, in1: u8, in2: u8) -> u8 {
    let tmp = in1 as u32 * (255 - mask) as u32 + in2 as u32 * mask as u32 + 128;
    shift_for_div255(tmp) as u8
}

/// PIL img.paste(fg, (x, y), fg) 对等：RGBA 蒙版粘贴（蒙版取 fg 的 alpha，
/// 四通道含 alpha 都按 BLEND 混合），越界部分裁剪
pub fn paste_masked(bg: &mut RgbaImage, fg: &RgbaImage, x: i64, y: i64) {
    let (bw, bh) = (bg.width() as i64, bg.height() as i64);
    let (fw, fh) = (fg.width() as i64, fg.height() as i64);

    // 计算重叠区域（目标与源各自的起点）
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + fw).min(bw);
    let dy1 = (y + fh).min(bh);
    if dx0 >= dx1 || dy0 >= dy1 {
        return;
    }

    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let sx = (dx - x) as u32;
            let sy = (dy - y) as u32;
            let fp = *fg.get_pixel(sx, sy);
            let mask = fp[3];
            let bp = bg.get_pixel_mut(dx as u32, dy as u32);
            for c in 0..4 {
                bp[c] = blend(mask, bp[c], fp[c]);
            }
        }
    }
}

/// PIL Image.alpha_composite 对等（AlphaComposite.c，7 位精度整数路径）
pub fn alpha_composite(dst: &RgbaImage, src: &RgbaImage) -> RgbaImage {
    const PREC: u32 = 7;
    assert_eq!(dst.dimensions(), src.dimensions(), "alpha_composite 尺寸必须一致");
    let mut out = RgbaImage::new(dst.width(), dst.height());
    for (o, (d, s)) in out
        .pixels_mut()
        .zip(dst.pixels().zip(src.pixels()))
    {
        if s[3] == 0 {
            *o = *d;
        } else {
            let blend_ = d[3] as u32 * (255 - s[3] as u32);
            let outa255 = s[3] as u32 * 255 + blend_;
            let coef1 = s[3] as u32 * 255 * 255 * (1 << PREC) / outa255;
            let coef2 = 255 * (1 << PREC) - coef1;
            for c in 0..3 {
                let tmp = s[c] as u32 * coef1 + d[c] as u32 * coef2;
                o[c] = (shift_for_div255(tmp + (0x80 << PREC)) >> PREC) as u8;
            }
            o[3] = shift_for_div255(outa255 + 0x80) as u8;
        }
    }
    out
}

/// Geometry.c FLOOR 宏：负数向下取整，正数截断（等价 floor）
#[inline]
fn c_floor(v: f64) -> i32 {
    if v < 0.0 {
        v.floor() as i32
    } else {
        v as i32
    }
}

/// transpose ROTATE_90（逆时针 90°）
fn transpose_rotate_90(src: &RgbaImage) -> RgbaImage {
    let (w, h) = (src.width(), src.height());
    let mut out = RgbaImage::new(h, w);
    for oy in 0..w {
        for ox in 0..h {
            // 90° CCW：输出 (ox, oy) ← 输入 (w-1-oy, ox)
            out.put_pixel(ox, oy, *src.get_pixel(w - 1 - oy, ox));
        }
    }
    out
}

/// transpose ROTATE_180
fn transpose_rotate_180(src: &RgbaImage) -> RgbaImage {
    let (w, h) = (src.width(), src.height());
    let mut out = RgbaImage::new(w, h);
    for oy in 0..h {
        for ox in 0..w {
            out.put_pixel(ox, oy, *src.get_pixel(w - 1 - ox, h - 1 - oy));
        }
    }
    out
}

/// transpose ROTATE_270（逆时针 270°）
fn transpose_rotate_270(src: &RgbaImage) -> RgbaImage {
    let (w, h) = (src.width(), src.height());
    let mut out = RgbaImage::new(h, w);
    for oy in 0..w {
        for ox in 0..h {
            // 270° CCW：输出 (ox, oy) ← 输入 (oy, h-1-ox)
            out.put_pixel(ox, oy, *src.get_pixel(oy, h - 1 - ox));
        }
    }
    out
}

/// PIL Image.rotate(angle, expand=True) 对等（NEAREST 重采样，fill 透明）。
/// 矩阵计算照抄 Image.py rotate；任意角走 Geometry.c affine_fixed 16.16 定点。
pub fn rotate_expand(src: &RgbaImage, angle: f64) -> RgbaImage {
    let angle = angle.rem_euclid(360.0);

    // 快速路径（无 center/translate）
    if angle == 0.0 {
        return src.clone();
    }
    if angle == 180.0 {
        return transpose_rotate_180(src);
    }
    if angle == 90.0 {
        return transpose_rotate_90(src);
    }
    if angle == 270.0 {
        return transpose_rotate_270(src);
    }

    let (w, h) = (src.width() as f64, src.height() as f64);
    let center = (w / 2.0, h / 2.0);

    // round(cos, 15) 照抄
    fn round15(v: f64) -> f64 {
        let m = 1e15;
        (v * m).round() / m
    }
    let rad = -angle.to_radians();
    let mut matrix = [
        round15(rad.cos()),
        round15(rad.sin()),
        0.0,
        round15(-rad.sin()),
        round15(rad.cos()),
        0.0,
    ];
    let transform = |x: f64, y: f64, m: &[f64; 6]| -> (f64, f64) {
        (m[0] * x + m[1] * y + m[2], m[3] * x + m[4] * y + m[5])
    };
    let (c2, c5) = transform(-center.0, -center.1, &matrix);
    matrix[2] = c2 + center.0;
    matrix[5] = c5 + center.1;

    // expand：计算输出尺寸
    let mut xx = vec![];
    let mut yy = vec![];
    for (x, y) in [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)] {
        let (tx, ty) = transform(x, y, &matrix);
        xx.push(tx);
        yy.push(ty);
    }
    let max_xx = xx.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min_xx = xx.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_yy = yy.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let min_yy = yy.iter().cloned().fold(f64::INFINITY, f64::min);
    let nw = (max_xx.ceil() - min_xx.floor()) as i64;
    let nh = (max_yy.ceil() - min_yy.floor()) as i64;

    let (c2, c5) = transform(-((nw as f64 - w) / 2.0), -((nh as f64 - h) / 2.0), &matrix);
    matrix[2] = c2;
    matrix[5] = c5;

    // Geometry.c affine_fixed：16.16 定点最近邻
    let (in_w, in_h) = (src.width() as i32, src.height() as i32);
    let mut out = RgbaImage::new(nw as u32, nh as u32);

    let fix = |v: f64| -> i32 { c_floor(v * 65536.0 + 0.5) };
    let a0 = fix(matrix[0]);
    let a1 = fix(matrix[1]);
    let a3 = fix(matrix[3]);
    let a4 = fix(matrix[4]);
    // 半像素偏移并入常量项
    let mut a2 = fix(matrix[2] + matrix[0] * 0.5 + matrix[1] * 0.5);
    let mut a5 = fix(matrix[5] + matrix[3] * 0.5 + matrix[4] * 0.5);

    for y in 0..nh as i32 {
        let mut xx = a2;
        let mut yy = a5;
        for x in 0..nw as i32 {
            // fill：默认透明黑（RgbaImage::new 已是全 0）
            let xin = xx >> 16;
            if xin >= 0 && xin < in_w {
                let yin = yy >> 16;
                if yin >= 0 && yin < in_h {
                    out.put_pixel(x as u32, y as u32, *src.get_pixel(xin as u32, yin as u32));
                }
            }
            xx += a0;
            yy += a3;
        }
        a2 += a1;
        a5 += a4;
    }
    out
}

/// PIL Image.crop 对等
pub fn crop(src: &RgbaImage, left: u32, top: u32, right: u32, bottom: u32) -> RgbaImage {
    let mut out = RgbaImage::new(right - left, bottom - top);
    for y in top..bottom {
        for x in left..right {
            out.put_pixel(x - left, y - top, *src.get_pixel(x, y));
        }
    }
    out
}

/// Python round()：银行家舍入（round-half-even）
pub(crate) fn py_round_f64(v: f64) -> i64 {
    let floor = v.floor();
    let diff = v - floor;
    if diff > 0.5 {
        floor as i64 + 1
    } else if diff < 0.5 {
        floor as i64
    } else {
        // 恰为 0.5：取偶数
        let f = floor as i64;
        if f % 2 == 0 {
            f
        } else {
            f + 1
        }
    }
}

/// PIL Image.crop(box) 对等：浮点坐标先银行家舍入再取整，
/// 越界部分填 0（ImagingCrop 语义）
pub fn crop_py(src: &RgbaImage, box_: (f64, f64, f64, f64)) -> RgbaImage {
    let x0 = py_round_f64(box_.0);
    let y0 = py_round_f64(box_.1);
    let x1 = py_round_f64(box_.2);
    let y1 = py_round_f64(box_.3);
    let (w, h) = ((x1 - x0).max(0) as u32, (y1 - y0).max(0) as u32);
    let mut out = RgbaImage::new(w, h);
    let (sw, sh) = (src.width() as i64, src.height() as i64);
    for y in 0..h as i64 {
        let sy = y0 + y;
        if sy < 0 || sy >= sh {
            continue;
        }
        for x in 0..w as i64 {
            let sx = x0 + x;
            if sx < 0 || sx >= sw {
                continue;
            }
            out.put_pixel(x as u32, y as u32, *src.get_pixel(sx as u32, sy as u32));
        }
    }
    out
}

/// PIL img.paste(fg, (x, y)) 无蒙版对等：直接覆写（含 alpha），越界裁剪。
/// RGB 源贴到 RGBA 目标时 Python 先 convert("RGBA")（alpha=255），
/// 调用方保证传入的 fg 已是该语义（RGB 模式存储 alpha 恒 255）。
pub fn paste_overwrite(bg: &mut RgbaImage, fg: &RgbaImage, x: i64, y: i64) {
    let (bw, bh) = (bg.width() as i64, bg.height() as i64);
    let (fw, fh) = (fg.width() as i64, fg.height() as i64);
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + fw).min(bw);
    let dy1 = (y + fh).min(bh);
    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let fp = *fg.get_pixel((dx - x) as u32, (dy - y) as u32);
            bg.put_pixel(dx as u32, dy as u32, fp);
        }
    }
}

/// PIL img.paste(fg, (x, y), L蒙版) 对等：Paste.c paste_mask_L
/// （四通道含 alpha 统一 BLEND(mask, bg, fg)），蒙版与 fg 同尺寸，越界裁剪
pub fn paste_masked_l(bg: &mut RgbaImage, fg: &RgbaImage, mask: &GrayImage, x: i64, y: i64) {
    assert_eq!(fg.dimensions(), mask.dimensions(), "paste 蒙版与源图尺寸必须一致");
    let (bw, bh) = (bg.width() as i64, bg.height() as i64);
    let (fw, fh) = (fg.width() as i64, fg.height() as i64);
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + fw).min(bw);
    let dy1 = (y + fh).min(bh);
    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let sx = (dx - x) as u32;
            let sy = (dy - y) as u32;
            let m = mask.get_pixel(sx, sy)[0];
            let fp = *fg.get_pixel(sx, sy);
            let bp = bg.get_pixel_mut(dx as u32, dy as u32);
            for c in 0..4 {
                bp[c] = blend(m, bp[c], fp[c]);
            }
        }
    }
}

/// PIL Image.transpose(FLIP_LEFT_RIGHT) 对等
pub fn flip_left_right(src: &RgbaImage) -> RgbaImage {
    let (w, h) = src.dimensions();
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            out.put_pixel(w - 1 - x, y, *src.get_pixel(x, y));
        }
    }
    out
}

/// PIL Image.transpose(FLIP_TOP_BOTTOM) 对等
pub fn flip_top_bottom(src: &RgbaImage) -> RgbaImage {
    let (w, h) = src.dimensions();
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        for x in 0..w {
            out.put_pixel(x, h - 1 - y, *src.get_pixel(x, y));
        }
    }
    out
}

// ============================================
// ImageDraw 几何图元（Draw.c，op=0 直接覆写路径）
// ============================================

/// hline32：行内 [x0, x1] 闭区间直接覆写 ink（含 alpha），越界裁剪
fn hline32(im: &mut RgbaImage, x0: i32, y0: i32, x1: i32, ink: [u8; 4]) {
    let (w, h) = (im.width() as i32, im.height() as i32);
    if y0 < 0 || y0 >= h {
        return;
    }
    let mut x0 = x0;
    let mut x1 = x1;
    if x0 < 0 {
        x0 = 0;
    } else if x0 >= w {
        return;
    }
    if x1 < 0 {
        return;
    } else if x1 >= w {
        x1 = w - 1;
    }
    for x in x0..=x1 {
        im.put_pixel(x as u32, y0 as u32, image::Rgba(ink));
    }
}

/// point32：单点覆写
fn point32(im: &mut RgbaImage, x: i32, y: i32, ink: [u8; 4]) {
    if x >= 0 && (x as u32) < im.width() && y >= 0 && (y as u32) < im.height() {
        im.put_pixel(x as u32, y as u32, image::Rgba(ink));
    }
}

/// Draw.c quarter_state：椭圆右上四分之一的 Bresenham 步进
/// （2 倍整数格点，详见 Draw.c 注释）
struct QuarterState {
    cx: i32,
    cy: i32,
    ex: i32,
    ey: i32,
    a2: i64,
    b2: i64,
    a2b2: i64,
    finished: bool,
}

impl QuarterState {
    fn new(a: i32, b: i32) -> Self {
        if a < 0 || b < 0 {
            return Self { cx: 0, cy: 0, ex: 0, ey: 0, a2: 0, b2: 0, a2b2: 0, finished: true };
        }
        let a2 = (a as i64) * (a as i64);
        let b2 = (b as i64) * (b as i64);
        Self { cx: a, cy: b % 2, ex: a % 2, ey: b, a2, b2, a2b2: a2 * b2, finished: false }
    }

    fn delta(&self, x: i64, y: i64) -> i64 {
        (self.a2 * y * y + self.b2 * x * x - self.a2b2).abs()
    }

    fn next(&mut self) -> Option<(i32, i32)> {
        if self.finished {
            return None;
        }
        let ret = (self.cx, self.cy);
        if self.cx == self.ex && self.cy == self.ey {
            self.finished = true;
        } else {
            let mut nx = self.cx;
            let mut ny = self.cy + 2;
            let mut ndelta = self.delta(nx as i64, ny as i64);
            if nx > 1 {
                let newdelta = self.delta(self.cx as i64 - 2, self.cy as i64 + 2);
                if ndelta > newdelta {
                    nx = self.cx - 2;
                    ny = self.cy + 2;
                    ndelta = newdelta;
                }
                let newdelta = self.delta(self.cx as i64 - 2, self.cy as i64);
                if ndelta > newdelta {
                    nx = self.cx - 2;
                    ny = self.cy;
                }
            }
            self.cx = nx;
            self.cy = ny;
        }
        Some(ret)
    }
}

/// Draw.c ellipse_state：拼合内外两条四分之一椭圆得到整椭圆的水平线段
struct EllipseState {
    st_o: QuarterState,
    st_i: QuarterState,
    py: i32,
    pl: i32,
    pr: i32,
    buf: Vec<(i32, i32, i32)>,
    finished: bool,
    leftmost: i32,
}

impl EllipseState {
    fn new(a: i32, b: i32, w: i32) -> Self {
        let leftmost = a % 2;
        let mut st_o = QuarterState::new(a, b);
        let (finished, pr, py) = if w < 1 {
            (true, 0, 0)
        } else {
            match st_o.next() {
                Some((x, y)) => (false, x, y),
                None => (true, 0, 0),
            }
        };
        let st_i = QuarterState::new(a - 2 * (w - 1), b - 2 * (w - 1));
        Self { st_o, st_i, py, pl: leftmost, pr, buf: Vec::new(), finished, leftmost }
    }

    /// 返回 (x0, y, x1)（2 倍格点坐标）
    fn next(&mut self) -> Option<(i32, i32, i32)> {
        if self.buf.is_empty() {
            if self.finished {
                return None;
            }
            let y = self.py;
            let mut l = self.pl;
            let r = self.pr;
            // 外圈推进到下一个 y
            let mut outer_next = None;
            loop {
                match self.st_o.next() {
                    Some((cx, cy)) => {
                        if cy > y {
                            outer_next = Some((cx, cy));
                            break;
                        }
                    }
                    None => break,
                }
            }
            match outer_next {
                Some((cx, cy)) => {
                    self.pr = cx;
                    self.py = cy;
                }
                None => self.finished = true,
            }
            // 内圈推进，记录同一 y 的最后一个 x
            let mut inner_next = None;
            loop {
                match self.st_i.next() {
                    Some((cx, cy)) => {
                        if cy > y {
                            inner_next = Some(cx);
                            break;
                        }
                        l = cx;
                    }
                    None => break,
                }
            }
            self.pl = inner_next.unwrap_or(self.leftmost);

            // 与 C 的 bufcnt 顺序一致（倒序弹出）
            if (l > 0 || l < r) && y > 0 {
                self.buf.push((if l == 0 { 2 } else { l }, y, r));
            }
            if y > 0 {
                self.buf.push((-r, y, -l));
            }
            if l > 0 || l < r {
                self.buf.push((if l == 0 { 2 } else { l }, -y, r));
            }
            self.buf.push((-r, -y, -l));
        }
        self.buf.pop()
    }
}

/// ImageDraw.ellipse(xy, fill=ink) 对等（Draw.c ellipseNew，fill 路径）。
/// 直接覆写像素（ImageDraw blend=0），ink 为 RGBA。
pub fn draw_ellipse_fill(im: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, ink: [u8; 4]) {
    draw_ellipse_inner(im, x0, y0, x1, y1, ink, true, 1);
}

/// ImageDraw.ellipse(xy, fill=v) 在 L 模式蒙版上的对等（hline8 单通道覆写）
pub fn draw_ellipse_fill_gray(im: &mut GrayImage, x0: i32, y0: i32, x1: i32, y1: i32, ink: u8) {
    let a = x1 - x0;
    let b = y1 - y0;
    if a < 0 || b < 0 {
        return;
    }
    let mut st = EllipseState::new(a, b, a + b);
    let (w, h) = (im.width() as i32, im.height() as i32);
    while let Some((sx0, sy, sx1)) = st.next() {
        let y = y0 + (sy + b) / 2;
        if y < 0 || y >= h {
            continue;
        }
        let xa = (x0 + (sx0 + a) / 2).max(0);
        let xb = (x0 + (sx1 + a) / 2).min(w - 1);
        for x in xa..=xb {
            im.put_pixel(x as u32, y as u32, image::Luma([ink]));
        }
    }
}

/// ImageDraw.ellipse(xy, outline=ink, width=w) 对等（描边路径）
pub fn draw_ellipse_outline(
    im: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    ink: [u8; 4],
    width: i32,
) {
    draw_ellipse_inner(im, x0, y0, x1, y1, ink, false, width);
}

fn draw_ellipse_inner(
    im: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    ink: [u8; 4],
    fill: bool,
    mut width: i32,
) {
    let a = x1 - x0;
    let b = y1 - y0;
    if a < 0 || b < 0 {
        return;
    }
    if fill {
        width = a + b;
    }
    let mut st = EllipseState::new(a, b, width);
    while let Some((sx0, sy, sx1)) = st.next() {
        hline32(im, x0 + (sx0 + a).div_euclid(2), y0 + (sy + b).div_euclid(2), x0 + (sx1 + a).div_euclid(2), ink);
    }
}

/// Draw.c line32：Bresenham 单宽直线（终点不画）
fn line32(im: &mut RgbaImage, mut x0: i32, mut y0: i32, x1: i32, y1: i32, ink: [u8; 4]) {
    let mut dx = x1 - x0;
    let xs = if dx < 0 {
        dx = -dx;
        -1
    } else {
        1
    };
    let mut dy = y1 - y0;
    let ys = if dy < 0 {
        dy = -dy;
        -1
    } else {
        1
    };

    if dx == 0 {
        for _ in 0..dy {
            point32(im, x0, y0, ink);
            y0 += ys;
        }
    } else if dy == 0 {
        for _ in 0..dx {
            point32(im, x0, y0, ink);
            x0 += xs;
        }
    } else if dx > dy {
        let n = dx;
        let dy2 = dy * 2;
        let mut e = dy2 - dx;
        let dx2 = dx * 2;
        for _ in 0..n {
            point32(im, x0, y0, ink);
            if e >= 0 {
                y0 += ys;
                e -= dx2;
            }
            e += dy2;
            x0 += xs;
        }
    } else {
        let n = dy;
        let dx2 = dx * 2;
        let mut e = dx2 - dy;
        let dy2 = dy * 2;
        for _ in 0..n {
            point32(im, x0, y0, ink);
            if e >= 0 {
                x0 += xs;
                e -= dy2;
            }
            e += dx2;
            y0 += ys;
        }
    }
}

/// Draw.c ROUND_UP / ROUND_DOWN（对称取整）
fn c_round_up(f: f64) -> i32 {
    if f >= 0.0 {
        (f + 0.5).floor() as i32
    } else {
        -((f.abs() + 0.5).floor()) as i32
    }
}

fn c_round_down(f: f64) -> i32 {
    if f >= 0.0 {
        (f - 0.5).ceil() as i32
    } else {
        -((f.abs() - 0.5).ceil()) as i32
    }
}

/// Draw.c Edge
#[derive(Clone, Copy, Default)]
struct Edge {
    x0: i32,
    y0: i32,
    xmin: i32,
    ymin: i32,
    xmax: i32,
    ymax: i32,
    dx: f32,
    /// 与 Draw.c 结构逐位对应保留（当前算法路径未读取）
    #[allow(dead_code)]
    d: i32,
}

fn add_edge(x0: i32, y0: i32, x1: i32, y1: i32) -> Edge {
    let (xmin, xmax) = if x0 <= x1 { (x0, x1) } else { (x1, x0) };
    let (ymin, ymax) = if y0 <= y1 { (y0, y1) } else { (y1, y0) };
    let (dx, d) = if y0 == y1 {
        (0.0f32, 0)
    } else {
        let dx = (x1 - x0) as f32 / (y1 - y0) as f32;
        (dx, if y0 == ymin { 1 } else { -1 })
    };
    Edge { x0, y0, xmin, ymin, xmax, ymax, dx, d }
}

/// Draw.c polygon_generic（op=0 无 alpha 混合路径）：扫描线填充
fn polygon_generic(im: &mut RgbaImage, edges: &[Edge], ink: [u8; 4]) {
    if edges.is_empty() {
        return;
    }
    let mut ymin = im.height() as i32 - 1;
    let mut ymax = 0i32;
    let mut edge_table: Vec<Edge> = Vec::new();
    for e in edges {
        ymin = ymin.min(e.ymin);
        ymax = ymax.max(e.ymax);
        if e.ymin == e.ymax {
            hline32(im, e.xmin, e.ymin, e.xmax, ink);
            continue;
        }
        edge_table.push(*e);
    }
    ymin = ymin.max(0);
    ymax = ymax.min(im.height() as i32);

    let mut xx: Vec<f32> = Vec::with_capacity(edge_table.len() * 2);
    for y in ymin..=ymax {
        xx.clear();
        for i in 0..edge_table.len() {
            let current = edge_table[i];
            if y >= current.ymin && y <= current.ymax {
                xx.push((y - current.y0) as f32 * current.dx + current.x0 as f32);
                if y == current.ymax && y < ymax {
                    // 保证多边形闭合：终行复制一份
                    let last = *xx.last().unwrap();
                    xx.push(last);
                } else if (y == current.ymin || y == current.ymax) && current.dx != 0.0 {
                    // 连接不连续的角点
                    for other in edge_table[..i].iter() {
                        if (y != other.ymin && y != other.ymax) || other.dx == 0.0 {
                            continue;
                        }
                        let cur_x = *xx.last().unwrap();
                        let other_x = (y - other.y0) as f32 * other.dx + other.x0 as f32;
                        if cur_x.round() == other_x.round() {
                            let offset = if y == current.ymax { -1 } else { 1 };
                            let adjacent =
                                (y + offset - current.y0) as f32 * current.dx + current.x0 as f32;
                            if y + offset >= other.ymin && y + offset <= other.ymax {
                                let adjacent_other =
                                    (y + offset - other.y0) as f32 * other.dx + other.x0 as f32;
                                let last = xx.last_mut().unwrap();
                                if *last > adjacent + 1.0 && *last > adjacent_other + 1.0 {
                                    *last = adjacent.max(adjacent_other).round() + 1.0;
                                } else if *last < adjacent - 1.0 && *last < adjacent_other - 1.0 {
                                    *last = adjacent.min(adjacent_other).round() - 1.0;
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
        xx.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut i = 1;
        while i < xx.len() {
            hline32(im, c_round_up(xx[i - 1] as f64), y, c_round_down(xx[i] as f64), ink);
            i += 2;
        }
    }
}

/// ImageDraw.line(width=1) 对等：_imaging.c draw_lines 在 width<=1 时
/// 逐段 Bresenham 后补画最后一个端点
pub fn draw_line(im: &mut RgbaImage, x0: i32, y0: i32, x1: i32, y1: i32, ink: [u8; 4]) {
    line32(im, x0, y0, x1, y1, ink);
    point32(im, x1, y1, ink);
}

/// ImageDraw.line(width>1) 对等（ImagingDrawWideLine：四边形扫描线填充）
pub fn draw_wide_line(
    im: &mut RgbaImage,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    ink: [u8; 4],
    width: i32,
) {
    if width <= 1 {
        // ImageDraw.line 在 width<=1 时走 ImagingDrawLine + 末端点
        draw_line(im, x0, y0, x1, y1, ink);
        return;
    }
    let dx = x1 - x0;
    let dy = y1 - y0;
    if dx == 0 && dy == 0 {
        point32(im, x0, y0, ink);
        return;
    }
    let big_hypotenuse = (dx as f64).hypot(dy as f64);
    let small_hypotenuse = (width - 1) as f64 / 2.0;
    let ratio_max = c_round_up(small_hypotenuse) as f64 / big_hypotenuse;
    let ratio_min = c_round_down(small_hypotenuse) as f64 / big_hypotenuse;

    let dxmin = c_round_down(ratio_min * dy as f64);
    let dxmax = c_round_down(ratio_max * dy as f64);
    let dymin = c_round_down(ratio_min * dx as f64);
    let dymax = c_round_down(ratio_max * dx as f64);

    let vertices = [
        (x0 - dxmin, y0 + dymax),
        (x1 - dxmin, y1 + dymax),
        (x1 + dxmax, y1 - dymin),
        (x0 + dxmax, y0 - dymin),
    ];
    let edges = [
        add_edge(vertices[0].0, vertices[0].1, vertices[1].0, vertices[1].1),
        add_edge(vertices[1].0, vertices[1].1, vertices[2].0, vertices[2].1),
        add_edge(vertices[2].0, vertices[2].1, vertices[3].0, vertices[3].1),
        add_edge(vertices[3].0, vertices[3].1, vertices[0].0, vertices[0].1),
    ];
    polygon_generic(im, &edges, ink);
}

/// PIL convert("L") 对等（Convert.c L24 宏，ITU-R 601-2 定点）
pub fn to_gray_l24(r: u8, g: u8, b: u8) -> u8 {
    ((r as u32 * 19595 + g as u32 * 38470 + b as u32 * 7471 + 0x8000) >> 16) as u8
}

/// RGB(A) 图整体转灰度（忽略 alpha，与 PIL RGB→L 一致）
pub fn to_gray(src: &RgbaImage) -> GrayImage {
    let mut out = GrayImage::new(src.width(), src.height());
    for (o, p) in out.pixels_mut().zip(src.pixels()) {
        o[0] = to_gray_l24(p[0], p[1], p[2]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::DynamicImage;

    fn fixture_dir() -> String {
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/image_ops").to_string()
    }

    fn load_rgba(name: &str) -> RgbaImage {
        image::open(format!("{}/{}", fixture_dir(), name))
            .unwrap_or_else(|e| panic!("读取夹具 {name} 失败: {e}"))
            .to_rgba8()
    }

    fn manifest() -> serde_json::Value {
        let data = std::fs::read_to_string(format!("{}/manifest.json", fixture_dir())).unwrap();
        serde_json::from_str(&data).unwrap()
    }

    fn assert_image_eq(got: &RgbaImage, expected: &RgbaImage, name: &str) {
        assert_eq!(got.dimensions(), expected.dimensions(), "{name} 尺寸不一致");
        let mut diff_count = 0;
        let mut max_diff = 0i32;
        for (g, e) in got.pixels().zip(expected.pixels()) {
            for c in 0..4 {
                let d = (g[c] as i32 - e[c] as i32).abs();
                if d > 0 {
                    diff_count += 1;
                    max_diff = max_diff.max(d);
                }
            }
        }
        assert!(
            diff_count == 0,
            "{name} 像素不一致：{diff_count} 个通道值有差异，最大差 {max_diff}"
        );
    }

    #[test]
    fn 与pillow绘图操作逐像素一致() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/draw_ops");
        let load = |name: &str| -> RgbaImage {
            image::open(format!("{dir}/{name}"))
                .unwrap_or_else(|e| panic!("读取夹具 {name} 失败: {e}"))
                .to_rgba8()
        };
        let cases: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(format!("{dir}/manifest.json")).unwrap())
                .unwrap();
        let as_i32 = |v: &serde_json::Value| v.as_i64().unwrap() as i32;
        for case in cases.as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let op = case["op"].as_str().unwrap();
            let params = &case["params"];
            let inputs = &case["inputs"];
            let expected = load(case["output"].as_str().unwrap());
            let got: RgbaImage = match op {
                "resize" => {
                    let filter = match params["filter"].as_str().unwrap() {
                        "bicubic" => ResampleFilter::Bicubic,
                        "bilinear" => ResampleFilter::Bilinear,
                        _ => ResampleFilter::Lanczos,
                    };
                    resize(
                        &load(inputs["src"].as_str().unwrap()),
                        params["w"].as_u64().unwrap() as u32,
                        params["h"].as_u64().unwrap() as u32,
                        filter,
                    )
                }
                "ellipse_fill" => {
                    let mut img = load(inputs["base"].as_str().unwrap());
                    let ink = params["ink"].as_array().unwrap();
                    draw_ellipse_fill(
                        &mut img,
                        as_i32(&params["x0"]),
                        as_i32(&params["y0"]),
                        as_i32(&params["x1"]),
                        as_i32(&params["y1"]),
                        [
                            as_i32(&ink[0]) as u8,
                            as_i32(&ink[1]) as u8,
                            as_i32(&ink[2]) as u8,
                            as_i32(&ink[3]) as u8,
                        ],
                    );
                    img
                }
                "ellipse_outline" => {
                    let mut img = load(inputs["base"].as_str().unwrap());
                    let ink = params["ink"].as_array().unwrap();
                    draw_ellipse_outline(
                        &mut img,
                        as_i32(&params["x0"]),
                        as_i32(&params["y0"]),
                        as_i32(&params["x1"]),
                        as_i32(&params["y1"]),
                        [
                            as_i32(&ink[0]) as u8,
                            as_i32(&ink[1]) as u8,
                            as_i32(&ink[2]) as u8,
                            as_i32(&ink[3]) as u8,
                        ],
                        as_i32(&params["width"]),
                    );
                    img
                }
                "ellipse_multi" => {
                    let mut img = load(inputs["base"].as_str().unwrap());
                    for shape in params["shapes"].as_array().unwrap() {
                        let b = shape["box"].as_array().unwrap();
                        let ink = shape["ink"].as_array().unwrap();
                        draw_ellipse_fill(
                            &mut img,
                            as_i32(&b[0]),
                            as_i32(&b[1]),
                            as_i32(&b[2]),
                            as_i32(&b[3]),
                            [
                                as_i32(&ink[0]) as u8,
                                as_i32(&ink[1]) as u8,
                                as_i32(&ink[2]) as u8,
                                as_i32(&ink[3]) as u8,
                            ],
                        );
                    }
                    img
                }
                "ellipse_fill_gray" => {
                    let exp_gray = image::open(format!(
                        "{dir}/{}",
                        case["output"].as_str().unwrap()
                    ))
                    .unwrap()
                    .to_luma8();
                    let mut mask =
                        image::GrayImage::new(exp_gray.width(), exp_gray.height());
                    draw_ellipse_fill_gray(
                        &mut mask,
                        as_i32(&params["x0"]),
                        as_i32(&params["y0"]),
                        as_i32(&params["x1"]),
                        as_i32(&params["y1"]),
                        as_i32(&params["ink"]) as u8,
                    );
                    let diff = mask
                        .pixels()
                        .zip(exp_gray.pixels())
                        .filter(|(a, b)| a[0] != b[0])
                        .count();
                    assert_eq!(diff, 0, "{name}: {diff} 个像素不一致");
                    continue;
                }
                "lines" => {
                    let mut img = load(inputs["base"].as_str().unwrap());
                    for seg in params["segments"].as_array().unwrap() {
                        let p = seg["p"].as_array().unwrap();
                        let ink = seg["ink"].as_array().unwrap();
                        let ink = [
                            as_i32(&ink[0]) as u8,
                            as_i32(&ink[1]) as u8,
                            as_i32(&ink[2]) as u8,
                            as_i32(&ink[3]) as u8,
                        ];
                        draw_wide_line(
                            &mut img,
                            as_i32(&p[0]),
                            as_i32(&p[1]),
                            as_i32(&p[2]),
                            as_i32(&p[3]),
                            ink,
                            as_i32(&seg["width"]),
                        );
                    }
                    img
                }
                "crop" => {
                    let b = params["box"].as_array().unwrap();
                    crop_py(
                        &load(inputs["src"].as_str().unwrap()),
                        (
                            b[0].as_f64().unwrap(),
                            b[1].as_f64().unwrap(),
                            b[2].as_f64().unwrap(),
                            b[3].as_f64().unwrap(),
                        ),
                    )
                }
                "paste_overwrite" => {
                    let mut bg = load(inputs["bg"].as_str().unwrap());
                    let fg = load(inputs["fg"].as_str().unwrap());
                    paste_overwrite(
                        &mut bg,
                        &fg,
                        params["x"].as_i64().unwrap(),
                        params["y"].as_i64().unwrap(),
                    );
                    bg
                }
                "flip_lr" => flip_left_right(&load(inputs["src"].as_str().unwrap())),
                "flip_tb" => flip_top_bottom(&load(inputs["src"].as_str().unwrap())),
                other => panic!("未知夹具操作: {other}"),
            };
            if std::env::var("DUMP_DIFF").is_ok() {
                let _ = got.save(format!("/tmp/{name}_got.png"));
            }
            assert_image_eq(&got, &expected, name);
        }
    }

    #[test]
    fn 与pillow图像操作逐像素一致() {
        let cases = manifest();
        let mut checked = 0;
        for case in cases.as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let op = case["op"].as_str().unwrap();
            let params = &case["params"];
            let expected = load_rgba(case["output"].as_str().unwrap());

            let got: RgbaImage = match op {
                "resize_lanczos" => {
                    let src = load_rgba(case["inputs"]["src"].as_str().unwrap());
                    resize_lanczos(
                        &src,
                        params["w"].as_u64().unwrap() as u32,
                        params["h"].as_u64().unwrap() as u32,
                    )
                }
                "paste_masked" => {
                    let mut bg = load_rgba(case["inputs"]["bg"].as_str().unwrap());
                    let fg = load_rgba(case["inputs"]["fg"].as_str().unwrap());
                    paste_masked(
                        &mut bg,
                        &fg,
                        params["x"].as_i64().unwrap(),
                        params["y"].as_i64().unwrap(),
                    );
                    bg
                }
                "alpha_composite" => {
                    let bg = load_rgba(case["inputs"]["bg"].as_str().unwrap());
                    let fg = load_rgba(case["inputs"]["fg"].as_str().unwrap());
                    alpha_composite(&bg, &fg)
                }
                "rotate_expand" => {
                    let src = load_rgba(case["inputs"]["src"].as_str().unwrap());
                    rotate_expand(&src, params["angle"].as_f64().unwrap())
                }
                "crop" => {
                    let src = load_rgba(case["inputs"]["src"].as_str().unwrap());
                    crop(
                        &src,
                        params["left"].as_u64().unwrap() as u32,
                        params["top"].as_u64().unwrap() as u32,
                        params["right"].as_u64().unwrap() as u32,
                        params["bottom"].as_u64().unwrap() as u32,
                    )
                }
                "to_gray" => {
                    let src = load_rgba(case["inputs"]["src"].as_str().unwrap());
                    DynamicImage::ImageLuma8(to_gray(&src)).to_rgba8()
                }
                other => panic!("未知操作: {other}"),
            };
            assert_image_eq(&got, &expected, name);
            checked += 1;
        }
        assert_eq!(checked, 11, "夹具用例数异常");
    }
}
