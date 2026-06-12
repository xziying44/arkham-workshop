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
use crate::layout::{DrawObject, RenderItem, TextObject};
use crate::resources::{FontManager, ImageManager, ImageMode, PilImage};
use crate::rich_text::{
    ColorSpec, DrawOptions, LineRenderItem, RichTextRenderer, TextAlignment,
};
use anyhow::Result;
use serde_json::Value;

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
    /// 最近一次渲染项（前端交互/文字层元数据用）
    pub last_render_list: Vec<CardRenderItem>,
}

/// last_render_list 条目：块文本（draw_text）或单行文本（draw_*_text）
#[derive(Debug, Clone)]
pub enum CardRenderItem {
    Block(RenderItem),
    Line(LineRenderItem),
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
            last_render_list: Vec::new(),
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
            last_render_list: Vec::new(),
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
    /// 文本样式可选参数（Python 关键字参数的打包）
    pub fn text_style() -> TextStyle {
        TextStyle::default()
    }

    /// draw_centered_text 对等：居中绘制单行文字
    #[allow(clippy::too_many_arguments)]
    pub fn draw_centered_text(
        &mut self,
        font_manager: &mut FontManager,
        image_manager: &ImageManager,
        position: (i64, i64),
        text: &str,
        font_name: &str,
        font_size: i64,
        font_color: ColorSpec,
        style: &TextStyle,
    ) -> Result<()> {
        if font_manager.silence && !style.underline {
            return Ok(());
        }
        let lang_is_zh =
            matches!(font_manager.lang.as_deref(), Some("zh") | Some("zh-CHT"));
        let (mut font_size, mut position) = (font_size, position);
        if !lang_is_zh && font_name == "副标题字体" {
            font_size -= 3;
            position = (position.0, position.1 - 1);
        }
        let font_color = default_text_color(font_color);
        let lang_font = font_manager.get_lang_font(font_name);
        let lang = font_manager.lang.clone().unwrap_or_else(|| "zh".into());
        let options = DrawOptions {
            font_name: lang_font.name.clone(),
            font_size: py_int(font_size as f64 * lang_font.size_percent),
            font_color,
            has_border: style.has_border,
            border_color: style.border_color.clone(),
            border_width: style.border_width,
            has_underline: style.underline,
            opacity: style.opacity,
            effects: style.effects.clone(),
        };
        let mut renderer =
            RichTextRenderer::new(font_manager, image_manager, &mut self.image, &lang);
        let items = renderer.draw_line(
            text,
            (position.0, position.1 + lang_font.vertical_offset),
            TextAlignment::Center,
            &options,
            style.vertical,
            1.2,
            Some(style.max_length.unwrap_or(self.width)),
        )?;
        self.last_render_list.extend(items.into_iter().map(CardRenderItem::Line));
        Ok(())
    }

    /// draw_left_text 对等：左对齐绘制单行文字
    #[allow(clippy::too_many_arguments)]
    pub fn draw_left_text(
        &mut self,
        font_manager: &mut FontManager,
        image_manager: &ImageManager,
        position: (i64, i64),
        text: &str,
        font_name: &str,
        font_size: i64,
        font_color: ColorSpec,
        style: &TextStyle,
    ) -> Result<()> {
        if font_manager.silence {
            return Ok(());
        }
        let font_color = default_text_color(font_color);
        let lang_font = font_manager.get_lang_font(font_name);
        let lang = font_manager.lang.clone().unwrap_or_else(|| "zh".into());
        let options = DrawOptions {
            font_name: lang_font.name.clone(),
            font_size: py_int(font_size as f64 * lang_font.size_percent),
            font_color,
            has_border: style.has_border,
            border_color: style.border_color.clone(),
            border_width: style.border_width,
            has_underline: false,
            opacity: style.opacity,
            effects: style.effects.clone(),
        };
        let mut renderer =
            RichTextRenderer::new(font_manager, image_manager, &mut self.image, &lang);
        let items = renderer.draw_line(
            text,
            (position.0, position.1 + lang_font.vertical_offset),
            TextAlignment::Left,
            &options,
            false,
            1.2,
            Some(style.max_length.unwrap_or(self.width)),
        )?;
        self.last_render_list.extend(items.into_iter().map(CardRenderItem::Line));
        Ok(())
    }

    /// draw_text 对等：多边形区域内绘制富文本
    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &mut self,
        font_manager: &mut FontManager,
        image_manager: &ImageManager,
        text: &str,
        vertices: &[(f64, f64)],
        default_font_name: &str,
        default_size: i64,
        color: ColorSpec,
        padding: i64,
        boundary_offset: Option<&serde_json::Map<String, Value>>,
        opacity: i64,
        effects: Option<Vec<Value>>,
    ) -> Result<()> {
        let vertices: Vec<(f64, f64)> = match boundary_offset {
            Some(b) => {
                // boundary.get(key, 0) or 0：None/缺失都归零
                let off = |k: &str| -> f64 {
                    b.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0)
                };
                Self::apply_boundary_offset(
                    vertices,
                    off("top"),
                    off("bottom"),
                    off("left"),
                    off("right"),
                    1e-6,
                )
            }
            None => vertices.to_vec(),
        };
        // 旧格式 relish 兼容（密谋/场景/故事卡）
        let mut text = text.to_string();
        if (matches!(self.card_type.as_str(), "密谋卡" | "场景卡") && self.is_back)
            || self.card_type == "故事卡"
        {
            text = regex::Regex::new(r"(?s)<relish>(.*?)</relish>")
                .unwrap()
                .replace_all(
                    &text,
                    "<flavor align=\"left\" quote=\"true\" flex=\"false\">${1}</flavor>",
                )
                .into_owned();
        } else if matches!(self.card_type.as_str(), "密谋卡" | "场景卡") && !self.is_back {
            text = regex::Regex::new(r"(?s)<relish>(.*?)</relish>")
                .unwrap()
                .replace_all(
                    &text,
                    "<flavor align=\"left\" padding=\"0\"  flex=\"false\">${1}</flavor>",
                )
                .into_owned();
        }
        let color = default_text_color(color);
        let lang_font = font_manager.get_lang_font(default_font_name);
        let lang = font_manager.lang.clone().unwrap_or_else(|| "zh".into());
        let options = DrawOptions {
            font_name: lang_font.name.clone(),
            font_size: py_int(default_size as f64 * lang_font.size_percent),
            font_color: color,
            opacity,
            effects,
            ..DrawOptions::default()
        };
        let mut renderer =
            RichTextRenderer::new(font_manager, image_manager, &mut self.image, &lang);
        let items = renderer.draw_complex_text(&text, &vertices, padding, &options, false)?;
        self.last_render_list.extend(items.into_iter().map(CardRenderItem::Block));
        Ok(())
    }

    /// create_left_text_mark 对等：制作靠左文本透明图层（按内容裁剪高度）
    pub fn create_left_text_mark(
        &self,
        font_manager: &mut FontManager,
        image_manager: &ImageManager,
        width: i64,
        text: &str,
        font_name: &str,
        font_size: i64,
        font_color: ColorSpec,
    ) -> Result<PilImage> {
        let h = self.image.pixels.height() as i64;
        let mut layer = PilImage {
            mode: ImageMode::Rgba,
            pixels: RgbaImage::new(width.max(0) as u32, h as u32),
        };
        let lang = font_manager.lang.clone().unwrap_or_else(|| "zh".into());
        let options = DrawOptions {
            font_name: font_name.to_string(),
            font_size,
            font_color,
            ..DrawOptions::default()
        };
        {
            let mut renderer =
                RichTextRenderer::new(font_manager, image_manager, &mut layer, &lang);
            renderer.draw_complex_text(
                text,
                &[(0.0, 0.0), (width as f64, 0.0), (width as f64, h as f64), (0.0, h as f64)],
                0,
                &options,
                true,
            )?;
        }
        // Image.getbbox：任一通道非零的包围盒；None 时退化为 (0,0,1,1)
        let bbox_bottom = pil_getbbox(&layer.pixels).map(|b| b.3).unwrap_or(1);
        layer.pixels = crop_py(&layer.pixels, (0.0, 0.0, width as f64, bbox_bottom as f64));
        Ok(layer)
    }

    /// _paste_by_center 对等：按中心点粘贴（contain）
    pub fn paste_by_center(&mut self, image: &PilImage, center: (i64, i64), size: (i64, i64)) {
        let x = center.0 - size.0.div_euclid(2);
        let y = center.1 - size.1.div_euclid(2);
        self.paste_image(image, &[x, y, size.0, size.1], "contain", &[], 0);
    }

    /// invert_rgba_image 对等：RGB 取反，alpha 不变
    pub fn invert_rgba_image(img: &PilImage) -> PilImage {
        let mut out = img.clone();
        for p in out.pixels.pixels_mut() {
            p[0] = 255 - p[0];
            p[1] = 255 - p[1];
            p[2] = 255 - p[2];
        }
        out
    }

    /// paste_with_multiply_blend 对等：正片叠底 + 覆盖层 alpha 蒙版
    pub fn paste_with_multiply_blend(&mut self, overlay: &PilImage, position: (i64, i64)) {
        let (x, y) = position;
        let (w, h) = overlay.pixels.dimensions();
        // base_crop = self.image.convert('RGB').crop(...)（RGBA 画布 RGB 部分）
        let base = crop_py(
            &self.image.pixels,
            (x as f64, y as f64, (x + w as i64) as f64, (y + h as i64) as f64),
        );
        // ImageChops.multiply：逐通道 MULDIV255；RGB 模式 alpha 不参与（恒 255）
        let mut blended = RgbaImage::new(w, h);
        for ((b, o), out) in base.pixels().zip(overlay.pixels.pixels()).zip(blended.pixels_mut())
        {
            for c in 0..3 {
                let tmp = b[c] as u32 * o[c] as u32 + 128;
                out[c] = (((tmp >> 8) + tmp) >> 8) as u8;
            }
            out[3] = 255;
        }
        // paste(blended, position, mask=overlay.alpha)
        let mut mask = GrayImage::new(w, h);
        for (m, p) in mask.pixels_mut().zip(overlay.pixels.pixels()) {
            m[0] = p[3];
        }
        paste_masked_l(&mut self.image.pixels, &blended, &mask, x, y);
    }

    /// add_submit_icon 对等：添加投入图标
    pub fn add_submit_icon(&mut self, image_manager: &mut ImageManager, name: &str) {
        if !matches!(name, "意志" | "战力" | "敏捷" | "智力" | "狂野") {
            return;
        }
        let mut ui_name = format!("投入-{}-{}", self.card_class, name);
        if matches!(self.card_type.as_str(), "大画-事件卡" | "大画-支援卡" | "大画-技能卡") {
            ui_name = format!("投入-大画卡-{}-{}", self.card_class, name);
        }
        if let Some(img) = image_manager.get_image(&ui_name).cloned() {
            self.paste_image(&img, &[0, 167 + self.submit_index * 80], "contain", &[], 0);
        }
        self.submit_index += 1;
    }

    /// set_card_level 对等：设置卡牌等级
    pub fn set_card_level(&mut self, image_manager: &mut ImageManager, level: Option<i64>) {
        if self.card_type == "大画-技能卡" {
            let mut ui_name = format!("大画-等级框-{}", self.card_class);
            if self.card_class == "弱点" {
                ui_name += "-无等级";
            } else if let Some(l) = level.filter(|l| (1..6).contains(l)) {
                ui_name += &format!("-等级{l}");
            } else {
                ui_name += "-无等级";
            }
            if let Some(img) = image_manager.get_image(&ui_name).cloned() {
                self.paste_image(&img, &[-4, 12], "contain", &[], 0);
            }
            return;
        }
        if matches!(self.card_type.as_str(), "大画-事件卡" | "大画-支援卡") {
            let mut ui_name = format!("大画-费用框-{}", self.card_class);
            if self.card_class == "弱点" {
                ui_name += "-无等级";
            } else if let Some(l) = level.filter(|l| (1..6).contains(l)) {
                ui_name += &format!("-等级{l}");
            } else {
                ui_name += "-无等级";
            }
            if let Some(img) = image_manager.get_image(&ui_name).cloned() {
                self.paste_image(&img, &[0, 0], "contain", &[], 0);
            }
            return;
        }
        if level == Some(-2)
            && matches!(self.card_type.as_str(), "事件卡" | "支援卡" | "技能卡")
        {
            // 定制标
            let (position, type_name, position_none): ((i64, i64), &str, (i64, i64)) =
                match self.card_type.as_str() {
                    "事件卡" => ((16, 13), "事件支援", (12, 12)),
                    "支援卡" => ((16, 13), "事件支援", (12, 12)),
                    _ => ((12, 55), "技能", (15, 55)),
                };
            let custom = image_manager
                .get_image(&format!("定制标-{}-{}", type_name, self.card_class))
                .cloned();
            let (img, position) = match custom {
                Some(img) => (Some(img), position),
                None => (
                    image_manager
                        .get_image(&format!("{}-无等级", self.card_type))
                        .cloned(),
                    position_none,
                ),
            };
            if let Some(img) = img {
                self.paste_image(&img, &[position.0, position.1], "contain", &[], 0);
            }
        } else {
            // 其他
            let (position_level, position_none): ((i64, i64), (i64, i64)) =
                match self.card_type.as_str() {
                    "事件卡" => {
                        if self.card_class == "多职阶" {
                            ((25, 74), (12, 12))
                        } else {
                            ((25, 73), (12, 12))
                        }
                    }
                    "支援卡" => ((25, 77), (12, 12)),
                    _ => ((25, 77), (15, 55)),
                };
            if let Some(l) = level.filter(|l| (1..6).contains(l)) {
                if let Some(img) = image_manager
                    .get_image(&format!("{}-等级{}", self.card_type, l))
                    .cloned()
                {
                    self.paste_image(
                        &img,
                        &[position_level.0, position_level.1],
                        "contain",
                        &[],
                        0,
                    );
                }
            } else if level != Some(0) {
                if let Some(img) = image_manager
                    .get_image(&format!("{}-无等级", self.card_type))
                    .cloned()
                {
                    self.paste_image(
                        &img,
                        &[position_none.0, position_none.1],
                        "contain",
                        &[],
                        0,
                    );
                }
            }
        }
    }

    /// add_slots 对等：添加槽位
    pub fn add_slots(&mut self, image_manager: &mut ImageManager, slots: &str) {
        if !matches!(
            slots,
            "双手" | "双法术" | "塔罗" | "手部" | "法术" | "盟友" | "身体" | "饰品"
        ) {
            return;
        }
        if self.card_type == "大画-支援卡" {
            if let Some(img) = image_manager.get_image(&format!("大画-槽位-{slots}")).cloned() {
                self.paste_image(&img, &[646 - self.slots_index * 50, 42], "contain", &[], 0);
            }
            self.slots_index += 1;
            return;
        }
        if let Some(img) = image_manager.get_image(&format!("槽位-{slots}")).cloned() {
            self.paste_image(&img, &[603 - self.slots_index * 105, 900], "contain", &[], 0);
        }
        self.slots_index += 1;
    }

    /// set_basic_weakness_icon 对等：基础弱点图标
    pub fn set_basic_weakness_icon(&mut self, image_manager: &mut ImageManager) {
        let (im, ps): (Option<PilImage>, (i64, i64)) = match self.card_type.as_str() {
            "技能卡" => (image_manager.get_image("遭遇组-基础弱点-1").cloned(), (631, 15)),
            "事件卡" => (image_manager.get_image("遭遇组-基础弱点-1").cloned(), (324, 495)),
            "支援卡" => (image_manager.get_image("遭遇组-基础弱点-1").cloned(), (637, 3)),
            "诡计卡" => (image_manager.get_image("遭遇组-基础弱点-2").cloned(), (311, 490)),
            _ => (None, (0, 0)),
        };
        if let Some(im) = im {
            self.paste_image(&im, &[ps.0, ps.1], "contain", &[], 0);
        }
    }

    /// set_subclass_icon 对等：多职阶子职业图标（从右到左）
    pub fn set_subclass_icon(&mut self, image_manager: &mut ImageManager, subclass: &[String]) {
        if subclass.is_empty() {
            return;
        }
        self.subclass_num = subclass.len() as i64;
        let start_ps: (i64, i64) = match self.card_type.as_str() {
            "支援卡" => (634, 4),
            "事件卡" => {
                if subclass.len() == 3 {
                    (418, 498)
                } else {
                    (368, 498)
                }
            }
            _ => (0, 0),
        };
        for i in 0..subclass.len() {
            let item = &subclass[subclass.len() - i - 1];
            if let Some(im) = image_manager.get_image(&format!("多职阶-{item}")).cloned() {
                self.paste_image(
                    &im,
                    &[start_ps.0 - i as i64 * 89, start_ps.1],
                    "contain",
                    &[],
                    0,
                );
            }
        }
    }

    /// set_location_icon 对等：地点图标（0 为地点本体，1-6 为连接符号）
    pub fn set_location_icon(&mut self, image_manager: &mut ImageManager, index: i64, icon: &str) {
        let link_position: [(i64, i64); 6] =
            [(129, 932), (211, 917), (293, 910), (375, 910), (457, 917), (539, 932)];
        let im = image_manager.get_image(&format!("地点标识-{icon}")).cloned();
        if index == 0 {
            if let Some(base) = image_manager.get_image("地点标识-标识底").cloned() {
                self.paste_image(&base, &[15, 8], "contain", &[], 0);
            }
            if let Some(im) = im {
                self.paste_image(&im, &[21, 14, 70, 70], "contain", &[], 0);
            }
        } else if (1..7).contains(&index) {
            if let Some(im) = im {
                let p = link_position[(index - 1) as usize];
                self.paste_image(&im, &[p.0, p.1], "contain", &[], 0);
            }
        }
    }

    /// set_encounter_icon 对等：遭遇组图标（名称或现成图像）
    pub fn set_encounter_icon(
        &mut self,
        image_manager: &mut ImageManager,
        icon: Option<&PilImage>,
        icon_name: Option<&str>,
        size: Option<(i64, i64)>,
    ) {
        let im: Option<PilImage> = match (icon, icon_name) {
            (Some(img), _) => Some(img.clone()),
            (None, Some(name)) => image_manager.get_image(name).cloned(),
            (None, None) => return,
        };
        // 各卡型中心点与默认大小
        let config: Option<((i64, i64), (i64, i64))> = match self.card_type.as_str() {
            "地点卡" => Some(((370, 518), (60, 60))),
            "敌人卡" => Some(((369, 574), (60, 60))),
            "诡计卡" => {
                if self.card_class == "弱点" {
                    if let Some(ui) = image_manager.get_image("弱点-诡计卡-遭遇组").cloned() {
                        self.paste_by_center(&ui, (371, 530), (122, 73));
                    }
                }
                Some(((372, 536), (60, 60)))
            }
            "故事卡" => Some(((642, 98), (60, 60))),
            "冒险参考卡" => Some(((372, 152), (60, 60))),
            "密谋卡" => {
                if !self.is_back && self.is_mirror {
                    Some(((282 + 26, 83), (60, 60)))
                } else if self.is_back {
                    Some(((98, 140), (68, 68)))
                } else {
                    Some(((742, 85), (60, 60)))
                }
            }
            "场景卡" => {
                if !self.is_back && self.is_mirror {
                    Some(((742 + 26, 85), (60, 60)))
                } else if self.is_back {
                    Some(((98, 140), (68, 68)))
                } else {
                    Some(((282, 83), (60, 60)))
                }
            }
            "密谋卡-大画" => Some(((106, 448), (72, 72))),
            "场景卡-大画" => Some(((106, 503), (82, 82))),
            "支援卡" if self.card_class == "中立" => {
                if let Some(ui) = image_manager.get_image("支援卡-遭遇组").cloned() {
                    self.paste_by_center(&ui, (671, 44), (88, 88));
                }
                Some(((672, 40), (60, 60)))
            }
            _ => None,
        };
        if let (Some((center, default_size)), Some(im)) = (config, im) {
            self.paste_by_center(&im, center, size.unwrap_or(default_size));
        }
    }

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


/// 文本样式可选参数包（Python 关键字默认参数）
#[derive(Debug, Clone)]
pub struct TextStyle {
    pub has_border: bool,
    pub border_width: i64,
    pub border_color: ColorSpec,
    pub underline: bool,
    pub vertical: bool,
    pub max_length: Option<i64>,
    pub opacity: i64,
    pub effects: Option<Vec<Value>>,
}

impl Default for TextStyle {
    fn default() -> Self {
        TextStyle {
            has_border: false,
            border_width: 1,
            border_color: ColorSpec::Rgb([0, 0, 0]),
            underline: false,
            vertical: false,
            max_length: None,
            opacity: 100,
            effects: None,
        }
    }
}

/// font_color == (0,0,0) → (35,31,32)（仅元组形态匹配，与 Python == 一致）
fn default_text_color(color: ColorSpec) -> ColorSpec {
    if color == ColorSpec::Rgb([0, 0, 0]) {
        ColorSpec::Rgb([35, 31, 32])
    } else {
        color
    }
}

/// PIL Image.getbbox 对等：任一通道非零像素的包围盒 (l, t, r, b)，全零返回 None
fn pil_getbbox(img: &RgbaImage) -> Option<(i64, i64, i64, i64)> {
    let (w, h) = img.dimensions();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (i64::MAX, i64::MAX, -1i64, -1i64);
    for (x, y, p) in img.enumerate_pixels() {
        if p[0] != 0 || p[1] != 0 || p[2] != 0 || p[3] != 0 {
            min_x = min_x.min(x as i64);
            min_y = min_y.min(y as i64);
            max_x = max_x.max(x as i64);
            max_y = max_y.max(y as i64);
        }
    }
    let _ = (w, h);
    if max_x < 0 {
        None
    } else {
        Some((min_x, min_y, max_x + 1, max_y + 1))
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
