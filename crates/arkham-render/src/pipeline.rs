//! 渲染入口管线（workspace_manager.generate_card_image 对等）。
//!
//! 步骤：卡背类型短路 → 外部图短路 → 语言切换 → create_card 分发 →
//! 遭遇组图标（需目录配置）→ 页脚信息。CLI 语境没有工作区配置，
//! encounter_groups_dir / footer 配置项均为空（与 golden 生成环境一致）。

use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use serde_json::Value;
use std::path::{Path, PathBuf};

use crate::card::Card;
use crate::card_types::{self, CreatorCtx, Picture};
use crate::compose;
use crate::json::py_truthy;
use crate::resources::{FontManager, ImageManager, ImageMode, PilImage};

/// 渲染管线：拥有资源管理器与配置
pub struct Pipeline {
    pub assets_root: PathBuf,
    pub font_manager: FontManager,
    pub image_manager: ImageManager,
    /// 遭遇组图片目录（工作区配置；CLI 渲染语料时无配置 → None）
    pub encounter_groups_dir: Option<PathBuf>,
    /// 工作区级页脚版权缺省
    pub footer_copyright_default: String,
}

impl Pipeline {
    pub fn new(assets_root: &Path) -> Self {
        Self {
            assets_root: assets_root.to_path_buf(),
            font_manager: FontManager::new(assets_root, "zh"),
            image_manager: ImageManager::new(assets_root),
            encounter_groups_dir: None,
            footer_copyright_default: String::new(),
        }
    }

    /// get_card_base64 对等：解码 picture_base64（或指定字段）为图片
    pub fn get_card_base64(&self, json_data: &Value, field: &str) -> Option<Picture> {
        let picture_base64 = json_data.get(field).and_then(|v| v.as_str()).unwrap_or("");
        if !picture_base64.trim().is_empty() {
            let base64_data = if picture_base64.starts_with("data:image/") {
                picture_base64.splitn(2, ',').nth(1).unwrap_or("")
            } else {
                picture_base64
            };
            let bytes = match base64::engine::general_purpose::STANDARD.decode(base64_data) {
                Ok(b) => b,
                Err(_) => return None, // Python 打印错误后返回 None
            };
            let pil = match crate::jpeg::decode_image_bytes(&bytes) {
                Ok(p) => p,
                Err(_) => return None,
            };
            return Some(Picture::Image(pil));
        }
        // picture_path 相对路径解析（CLI 语境按当前目录）
        let picture_path = json_data
            .get("picture_path")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !picture_path.is_empty() {
            return Some(Picture::Path(picture_path.to_string()));
        }
        None
    }

    /// center_crop_if_larger 对等：大于目标尺寸时中心裁剪
    pub fn center_crop_if_larger(image: &PilImage, target: (i64, i64)) -> PilImage {
        let (tw, th) = target;
        let (iw, ih) = (image.pixels.width() as i64, image.pixels.height() as i64);
        if iw <= tw && ih <= th {
            return image.clone();
        }
        let cw = iw.min(tw);
        let ch = ih.min(th);
        let left = (iw - cw).div_euclid(2);
        let top = (ih - ch).div_euclid(2);
        PilImage {
            mode: image.mode,
            pixels: compose::crop_py(
                &image.pixels,
                (left as f64, top as f64, (left + cw) as f64, (top + ch) as f64),
            ),
        }
    }

    /// generate_card_image 对等（silence=False 路径）
    pub fn generate_card_image(&mut self, json_data: &Value) -> Result<Card> {
        self.generate_card_image_impl(json_data, false)
    }

    /// create_card_bottom_map 对等：silence 渲染无文字底图（导出出血用）。
    /// 旧实现 hack：底图不画生命/理智（-999 哨兵），支援卡仅在原有值时置位。
    pub fn generate_card_bottom_map(&mut self, json_data: &Value) -> Result<Card> {
        let mut json = json_data.clone();
        let card_type = json.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let get_i64 = |j: &Value, k: &str| j.get(k).and_then(|v| v.as_i64()).unwrap_or(-1);
        if card_type == "支援卡" {
            if get_i64(&json, "health") != -1 || get_i64(&json, "horror") != -1 {
                json["health"] = Value::from(-999);
                json["horror"] = Value::from(-999);
            }
        } else {
            json["health"] = Value::from(-999);
            json["horror"] = Value::from(-999);
        }
        self.font_manager.silence = true;
        let result = self.generate_card_image_impl(&json, true);
        self.font_manager.silence = false;
        result
    }

    fn generate_card_image_impl(&mut self, json_data: &Value, silence: bool) -> Result<Card> {
        let card_type = json_data
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        // 卡背类型短路
        let cardback_filename = match card_type.as_str() {
            "玩家卡背" => Some("cardback/player-back.jpg"),
            "遭遇卡背" => Some("cardback/encounter-back.jpg"),
            "定制卡背" => Some("cardback/upgrade-back.png"),
            "敌库卡背" => Some("cardback/enemy-back.png"),
            _ => None,
        };
        if let Some(filename) = cardback_filename {
            let path = self.assets_root.join(filename);
            if !path.exists() {
                bail!("遭遇卡背图片不存在: {}", filename);
            }
            let pil = crate::jpeg::open_image_path(&path)
                .with_context(|| format!("打开卡背失败: {filename}"))?;
            let pil = Self::center_crop_if_larger(&pil, (739, 1049));
            return Ok(Card::from_pil_image(pil));
        }

        // 外部图短路
        if json_data.get("use_external_image").and_then(|v| v.as_i64()) == Some(1) {
            if let Some(Picture::Image(external)) = self.get_card_base64(json_data, "external_image")
            {
                let target: (i64, i64) = if matches!(
                    card_type.as_str(),
                    "调查员" | "调查员卡" | "调查员背面" | "调查员卡背" | "密谋卡"
                        | "密谋卡-大画" | "场景卡" | "场景卡-大画"
                ) {
                    (1049, 739)
                } else {
                    (739, 1049)
                };
                let (tw, th) = target;
                let (sw, sh) = (
                    external.pixels.width() as f64,
                    external.pixels.height() as f64,
                );
                let src_ratio = sw / sh;
                let target_ratio = tw as f64 / th as f64;
                // 等比例缩放（int() 向零截断）
                let (new_w, new_h) = if src_ratio > target_ratio {
                    (((src_ratio * th as f64) as i64), th)
                } else {
                    (tw, ((tw as f64 / src_ratio) as i64))
                };
                let resized = compose::resize_lanczos(
                    &external.pixels,
                    new_w.max(1) as u32,
                    new_h.max(1) as u32,
                );
                // 居中裁剪
                let left = ((new_w - tw).div_euclid(2)).max(0);
                let top = ((new_h - th).div_euclid(2)).max(0);
                let cropped = compose::crop_py(
                    &resized,
                    (left as f64, top as f64, (left + tw) as f64, (top + th) as f64),
                );
                return Ok(Card::from_pil_image(PilImage {
                    mode: external.mode,
                    pixels: cropped,
                }));
            }
        }

        // 语言切换
        let language = json_data
            .get("language")
            .and_then(|v| v.as_str())
            .unwrap_or("zh");
        self.font_manager.set_lang(language);

        // create_card 分发
        let picture = self.get_card_base64(json_data, "picture_base64");
        let mut card = {
            let mut ctx = CreatorCtx {
                font_manager: &mut self.font_manager,
                image_manager: &mut self.image_manager,
                image_mode: 0,
                transparent_encounter: false,
                transparent_background: false,
            };
            card_types::create_card(&mut ctx, json_data.clone(), picture)?
        };

        // 遭遇组图标（需要工作区目录配置；语料/golden 环境无配置 → 跳过）
        let encounter_group = json_data
            .get("encounter_group")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if !encounter_group.is_empty() {
            if let Some(dir) = &self.encounter_groups_dir {
                let path = dir.join(format!("{encounter_group}.png"));
                if path.exists() {
                    let img = image::open(&path)?;
                    let pil = PilImage { mode: ImageMode::Rgba, pixels: img.to_rgba8() };
                    card.set_encounter_icon(&mut self.image_manager, Some(&pil), None, None);
                }
            }
        }

        // 页脚信息
        let get_str = |k: &str| -> String {
            json_data
                .get(k)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        };
        // silence（底图）渲染时页脚信息全空（对等旧 if not silence 分支）
        let (illustrator, footer_copyright, encounter_group_number, card_number) = if silence {
            (String::new(), String::new(), String::new(), String::new())
        } else {
            let mut footer_copyright = get_str("footer_copyright");
            if footer_copyright.is_empty() {
                footer_copyright = self.footer_copyright_default.clone();
            }
            (
                get_str("illustrator"),
                footer_copyright,
                get_str("encounter_group_number"),
                get_str("card_number"),
            )
        };

        // 调查员小卡为纯图片卡牌，不绘制页脚
        if card_type != "调查员小卡" {
            // footer_icon_path / footer_icon_dir 配置（CLI 语境无配置）
            let footer_icon_font_value = {
                let v = get_str("footer_icon_font");
                if v.is_empty() { None } else { Some(v) }
            };
            let footer_icon: Option<PilImage> = if footer_icon_font_value.is_none() {
                let footer_icon_name = get_str("footer_icon_path");
                if !footer_icon_name.is_empty() {
                    let path = Path::new(&footer_icon_name);
                    if path.exists() {
                        image::open(path).ok().map(|img| PilImage {
                            mode: ImageMode::Rgba,
                            pixels: img.to_rgba8(),
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            // 调查员大画页脚样式
            let mut footer_effects: Option<Vec<Value>> = None;
            let mut footer_opacity: Option<i64> = None;
            let mut footer_font_color: Option<[u8; 3]> = None;
            if card_type == "调查员" {
                let footer_style = json_data
                    .get("investigator_footer_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or("normal");
                if footer_style == "big-art" {
                    footer_effects = Some(vec![
                        serde_json::json!({"type": "glow", "size": 8, "spread": 22,
                            "opacity": 36, "color": [3, 0, 0]}),
                        serde_json::json!({"type": "stroke", "size": 2, "opacity": 63,
                            "color": [165, 157, 153]}),
                    ]);
                    footer_opacity = Some(75);
                    footer_font_color = Some([3, 0, 0]);
                }
            }

            card.set_footer_information(
                &mut self.font_manager,
                &mut self.image_manager,
                &illustrator,
                &footer_copyright,
                &encounter_group_number,
                &card_number,
                footer_icon.as_ref(),
                footer_icon_font_value.as_deref(),
                footer_effects,
                footer_opacity,
                footer_font_color,
            )?;
        }
        Ok(card)
    }

    /// generate_double_sided_card_image 对等：返回 (正面, 背面)
    pub fn generate_double_sided_card_image(
        &mut self,
        json_data: &Value,
    ) -> Result<(Card, Option<Card>)> {
        let front_card = self
            .generate_card_image(json_data)
            .map_err(|e| anyhow!("生成正面卡牌失败: {e}"))?;
        let Some(back_json) = Self::build_back_json(json_data) else {
            return Ok((front_card, None));
        };
        let back_card = self
            .generate_card_image(&back_json)
            .map_err(|e| anyhow!("生成背面卡牌失败: {e}"))?;
        Ok((front_card, Some(back_card)))
    }

    /// 双面卡背面 JSON 构造（version/front_name/is_back 继承 + 共享插画规则）
    pub fn build_back_json(json_data: &Value) -> Option<Value> {
        let back_obj = json_data.get("back").filter(|v| py_truthy(v))?;
        let mut back_json = back_obj.clone();
        if back_json.get("version").is_none() {
            back_json["version"] = json_data
                .get("version")
                .cloned()
                .unwrap_or_else(|| Value::String("2.0".into()));
        }
        if back_json.get("front_name").is_none() {
            if let Some(Value::String(name)) = json_data.get("name") {
                back_json["front_name"] = Value::String(name.clone());
            }
        }
        back_json["is_back"] = Value::Bool(true);
        // 共享正面插画
        let share_flag = match back_json.get("share_front_picture") {
            Some(Value::String(s)) => s == "1",
            Some(v) => py_truthy(v),
            None => false,
        };
        if share_flag {
            if let Some(pb) = json_data.get("picture_base64").filter(|v| py_truthy(v)) {
                back_json["picture_base64"] = pb.clone();
            }
            if let Some(pl) = json_data.get("picture_layout").filter(|v| py_truthy(v)) {
                back_json["picture_layout"] = pl.clone();
            }
            back_json["is_back"] = Value::Bool(true);
            let has_filter = back_json
                .get("image_filter")
                .map(py_truthy)
                .unwrap_or(false);
            if !has_filter {
                back_json["image_filter"] = Value::String("grayscale".into());
            }
        }
        Some(back_json)
    }

    /// 单面导出（对等旧 ExportHelper.export_card）：
    /// 完整渲染取文字层 + silence 底图出血 + 文字层重绘 + 图像调整
    pub fn export_card_image(
        &mut self,
        json_data: &Value,
        params: &crate::export::ExportParams,
    ) -> Result<image::RgbaImage> {
        // 旧实现先预处理再渲染（渲染内部会再跑一次，预处理幂等）
        let processed = crate::json::preprocessing_json(json_data.clone())?;
        let layer = self.generate_card_image(&processed)?;
        let bottom = self.generate_card_bottom_map(&processed)?;
        let bled = crate::export::standard::bleeding(
            params,
            &mut self.image_manager,
            &processed,
            bottom.image.pixels,
        )?;
        let out = crate::export::text_layer::draw_text_layer(
            params,
            &mut self.font_manager,
            &layer,
            bled,
        )?;
        Ok(crate::export::adjust::apply_image_adjustments(
            out,
            params.saturation,
            params.brightness,
            params.gamma,
        ))
    }

    /// 双面导出（对等旧 export_double_sided_card）：返回 (正面, 背面)
    pub fn export_double_sided_card_image(
        &mut self,
        json_data: &Value,
        params: &crate::export::ExportParams,
    ) -> Result<(image::RgbaImage, Option<image::RgbaImage>)> {
        let version = json_data
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if version != "2.0" {
            bail!("该卡牌不是双面卡牌（version != 2.0）");
        }
        let processed = crate::json::preprocessing_json(json_data.clone())?;
        let front = self.export_card_image(&processed, params)?;
        let back = match Self::build_back_json(&processed) {
            Some(mut back_json) => {
                if back_json.get("language").is_none() {
                    back_json["language"] = processed
                        .get("language")
                        .cloned()
                        .unwrap_or_else(|| Value::String("zh".into()));
                }
                Some(self.export_card_image(&back_json, params)?)
            }
            None => None,
        };
        Ok((front, back))
    }
}
