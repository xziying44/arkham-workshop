//! JPEG 解码：走 mozjpeg（libjpeg-turbo 解码端，islow IDCT + fancy upsampling），
//! 与 Pillow 自带的 libjpeg-turbo 位级一致。纯 Rust 解码器（zune-jpeg 等）的
//! IDCT 舍入不同，最大通道差约 4，会在 146/154 张 JPEG 底图上造成全图微差。

use anyhow::{anyhow, Result};
use image::RgbaImage;

use crate::resources::{ImageMode, PilImage};

/// 字节流是否为 JPEG（SOI 魔数）
pub fn is_jpeg(data: &[u8]) -> bool {
    data.len() >= 3 && data[0] == 0xFF && data[1] == 0xD8 && data[2] == 0xFF
}

/// 解码 JPEG 为 RGB 像素（输出 RGBA 缓冲，alpha=255）
pub fn decode_jpeg_rgb(data: &[u8]) -> Result<RgbaImage> {
    let decompress = mozjpeg::Decompress::new_mem(data)
        .map_err(|e| anyhow!("JPEG 解码初始化失败: {e}"))?;
    let mut started = decompress
        .rgb()
        .map_err(|e| anyhow!("JPEG 解码启动失败: {e}"))?;
    let width = started.width() as u32;
    let height = started.height() as u32;
    let pixels: Vec<[u8; 3]> = started
        .read_scanlines()
        .map_err(|e| anyhow!("JPEG 扫描行读取失败: {e}"))?;
    started
        .finish()
        .map_err(|e| anyhow!("JPEG 解码收尾失败: {e}"))?;
    let mut out = RgbaImage::new(width, height);
    for (dst, src) in out.pixels_mut().zip(pixels.iter()) {
        dst.0 = [src[0], src[1], src[2], 255];
    }
    Ok(out)
}

/// 解码任意图片字节流为 PilImage：JPEG 走 mozjpeg，其余走 image crate
pub fn decode_image_bytes(data: &[u8]) -> Result<PilImage> {
    if is_jpeg(data) {
        return Ok(PilImage { mode: ImageMode::Rgb, pixels: decode_jpeg_rgb(data)? });
    }
    let img = image::load_from_memory(data)?;
    let mode = match img.color() {
        image::ColorType::Rgb8 | image::ColorType::Rgb16 | image::ColorType::Rgb32F => {
            ImageMode::Rgb
        }
        _ => ImageMode::Rgba,
    };
    Ok(PilImage { mode, pixels: img.to_rgba8() })
}

/// 从文件路径解码（卡背/外部图等）
pub fn open_image_path(path: &std::path::Path) -> Result<PilImage> {
    let data = std::fs::read(path)?;
    decode_image_bytes(&data)
}
