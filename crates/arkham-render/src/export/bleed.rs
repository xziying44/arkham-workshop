//! 镜像出血：边缘反射扩展（对等旧 LamaCleaner.outpaint_mirror_extend 的
//! np.pad(mode='reflect') 语义），目标小于原图时居中裁剪。

use image::RgbaImage;

/// np 'reflect' 索引：以边缘像素为轴反射（不重复边缘本身），超界多轮反射
fn reflect_index(i: i64, n: i64) -> u32 {
    if n <= 1 {
        return 0;
    }
    let period = 2 * (n - 1);
    let mut k = i.rem_euclid(period);
    if k >= n {
        k = period - k;
    }
    k as u32
}

/// 居中裁剪（对等旧 _center_crop：目标维度大于原图时该维不变，只裁不扩）
pub fn center_crop(img: &RgbaImage, target_w: u32, target_h: u32) -> RgbaImage {
    let (ow, oh) = img.dimensions();
    if target_w >= ow && target_h >= oh {
        return img.clone();
    }
    let left = ow.saturating_sub(target_w) / 2;
    let top = oh.saturating_sub(target_h) / 2;
    let w = target_w.min(ow);
    let h = target_h.min(oh);
    image::imageops::crop_imm(img, left, top, w, h).to_image()
}

/// 镜像延伸扩展到目标尺寸（对等旧 outpaint_mirror_extend）：
/// 任一目标维度小于原图 → 居中裁剪；相同 → 原样；否则边缘反射填充，
/// 奇数边距时左/上取小半（pad_left = total // 2）。
pub fn mirror_extend(img: &RgbaImage, target_w: u32, target_h: u32) -> RgbaImage {
    let (ow, oh) = img.dimensions();
    if target_w < ow || target_h < oh {
        return center_crop(img, target_w, target_h);
    }
    if target_w == ow && target_h == oh {
        return img.clone();
    }
    let pad_left = (target_w - ow) / 2;
    let pad_top = (target_h - oh) / 2;
    let mut out = RgbaImage::new(target_w, target_h);
    for y in 0..target_h {
        let sy = reflect_index(y as i64 - pad_top as i64, oh as i64);
        for x in 0..target_w {
            let sx = reflect_index(x as i64 - pad_left as i64, ow as i64);
            out.put_pixel(x, y, *img.get_pixel(sx, sy));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    /// 4×1 横向渐变图：像素值 = x 序号
    fn strip() -> RgbaImage {
        let mut img = RgbaImage::new(4, 1);
        for x in 0..4 {
            img.put_pixel(x, 0, Rgba([x as u8, 0, 0, 255]));
        }
        img
    }

    #[test]
    fn 反射索引对等_np_reflect() {
        // [a,b,c,d] 左扩 2 → [c,b,|a,b,c,d]，右扩 2 → [a,b,c,d|,c,b]
        assert_eq!(reflect_index(-1, 4), 1);
        assert_eq!(reflect_index(-2, 4), 2);
        assert_eq!(reflect_index(4, 4), 2);
        assert_eq!(reflect_index(5, 4), 1);
        // 超界多轮反射
        assert_eq!(reflect_index(6, 4), 0);
        assert_eq!(reflect_index(-3, 4), 3);
    }

    #[test]
    fn 镜像扩展与奇数边距分配() {
        // 4×1 → 9×1：总 pad 5，左 2 右 3
        let out = mirror_extend(&strip(), 9, 1);
        let xs: Vec<u8> = (0..9).map(|x| out.get_pixel(x, 0)[0]).collect();
        assert_eq!(xs, vec![2, 1, 0, 1, 2, 3, 2, 1, 0]);
    }

    #[test]
    fn 目标更小时居中裁剪() {
        let out = mirror_extend(&strip(), 2, 1);
        let xs: Vec<u8> = (0..2).map(|x| out.get_pixel(x, 0)[0]).collect();
        // (4-2)//2 = 1 起裁
        assert_eq!(xs, vec![1, 2]);
    }

    #[test]
    fn 尺寸相同时原样返回() {
        let out = mirror_extend(&strip(), 4, 1);
        assert_eq!(out, strip());
    }
}
