//! 导出图像调整（对等旧 _apply_image_adjustments）：
//! 饱和度/亮度 = PIL ImageEnhance（灰度/黑图 blend），伽马 = np power。

use image::RgbaImage;

/// Image.blend 对等：out = im1 + factor*(im2-im1)，四舍五入截断
fn blend(im1: &RgbaImage, im2: &RgbaImage, factor: f64) -> RgbaImage {
    let mut out = im1.clone();
    for (o, (a, b)) in out
        .pixels_mut()
        .zip(im1.pixels().zip(im2.pixels()))
    {
        for c in 0..4 {
            let v = a[c] as f64 + factor * (b[c] as f64 - a[c] as f64);
            o[c] = v.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// ImageEnhance.Color 对等：灰度退化图与原图 blend
fn enhance_color(img: &RgbaImage, factor: f64) -> RgbaImage {
    let mut degenerate = img.clone();
    for p in degenerate.pixels_mut() {
        // PIL L 模式转换：(R*299 + G*587 + B*114) / 1000 截断
        let l = ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8;
        p[0] = l;
        p[1] = l;
        p[2] = l;
        p[3] = 255;
    }
    blend(&degenerate, img, factor)
}

/// ImageEnhance.Brightness 对等：黑图与原图 blend
fn enhance_brightness(img: &RgbaImage, factor: f64) -> RgbaImage {
    let black = RgbaImage::new(img.width(), img.height());
    blend(&black, img, factor)
}

/// np.power 伽马校正对等（float32 → clip → *255 → uint8 截断；alpha 同样参与）
fn apply_gamma(img: &RgbaImage, gamma: f64) -> RgbaImage {
    let mut out = img.clone();
    // 256 级查找表（逐像素 powf 的等价加速：输入只有 256 个取值）
    let lut: Vec<u8> = (0..256)
        .map(|v| {
            let f = (v as f32 / 255.0).powf(gamma as f32).clamp(0.0, 1.0);
            (f * 255.0) as u8
        })
        .collect();
    for p in out.pixels_mut() {
        for c in 0..4 {
            p[c] = lut[p[c] as usize];
        }
    }
    out
}

/// 导出末段调整：因子为 1.0 时跳过（math.isclose 语义）
pub fn apply_image_adjustments(
    mut img: RgbaImage,
    saturation: f64,
    brightness: f64,
    gamma: f64,
) -> RgbaImage {
    let close = |a: f64| (a - 1.0).abs() <= 1e-9;
    if !close(saturation) {
        img = enhance_color(&img, saturation);
    }
    if !close(brightness) {
        img = enhance_brightness(&img, brightness);
    }
    if !close(gamma) {
        img = apply_gamma(&img, gamma);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn px(r: u8, g: u8, b: u8) -> RgbaImage {
        RgbaImage::from_pixel(1, 1, Rgba([r, g, b, 255]))
    }

    #[test]
    fn 默认因子不改图() {
        let img = px(120, 64, 200);
        assert_eq!(apply_image_adjustments(img.clone(), 1.0, 1.0, 1.0), img);
    }

    #[test]
    fn 饱和度零退化为灰度() {
        let out = apply_image_adjustments(px(100, 200, 50), 0.0, 1.0, 1.0);
        // L = (100*299 + 200*587 + 50*114) / 1000 = 153
        let p = out.get_pixel(0, 0);
        assert_eq!([p[0], p[1], p[2]], [153, 153, 153]);
    }

    #[test]
    fn 亮度减半与伽马() {
        let out = apply_image_adjustments(px(100, 200, 50), 1.0, 0.5, 1.0);
        let p = out.get_pixel(0, 0);
        assert_eq!([p[0], p[1], p[2]], [50, 100, 25]);

        // gamma 2.0：(128/255)^2*255 = 64.25 → 截断 64
        let out = apply_image_adjustments(px(128, 128, 128), 1.0, 1.0, 2.0);
        assert_eq!(out.get_pixel(0, 0)[0], 64);
    }
}
