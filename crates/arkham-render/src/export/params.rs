//! 导出参数：格式/规格/出血/DPI 解析与像素尺寸计算（对等旧 ExportHelper 参数层）

use anyhow::{bail, Result};
use serde_json::Value;

/// 毫米/英寸转换比
pub const MM_PER_INCH: f64 = 25.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Jpg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportSize {
    Size61x88,
    Size61p5x88,
    Size62x88,
    /// 标准扑克牌尺寸 63.5mm × 88.9mm
    Poker,
}

impl ExportSize {
    /// 预设物理尺寸 (宽, 高)，单位 mm
    pub fn mm(&self) -> (f64, f64) {
        match self {
            ExportSize::Size61x88 => (61.0, 88.0),
            ExportSize::Size61p5x88 => (61.5, 88.0),
            ExportSize::Size62x88 => (62.0, 88.0),
            ExportSize::Poker => (63.5, 88.9),
        }
    }

    /// 旧栈枚举值字符串（前端配置即此格式）
    pub fn label(&self) -> &'static str {
        match self {
            ExportSize::Size61x88 => "61mm × 88mm",
            ExportSize::Size61p5x88 => "61.5mm × 88mm",
            ExportSize::Size62x88 => "62mm × 88mm",
            ExportSize::Poker => "63.5mm × 88.9mm (2.5″ × 3.5″)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportBleed {
    None,
    TwoMm,
    ThreeMm,
}

impl ExportBleed {
    pub fn mm(&self) -> f64 {
        match self {
            ExportBleed::None => 0.0,
            ExportBleed::TwoMm => 2.0,
            ExportBleed::ThreeMm => 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BleedMode {
    /// 裁剪模式：保持图片比例，裁剪多余部分
    Crop,
    /// 拉伸模式：拉伸图片填满整个尺寸
    Stretch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BleedModel {
    /// 镜像出血（本地算法）
    Mirror,
    /// LaMa 模型出血（外部服务，仅接口不实调）
    Lama,
}

/// 解析后的导出参数（对等旧 ExportHelper.__init__ 的解析与预计算）
#[derive(Debug, Clone)]
pub struct ExportParams {
    pub format: ExportFormat,
    /// JPG 质量 0-100
    pub quality: u8,
    pub size: ExportSize,
    pub dpi: u32,
    pub bleed: ExportBleed,
    pub bleed_mode: BleedMode,
    pub bleed_model: BleedModel,
    pub saturation: f64,
    pub brightness: f64,
    pub gamma: f64,
    /// 预计算的最终像素尺寸
    pub pixel_width: u32,
    pub pixel_height: u32,
}

/// Python round 语义（银行家舍入：.5 取偶）
fn py_round(v: f64) -> u32 {
    v.round_ties_even() as u32
}

/// 规格+出血+DPI → 像素尺寸（对等旧 calculate_pixel_dimensions）
pub fn calculate_pixel_dimensions(dpi: u32, bleed: ExportBleed, size: ExportSize) -> (u32, u32) {
    let (w_mm, h_mm) = size.mm();
    physical_to_pixel(dpi, bleed, w_mm, h_mm)
}

/// 任意物理尺寸 + 出血 → 像素（调查员小卡固定 41×63mm 用此入口）
pub fn physical_to_pixel(dpi: u32, bleed: ExportBleed, w_mm: f64, h_mm: f64) -> (u32, u32) {
    let total_w = w_mm + 2.0 * bleed.mm();
    let total_h = h_mm + 2.0 * bleed.mm();
    (
        py_round(total_w / MM_PER_INCH * dpi as f64),
        py_round(total_h / MM_PER_INCH * dpi as f64),
    )
}

fn get_str<'a>(config: &'a Value, key: &str, default: &'a str) -> &'a str {
    config.get(key).and_then(|v| v.as_str()).unwrap_or(default)
}

fn get_f64(config: &Value, key: &str, default: f64) -> f64 {
    config.get(key).and_then(|v| v.as_f64()).unwrap_or(default)
}

impl ExportParams {
    /// 从导出参数 JSON 解析（对等旧 _parse_enum：值匹配 + 大写名称匹配）
    pub fn from_json(config: &Value) -> Result<Self> {
        let format = match get_str(config, "format", "PNG").to_uppercase().as_str() {
            "PNG" => ExportFormat::Png,
            "JPG" | "JPEG" => ExportFormat::Jpg,
            other => bail!("无效的参数 '格式': '{other}'。有效选项为: 'PNG', 'JPG'"),
        };

        let quality = get_f64(config, "quality", 95.0) as i64;
        if !(0..=100).contains(&quality) {
            bail!("导出质量 (quality) 必须在 0 到 100 之间。");
        }

        let size = match get_str(config, "size", ExportSize::Poker.label()) {
            "61mm × 88mm" => ExportSize::Size61x88,
            "61.5mm × 88mm" => ExportSize::Size61p5x88,
            "62mm × 88mm" => ExportSize::Size62x88,
            "63.5mm × 88.9mm (2.5″ × 3.5″)" => ExportSize::Poker,
            other => bail!("无效的参数 '规格': '{other}'"),
        };

        let dpi = get_f64(config, "dpi", 300.0) as i64;
        if dpi <= 0 {
            bail!("DPI 必须是正数。");
        }

        // 出血支持数字或字符串数字
        let bleed_raw = match config.get("bleed") {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0) as i64,
            Some(Value::String(s)) => s.parse::<i64>().unwrap_or(-1),
            _ => 0,
        };
        let bleed = match bleed_raw {
            0 => ExportBleed::None,
            2 => ExportBleed::TwoMm,
            3 => ExportBleed::ThreeMm,
            other => bail!("无效的参数 '出血': '{other}'。有效选项为: 0, 2, 3"),
        };

        let bleed_mode = match get_str(config, "bleed_mode", "裁剪") {
            "裁剪" => BleedMode::Crop,
            "拉伸" => BleedMode::Stretch,
            other => bail!("无效的参数 '出血模式': '{other}'。有效选项为: '裁剪', '拉伸'"),
        };

        let bleed_model = match get_str(config, "bleed_model", "镜像出血") {
            "镜像出血" => BleedModel::Mirror,
            "LaMa模型出血" => BleedModel::Lama,
            other => {
                bail!("无效的参数 '出血模型': '{other}'。有效选项为: '镜像出血', 'LaMa模型出血'")
            }
        };

        let (pixel_width, pixel_height) =
            calculate_pixel_dimensions(dpi as u32, bleed, size);

        Ok(Self {
            format,
            quality: quality as u8,
            size,
            dpi: dpi as u32,
            bleed,
            bleed_mode,
            bleed_model,
            saturation: get_f64(config, "saturation", 1.0),
            brightness: get_f64(config, "brightness", 1.0),
            gamma: get_f64(config, "gamma", 1.0),
            pixel_width,
            pixel_height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn 像素尺寸计算对等旧实现() {
        // 61×88 + 2mm 出血 @300dpi：(65/25.4*300, 92/25.4*300) = (768, 1087)
        assert_eq!(
            calculate_pixel_dimensions(300, ExportBleed::TwoMm, ExportSize::Size61x88),
            (768, 1087)
        );
        // 扑克 + 0 出血 @300dpi：(63.5/25.4*300, 88.9/25.4*300) = (750, 1050)
        assert_eq!(
            calculate_pixel_dimensions(300, ExportBleed::None, ExportSize::Poker),
            (750, 1050)
        );
        // 调查员小卡 41×63 + 3mm @300dpi
        assert_eq!(
            physical_to_pixel(300, ExportBleed::ThreeMm, 41.0, 63.0),
            (555, 815)
        );
    }

    #[test]
    fn 参数解析默认值与中文枚举() {
        let p = ExportParams::from_json(&json!({})).unwrap();
        assert_eq!(p.format, ExportFormat::Png);
        assert_eq!(p.size, ExportSize::Poker);
        assert_eq!(p.dpi, 300);
        assert_eq!(p.bleed, ExportBleed::None);
        assert_eq!(p.bleed_mode, BleedMode::Crop);
        assert_eq!(p.bleed_model, BleedModel::Mirror);

        let p = ExportParams::from_json(&json!({
            "format": "JPG", "quality": 90, "size": "61mm × 88mm",
            "dpi": 600, "bleed": 3, "bleed_mode": "拉伸", "bleed_model": "镜像出血",
        }))
        .unwrap();
        assert_eq!(p.format, ExportFormat::Jpg);
        assert_eq!(p.quality, 90);
        assert_eq!(p.size, ExportSize::Size61x88);
        assert_eq!(p.bleed, ExportBleed::ThreeMm);
        assert_eq!(p.bleed_mode, BleedMode::Stretch);
        // 61+6=67mm, 88+6=94mm @600dpi
        assert_eq!(p.pixel_width, 1583);
        assert_eq!(p.pixel_height, 2220);
    }

    #[test]
    fn 非法参数报中文错误() {
        assert!(ExportParams::from_json(&json!({ "format": "BMP" })).is_err());
        assert!(ExportParams::from_json(&json!({ "quality": 150 })).is_err());
        assert!(ExportParams::from_json(&json!({ "bleed": 5 })).is_err());
    }
}
