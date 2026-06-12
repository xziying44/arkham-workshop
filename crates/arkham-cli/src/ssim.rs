//! 与 skimage.metrics.structural_similarity 默认参数兼容的灰度 SSIM。
//!
//! 对比契约规定逐卡 SSIM ≥ 0.98（render-parity-fixtures/README.md）。
//! 本实现以 fixtures/ssim/cases.json（skimage 0.26 生成）为对齐基准，
//! 任何改动必须保持夹具测试在 1e-9 内一致。

/// 计算灰度 SSIM。a、b 为行优先灰度像素（0..255 浮点），尺寸 w×h。
///
/// 复刻 skimage 默认路径：uniform filter、win=7、K1=0.01、K2=0.03、
/// 样本协方差修正 N/(N-1)、边缘裁剪 pad=(win-1)/2 后取内部均值。
/// 此处直接只对完整 7×7 窗口计算，数值上等价于 skimage 裁剪后的内部区域。
pub fn ssim_gray(a: &[f64], b: &[f64], w: usize, h: usize) -> f64 {
    const WIN: usize = 7;
    assert!(w >= WIN && h >= WIN, "图像尺寸必须不小于 SSIM 窗口 7×7");
    assert_eq!(a.len(), w * h);
    assert_eq!(b.len(), w * h);

    let (k1, k2, l) = (0.01f64, 0.03f64, 255.0f64);
    let (c1, c2) = ((k1 * l) * (k1 * l), (k2 * l) * (k2 * l));
    let np = (WIN * WIN) as f64;
    // 样本协方差修正，skimage 同款
    let cov_norm = np / (np - 1.0);

    let (ow, oh) = (w - WIN + 1, h - WIN + 1);
    let mut total = 0.0;
    for oy in 0..oh {
        for ox in 0..ow {
            // 单个 7×7 窗口的五个累加量
            let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for dy in 0..WIN {
                let row = (oy + dy) * w + ox;
                for dx in 0..WIN {
                    let (pa, pb) = (a[row + dx], b[row + dx]);
                    sx += pa;
                    sy += pb;
                    sxx += pa * pa;
                    syy += pb * pb;
                    sxy += pa * pb;
                }
            }
            let (ux, uy) = (sx / np, sy / np);
            let vx = cov_norm * (sxx / np - ux * ux);
            let vy = cov_norm * (syy / np - uy * uy);
            let vxy = cov_norm * (sxy / np - ux * uy);
            total += ((2.0 * ux * uy + c1) * (2.0 * vxy + c2))
                / ((ux * ux + uy * uy + c1) * (vx + vy + c2));
        }
    }
    total / (ow * oh) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 夹具由 tools/parity/gen_ssim_fixtures.py（skimage 0.26）生成
    #[test]
    fn 与skimage参考值一致() {
        let data = std::fs::read_to_string(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/ssim/cases.json"),
        )
        .expect("读取 SSIM 夹具失败");
        let cases: serde_json::Value = serde_json::from_str(&data).unwrap();
        for case in cases.as_array().unwrap() {
            let name = case["name"].as_str().unwrap();
            let w = case["w"].as_u64().unwrap() as usize;
            let h = case["h"].as_u64().unwrap() as usize;
            let to_vec = |key: &str| -> Vec<f64> {
                case[key]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_f64().unwrap())
                    .collect()
            };
            let expected = case["ssim"].as_f64().unwrap();
            let got = ssim_gray(&to_vec("a"), &to_vec("b"), w, h);
            assert!(
                (got - expected).abs() < 1e-9,
                "case {name}: 期望 {expected}, 实得 {got}"
            );
        }
    }
}
