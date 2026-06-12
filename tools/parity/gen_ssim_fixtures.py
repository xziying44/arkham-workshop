# -*- coding: utf-8 -*-
"""用 skimage 生成 SSIM 参考值夹具：若干确定性灰度图对 + 期望 SSIM。

Rust 侧 ssim.rs 必须与这些参考值在 1e-9 内一致，
以保证对比器与 skimage.metrics.structural_similarity 默认路径等价。
"""
import json
import numpy as np
from skimage.metrics import structural_similarity

rng = np.random.RandomState(42)
cases = []


def add(name, a, b):
    s = structural_similarity(a, b, win_size=7, data_range=255.0,
                              gaussian_weights=False)
    cases.append({"name": name, "w": a.shape[1], "h": a.shape[0],
                  "a": a.flatten().tolist(), "b": b.flatten().tolist(),
                  "ssim": float(s)})


a = rng.randint(0, 256, (24, 32)).astype(np.float64)
add("identical", a, a.copy())
add("noise", a, np.clip(a + rng.normal(0, 12, a.shape), 0, 255))
add("shift", a, np.roll(a, 1, axis=1).astype(np.float64))
g = np.tile(np.linspace(0, 255, 32), (24, 1))
add("gradient_vs_noise", g, rng.randint(0, 256, (24, 32)).astype(np.float64))

json.dump(cases, open("fixtures/ssim/cases.json", "w"))
print(f"已生成 {len(cases)} 组 SSIM 夹具")
