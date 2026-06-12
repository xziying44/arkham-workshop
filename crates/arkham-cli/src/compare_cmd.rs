//! compare 子命令：与 golden 逐卡 SSIM 对比，输出 report.json 与差异高亮图。
//!
//! 判定红线（继承语料包契约）：逐卡 SSIM ≥ 阈值，禁止用均值掩盖单卡崩坏；
//! golden 缺对应候选图、尺寸不符均直接判失败。退出码：全过 0，否则 1。

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};

use crate::ssim::ssim_gray;

/// 单卡对比结果
struct CardResult {
    id: String,
    ssim: f64,
    reason: Option<String>,
}

/// 灰度化：RGBA 先在白底合成，再按 skimage rgb2gray 权重转灰度（0..255 浮点）
fn to_gray(img: &DynamicImage) -> (Vec<f64>, usize, usize) {
    let (w, h) = img.dimensions();
    let rgba = img.to_rgba8();
    let mut gray = Vec::with_capacity((w * h) as usize);
    for p in rgba.pixels() {
        let a = p[3] as f64 / 255.0;
        // 白底合成
        let r = p[0] as f64 * a + 255.0 * (1.0 - a);
        let g = p[1] as f64 * a + 255.0 * (1.0 - a);
        let b = p[2] as f64 * a + 255.0 * (1.0 - a);
        gray.push(0.2125 * r + 0.7154 * g + 0.0721 * b);
    }
    (gray, w as usize, h as usize)
}

/// 生成差异高亮图：像素绝对差（灰度）> 15 处标红叠加在候选图上
fn diff_image(golden: &DynamicImage, candidate: &DynamicImage) -> RgbaImage {
    let (ga, w, h) = to_gray(golden);
    let (ca, _, _) = to_gray(candidate);
    let mut out = candidate.to_rgba8();
    for y in 0..h {
        for x in 0..w {
            if (ga[y * w + x] - ca[y * w + x]).abs() > 15.0 {
                out.put_pixel(x as u32, y as u32, Rgba([255, 0, 0, 255]));
            }
        }
    }
    out
}

pub fn run(
    golden_dir: &str,
    candidate_dir: &str,
    threshold: f64,
    report_path: &str,
    diff_dir: &str,
) -> Result<i32> {
    std::fs::create_dir_all(diff_dir)?;
    let mut entries: Vec<_> = std::fs::read_dir(golden_dir)
        .with_context(|| format!("无法读取 golden 目录: {golden_dir}"))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "png"))
        .collect();
    entries.sort();
    anyhow::ensure!(!entries.is_empty(), "golden 目录中没有 PNG: {golden_dir}");

    let mut results: Vec<CardResult> = Vec::new();
    for gpath in &entries {
        let id = gpath.file_stem().unwrap().to_string_lossy().to_string();
        let cpath = Path::new(candidate_dir).join(format!("{id}.png"));
        let result = compare_one(gpath, &cpath, diff_dir, &id);
        results.push(result);
    }

    // 汇总 report.json
    let total = results.len();
    let passed: Vec<&CardResult> = results.iter().filter(|r| r.ssim >= threshold).collect();
    let failed: Vec<&CardResult> = results.iter().filter(|r| r.ssim < threshold).collect();
    let mut cards = BTreeMap::new();
    for r in &results {
        cards.insert(r.id.clone(), serde_json::json!(r.ssim));
    }
    let report = serde_json::json!({
        "threshold": threshold,
        "total": total,
        "passed": passed.len(),
        "failed": failed.iter().map(|r| serde_json::json!({
            "id": r.id, "ssim": r.ssim, "reason": r.reason,
        })).collect::<Vec<_>>(),
        "cards": cards,
    });
    std::fs::write(report_path, serde_json::to_string_pretty(&report)?)?;

    println!("对比完成：{}/{} 通过（阈值 {}）", passed.len(), total, threshold);
    for r in &failed {
        println!(
            "  未通过 {}: ssim={:.6}{}",
            r.id,
            r.ssim,
            r.reason.as_deref().map(|s| format!("（{s}）")).unwrap_or_default()
        );
    }
    Ok(if failed.is_empty() { 0 } else { 1 })
}

fn compare_one(gpath: &Path, cpath: &Path, diff_dir: &str, id: &str) -> CardResult {
    let fail = |reason: &str| CardResult {
        id: id.to_string(),
        ssim: 0.0,
        reason: Some(reason.to_string()),
    };
    if !cpath.exists() {
        return fail("候选图缺失");
    }
    let golden = match image::open(gpath) {
        Ok(v) => v,
        Err(e) => return fail(&format!("golden 读取失败: {e}")),
    };
    let candidate = match image::open(cpath) {
        Ok(v) => v,
        Err(e) => return fail(&format!("候选图读取失败: {e}")),
    };
    if golden.dimensions() != candidate.dimensions() {
        return fail(&format!(
            "尺寸不符: golden {:?} vs 候选 {:?}",
            golden.dimensions(),
            candidate.dimensions()
        ));
    }
    let (ga, w, h) = to_gray(&golden);
    let (ca, _, _) = to_gray(&candidate);
    let s = ssim_gray(&ga, &ca, w, h);
    if s < 1.0 {
        // 仅对非完全一致的卡输出差异图，便于人工抽查
        let _ = diff_image(&golden, &candidate)
            .save(Path::new(diff_dir).join(format!("{id}_diff.png")));
    }
    CardResult {
        id: id.to_string(),
        ssim: s,
        reason: None,
    }
}
