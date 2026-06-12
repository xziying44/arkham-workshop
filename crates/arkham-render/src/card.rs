//! 卡牌装配层：逐行移植 Card.py。
//!
//! 当前覆盖纯图像方法（行为契约 = fixtures/card_image 逐像素相等）：
//! - paste_image / _extend_image_right
//! - paste_image_with_transform
//! - copy_circle_to_image
//! - _draw_double_vertical_line
//! - _apply_boundary_offset
//!
//! 文本绘制（draw_*text/draw_text）依赖 rich_text + raster（FreeType），
//! 随后续任务补齐；卡型装配逻辑（set_card_level 等）在管理器接线后移植。

use image::{GrayImage, RgbaImage};

use crate::compose::{
    self, crop_py, draw_ellipse_fill, draw_ellipse_fill_gray, draw_wide_line, flip_left_right,
    flip_top_bottom, paste_masked, paste_masked_l, paste_overwrite, resize, rotate_expand,
    ResampleFilter,
};
use crate::resources::{ImageMode, PilImage};

/// Python int(float)：向零截断
fn py_int(v: f64) -> i64 {
    v.trunc() as i64
}

/// 卡牌画布（Card 类的图像状态部分）
pub struct Card {
    pub width: i64,
    pub height: i64,
    /// RGBA 画布（Card.__init__ 创建全透明底）
    pub image: PilImage,
    pub card_type: String,
    pub card_class: String,
    pub is_back: bool,
    pub is_mirror: bool,
    pub submit_index: i64,
    pub slots_index: i64,
    pub subclass_num: i64,
}

impl Card {
    pub fn new(width: i64, height: i64, card_type: &str, card_class: &str, is_back: bool) -> Self {
        Self {
            width,
            height,
            image: PilImage {
                mode: ImageMode::Rgba,
                pixels: RgbaImage::new(width as u32, height as u32),
            },
            card_type: card_type.to_string(),
            card_class: card_class.to_string(),
            is_back,
            is_mirror: false,
            submit_index: 0,
            slots_index: 0,
            subclass_num: 0,
        }
    }

    /// Card(image=...) 纯图片构造
    pub fn from_image(image: RgbaImage) -> Self {
        let (w, h) = image.dimensions();
        Self {
            width: w as i64,
            height: h as i64,
            image: PilImage { mode: ImageMode::Rgba, pixels: image },
            card_type: "纯图片".to_string(),
            card_class: "default".to_string(),
            is_back: false,
            is_mirror: false,
            submit_index: 0,
            slots_index: 0,
            subclass_num: 0,
        }
    }

    /// _extend_image_right 对等：截取右缘 15px，BILINEAR 拉伸后拼接
    fn extend_image_right(source: &PilImage, extension: i64) -> PilImage {
        // 非 RGBA 先转 RGBA（alpha=255 已是存储不变式）
        let src = &source.pixels;
        let right_crop = 15u32;
        let strip = compose::crop(src, src.width() - right_crop, 0, src.width(), src.height());
        let stretched = resize(
            &strip,
            (right_crop as i64 + extension) as u32,
            strip.height(),
            ResampleFilter::Bilinear,
        );
        let mut result = RgbaImage::new((src.width() as i64 + extension) as u32, src.height());
        paste_overwrite(&mut result, src, 0, 0);
        paste_overwrite(&mut result, &stretched, src.width() as i64 - 15, 0);
        PilImage { mode: ImageMode::Rgba, pixels: result }
    }

    /// paste_image 对等：region 为 (x, y) 或 (x, y, w, h)；
    /// resize_mode 为 stretch（默认 BICUBIC）/contain/cover（LANCZOS）；
    /// transparent 为若干 (x, y, r) 透明圆挖空；extension 为右侧延展像素
    pub fn paste_image(
        &mut self,
        img: &PilImage,
        region: &[i64],
        resize_mode: &str,
        transparent: &[(i64, i64, i64)],
        extension: i64,
    ) {
        let mut img = img.clone();
        let (mut target_w, mut target_h) = (img.pixels.width() as i64, img.pixels.height() as i64);
        if region.len() == 4 {
            target_w = region[2];
            target_h = region[3];
        }
        if target_w <= 0 || target_h <= 0 {
            // Python 在 resize 抛异常后吞掉错误直接返回
            return;
        }

        if resize_mode == "stretch" {
            img.pixels = resize(&img.pixels, target_w as u32, target_h as u32, ResampleFilter::Bicubic);
        } else {
            let (w, h) = (img.pixels.width() as f64, img.pixels.height() as f64);
            let rx = target_w as f64 / w;
            let ry = target_h as f64 / h;
            let ratio = if resize_mode == "contain" { rx.min(ry) } else { rx.max(ry) };
            let nw = py_int(w * ratio);
            let nh = py_int(h * ratio);
            if nw <= 0 || nh <= 0 {
                return;
            }
            img.pixels = resize(&img.pixels, nw as u32, nh as u32, ResampleFilter::Lanczos);
            if resize_mode == "cover" {
                let left = (img.pixels.width() as i64 - target_w).div_euclid(2);
                let top = (img.pixels.height() as i64 - target_h).div_euclid(2);
                img.pixels = crop_py(
                    &img.pixels,
                    (left as f64, top as f64, (left + target_w) as f64, (top + target_h) as f64),
                );
            }
        }

        for &(x, y, r) in transparent {
            // RGBA 模式挖透明圆；RGB 模式 PIL 实际画出不透明黑（alpha 字节是填充位）
            let ink_a = if img.mode == ImageMode::Rgba { 0 } else { 255 };
            draw_ellipse_fill(
                &mut img.pixels,
                (x - r) as i32,
                (y - r) as i32,
                (x + r) as i32,
                (y + r) as i32,
                [0, 0, 0, ink_a],
            );
        }

        if extension > 0 {
            img = Self::extend_image_right(&img, extension);
        }
        match img.mode {
            ImageMode::Rgba => paste_masked(&mut self.image.pixels, &img.pixels, region[0], region[1]),
            ImageMode::Rgb => paste_overwrite(&mut self.image.pixels, &img.pixels, region[0], region[1]),
        }
    }

    /// paste_image_with_transform 对等：缩放/裁剪/翻转/旋转/中心偏移
    pub fn paste_image_with_transform(
        &mut self,
        img: &PilImage,
        region: &[i64],
        scale: f64,
        crop: &[(String, f64)],
        rotation: f64,
        flip_horizontal: bool,
        flip_vertical: bool,
        offset: (f64, f64),
    ) {
        let (region_x, region_y) = (region[0], region[1]);
        let (region_w, region_h) = if region.len() == 4 {
            (region[2], region[3])
        } else {
            (img.pixels.width() as i64, img.pixels.height() as i64)
        };
        let center_x = region_x as f64 + region_w as f64 / 2.0;
        let center_y = region_y as f64 + region_h as f64 / 2.0;

        let mut processed = img.clone();

        // 1. 缩放
        if scale != 1.0 {
            let nw = py_int(processed.pixels.width() as f64 * scale);
            let nh = py_int(processed.pixels.height() as f64 * scale);
            if nw <= 0 || nh <= 0 {
                return;
            }
            processed.pixels = resize(&processed.pixels, nw as u32, nh as u32, ResampleFilter::Lanczos);
        }

        // 2. 裁剪（any(crop.values()) 才执行；坐标乘 scale 后浮点 crop）
        let get = |key: &str| crop.iter().find(|(k, _)| k == key).map(|(_, v)| *v).unwrap_or(0.0);
        if crop.iter().any(|(_, v)| *v != 0.0) {
            let left = get("left") * scale;
            let top = get("top") * scale;
            let right = processed.pixels.width() as f64 - get("right") * scale;
            let bottom = processed.pixels.height() as f64 - get("bottom") * scale;
            processed.pixels = crop_py(&processed.pixels, (left, top, right, bottom));
        }

        // 3. 翻转
        if flip_horizontal && flip_vertical {
            processed.pixels = compose::rotate_expand(&processed.pixels, 180.0);
        } else if flip_horizontal {
            processed.pixels = flip_left_right(&processed.pixels);
        } else if flip_vertical {
            processed.pixels = flip_top_bottom(&processed.pixels);
        }

        // 4. 旋转（取负角，扩展画布，透明填充）
        let rotation = -rotation;
        if rotation != 0.0 {
            processed.pixels = rotate_expand(&processed.pixels, rotation);
            processed.mode = ImageMode::Rgba;
        }

        let (cur_w, cur_h) = (processed.pixels.width() as f64, processed.pixels.height() as f64);

        // 5. 偏移后的粘贴位置（图片中心对齐偏移后的 region 中心）
        let paste_x = py_int(center_x + offset.0 - cur_w / 2.0);
        let paste_y = py_int(center_y + offset.1 - cur_h / 2.0);

        // 6. 粘贴
        match processed.mode {
            ImageMode::Rgba => paste_masked(&mut self.image.pixels, &processed.pixels, paste_x, paste_y),
            ImageMode::Rgb => paste_overwrite(&mut self.image.pixels, &processed.pixels, paste_x, paste_y),
        }
    }

    /// copy_circle_to_image 对等：参考图拉伸到画布大小后复制圆形区域
    pub fn copy_circle_to_image(
        &mut self,
        reference: &RgbaImage,
        source: (i64, i64, i64),
        target: (i64, i64, i64),
    ) {
        let reference =
            resize(reference, self.width as u32, self.height as u32, ResampleFilter::Lanczos);
        let (src_x, src_y, src_r) = source;
        let (tgt_x, tgt_y, tgt_r) = target;

        let mut cropped = crop_py(
            &reference,
            (
                (src_x - src_r) as f64,
                (src_y - src_r) as f64,
                (src_x + src_r) as f64,
                (src_y + src_r) as f64,
            ),
        );
        if tgt_r != src_r {
            let new_size = (tgt_r * 2) as u32;
            cropped = resize(&cropped, new_size, new_size, ResampleFilter::Lanczos);
        }

        let mask_size = (tgt_r * 2) as u32;
        let mut mask = GrayImage::new(mask_size, mask_size);
        draw_ellipse_fill_gray(&mut mask, 0, 0, mask_size as i32, mask_size as i32, 255);

        paste_masked_l(&mut self.image.pixels, &cropped, &mask, tgt_x - tgt_r, tgt_y - tgt_r);
    }

    /// _draw_double_vertical_line 对等：两条宽 2 竖线，间距 4
    pub fn draw_double_vertical_line(&mut self, x: i64, y: i64, height: i64) {
        let ink = [35, 31, 32, 255];
        let line_width = 2;
        let gap = 4;
        draw_wide_line(&mut self.image.pixels, x as i32, y as i32, x as i32, (y + height) as i32, ink, line_width);
        let x2 = (x + gap + line_width as i64) as i32;
        draw_wide_line(&mut self.image.pixels, x2, y as i32, x2, (y + height) as i32, ink, line_width);
    }

    /// _apply_boundary_offset 对等：按上下左右边界对顶点施加偏移（角点累加）
    pub fn apply_boundary_offset(
        vertices: &[(f64, f64)],
        top: f64,
        bottom: f64,
        left: f64,
        right: f64,
        epsilon: f64,
    ) -> Vec<(f64, f64)> {
        let min_x = vertices.iter().map(|(x, _)| *x).fold(f64::INFINITY, f64::min);
        let max_x = vertices.iter().map(|(x, _)| *x).fold(f64::NEG_INFINITY, f64::max);
        let min_y = vertices.iter().map(|(_, y)| *y).fold(f64::INFINITY, f64::min);
        let max_y = vertices.iter().map(|(_, y)| *y).fold(f64::NEG_INFINITY, f64::max);
        let is_close = |a: f64, b: f64| (a - b).abs() <= epsilon;
        vertices
            .iter()
            .map(|&(x, y)| {
                let mut nx = x;
                let mut ny = y;
                if is_close(x, min_x) {
                    nx -= left;
                }
                if is_close(x, max_x) {
                    nx += right;
                }
                if is_close(y, min_y) {
                    ny -= top;
                }
                if is_close(y, max_y) {
                    ny += bottom;
                }
                (nx, ny)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::path::{Path, PathBuf};

    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/card_image")
    }

    /// 按夹具 PNG 的实际颜色类型还原 PilImage 模式
    fn load_pil(name: &str) -> PilImage {
        let dynimg = image::open(fixtures_dir().join(name)).unwrap();
        let mode = match dynimg.color() {
            image::ColorType::Rgba8 => ImageMode::Rgba,
            _ => ImageMode::Rgb,
        };
        PilImage { mode, pixels: dynimg.to_rgba8() }
    }

    fn assert_rgba_eq(got: &RgbaImage, want: &RgbaImage, name: &str) {
        assert_eq!(got.dimensions(), want.dimensions(), "{name} 尺寸不一致");
        let diff = got
            .pixels()
            .zip(want.pixels())
            .flat_map(|(a, b)| (0..4).map(move |c| (a[c] as i32 - b[c] as i32).abs()))
            .filter(|d| *d > 0)
            .count();
        assert_eq!(diff, 0, "{name}: {diff} 个通道值不一致");
    }

    fn region_of(params: &Value) -> Vec<i64> {
        params["region"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect()
    }

    #[test]
    fn 卡牌图像装配夹具全部逐像素一致() {
        let data = std::fs::read_to_string(fixtures_dir().join("manifest.json")).unwrap();
        let cases: Vec<Value> = serde_json::from_str(&data).unwrap();
        assert!(!cases.is_empty());
        for case in &cases {
            let name = case["name"].as_str().unwrap();
            let op = case["op"].as_str().unwrap();
            let params = &case["params"];
            let inputs = &case["inputs"];
            let expected = load_pil(case["output"].as_str().unwrap()).pixels;
            let base = load_pil(inputs["base"].as_str().unwrap()).pixels;
            let mut card = Card::from_image(base);
            match op {
                "paste_image" => {
                    let fg = if let Some(p) = inputs.get("fg").and_then(|v| v.as_str()) {
                        load_pil(p)
                    } else {
                        load_pil(inputs["fg_rgb"].as_str().unwrap())
                    };
                    let transparent: Vec<(i64, i64, i64)> = params
                        .get("transparent")
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .map(|c| {
                                    let c = c.as_array().unwrap();
                                    (
                                        c[0].as_i64().unwrap(),
                                        c[1].as_i64().unwrap(),
                                        c[2].as_i64().unwrap(),
                                    )
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    card.paste_image(
                        &fg,
                        &region_of(params),
                        params["mode"].as_str().unwrap(),
                        &transparent,
                        params.get("extension").and_then(|v| v.as_i64()).unwrap_or(0),
                    );
                }
                "paste_transform" => {
                    let fg = load_pil(inputs["fg"].as_str().unwrap());
                    let t = &params["transform"];
                    let crop: Vec<(String, f64)> = t
                        .get("crop")
                        .and_then(|v| v.as_object())
                        .map(|o| {
                            o.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap())).collect()
                        })
                        .unwrap_or_default();
                    let offset = t
                        .get("offset")
                        .map(|o| {
                            (
                                o["x"].as_f64().unwrap_or(0.0),
                                o["y"].as_f64().unwrap_or(0.0),
                            )
                        })
                        .unwrap_or((0.0, 0.0));
                    card.paste_image_with_transform(
                        &fg,
                        &region_of(params),
                        t.get("scale").and_then(|v| v.as_f64()).unwrap_or(1.0),
                        &crop,
                        t.get("rotation").and_then(|v| v.as_f64()).unwrap_or(0.0),
                        t.get("flip_horizontal").and_then(|v| v.as_bool()).unwrap_or(false),
                        t.get("flip_vertical").and_then(|v| v.as_bool()).unwrap_or(false),
                        offset,
                    );
                }
                "copy_circle" => {
                    let r = load_pil(inputs["ref"].as_str().unwrap());
                    let s = params["source"].as_array().unwrap();
                    let t = params["target"].as_array().unwrap();
                    card.copy_circle_to_image(
                        &r.pixels,
                        (
                            s[0].as_i64().unwrap(),
                            s[1].as_i64().unwrap(),
                            s[2].as_i64().unwrap(),
                        ),
                        (
                            t[0].as_i64().unwrap(),
                            t[1].as_i64().unwrap(),
                            t[2].as_i64().unwrap(),
                        ),
                    );
                }
                "double_line" => {
                    card.draw_double_vertical_line(
                        params["x"].as_i64().unwrap(),
                        params["y"].as_i64().unwrap(),
                        params["height"].as_i64().unwrap(),
                    );
                }
                other => panic!("未知夹具操作: {other}"),
            }
            assert_rgba_eq(&card.image.pixels, &expected, name);
        }
    }

    #[test]
    fn 边界偏移与旧实现一致() {
        let data =
            std::fs::read_to_string(fixtures_dir().join("boundary_offset.json")).unwrap();
        let cases: Vec<Value> = serde_json::from_str(&data).unwrap();
        for case in &cases {
            let vertices: Vec<(f64, f64)> = case["vertices"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| (v[0].as_f64().unwrap(), v[1].as_f64().unwrap()))
                .collect();
            let b = &case["boundary"];
            // Python 端 `boundary.get(k, 0) or 0` 把 None 归零
            let get = |k: &str| b.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
            let got = Card::apply_boundary_offset(
                &vertices,
                get("top"),
                get("bottom"),
                get("left"),
                get("right"),
                1e-6,
            );
            let want: Vec<(f64, f64)> = case["result"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| (v[0].as_f64().unwrap(), v[1].as_f64().unwrap()))
                .collect();
            assert_eq!(got, want);
        }
    }
}
