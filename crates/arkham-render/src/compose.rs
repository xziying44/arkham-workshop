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

/// Resample.c precompute_coeffs：返回 (ksize, bounds[(xmin,xmax)], 系数)
fn precompute_coeffs(in_size: i32, in0: f64, in1: f64, out_size: i32) -> (usize, Vec<(i32, i32)>, Vec<f64>) {
    const SUPPORT_BASE: f64 = 3.0; // LANCZOS support
    let scale = (in1 - in0) / out_size as f64;
    let filterscale = scale.max(1.0);
    let support = SUPPORT_BASE * filterscale;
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
            let w = lanczos_filter(((x + xmin) as f64 - center + 0.5) * ss);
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

/// PIL Image.resize(size, LANCZOS) 对等（RGBA）。
/// 注意：Pillow 对 RGBA 先转预乘 alpha（RGBa）再缩放，最后转回。
pub fn resize_lanczos(src: &RgbaImage, out_w: u32, out_h: u32) -> RgbaImage {
    let (in_w, in_h) = (src.width() as i32, src.height() as i32);
    // 先水平后垂直（ImagingResampleInner 顺序）
    let need_h = out_w as i32 != in_w;
    let need_v = out_h as i32 != in_h;

    let mut cur = premultiply(src);
    if need_h {
        let (ksize, bounds, kk) = precompute_coeffs(in_w, 0.0, in_w as f64, out_w as i32);
        let kk_fixed = normalize_coeffs_8bpc(&kk);
        cur = resample_horizontal(&cur, out_w as i32, ksize, &bounds, &kk_fixed);
    }
    if need_v {
        let (ksize, bounds, kk) = precompute_coeffs(in_h, 0.0, in_h as f64, out_h as i32);
        let kk_fixed = normalize_coeffs_8bpc(&kk);
        cur = resample_vertical(&cur, out_h as i32, ksize, &bounds, &kk_fixed);
    }
    unpremultiply(&cur)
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
