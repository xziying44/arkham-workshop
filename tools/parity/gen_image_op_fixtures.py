# -*- coding: utf-8 -*-
"""用 Pillow 12.1.1 生成图像操作校准夹具：输入/输出 PNG 对 + 操作参数。

覆盖旧渲染管线用到的核心 PIL 操作：
- resize LANCZOS（放大/缩小/非整比例）
- paste 带 alpha 蒙版（img.paste(fg, (x,y), fg)）
- alpha_composite
- rotate(expand=True)（90/180/任意角）
- crop
- convert("L") 灰度

Rust compose 模块的硬门：输出与夹具逐像素相等（rotate 任意角与 LANCZOS
若实现差异不可消除，由测试容差注释另行说明，默认逐像素）。
"""
import json
import os

import numpy as np
from PIL import Image

OUT = "fixtures/image_ops"
os.makedirs(OUT, exist_ok=True)
rng = np.random.RandomState(7)
manifest = []


def make_rgba(w, h):
    """确定性随机 RGBA 图（含半透明通道）"""
    arr = rng.randint(0, 256, (h, w, 4), dtype=np.uint8)
    return Image.fromarray(arr, "RGBA")


def make_gradient(w, h):
    """水平渐变 RGB 图"""
    x = np.linspace(0, 255, w, dtype=np.float64)
    arr = np.zeros((h, w, 3), dtype=np.uint8)
    arr[:, :, 0] = np.tile(x, (h, 1)).astype(np.uint8)
    arr[:, :, 1] = np.tile(x[::-1], (h, 1)).astype(np.uint8)
    arr[:, :, 2] = 128
    return Image.fromarray(arr, "RGB")


def save_case(name, op, params, inputs, output):
    paths = {}
    for key, img in inputs.items():
        p = f"{name}__{key}.png"
        img.save(os.path.join(OUT, p))
        paths[key] = p
    out_path = f"{name}__out.png"
    output.save(os.path.join(OUT, out_path))
    manifest.append({"name": name, "op": op, "params": params,
                     "inputs": paths, "output": out_path})


# === resize LANCZOS ===
src1 = make_rgba(123, 77)
save_case("resize_up", "resize_lanczos", {"w": 739, "h": 463},
          {"src": src1}, src1.resize((739, 463), Image.LANCZOS))
src2 = make_rgba(600, 400)
save_case("resize_down", "resize_lanczos", {"w": 150, "h": 97},
          {"src": src2}, src2.resize((150, 97), Image.LANCZOS))
src3 = make_gradient(311, 200).convert("RGBA")
save_case("resize_mixed", "resize_lanczos", {"w": 200, "h": 311},
          {"src": src3}, src3.resize((200, 311), Image.LANCZOS))

# === paste 带 alpha 蒙版 ===
bg = make_gradient(200, 150).convert("RGBA")
fg = make_rgba(80, 60)
out = bg.copy()
out.paste(fg, (30, 40), fg)
save_case("paste_masked", "paste_masked", {"x": 30, "y": 40},
          {"bg": bg, "fg": fg}, out)

bg2 = make_rgba(120, 120)
fg2 = make_rgba(50, 50)
out2 = bg2.copy()
out2.paste(fg2, (90, 100), fg2)  # 越界裁剪行为
save_case("paste_clip", "paste_masked", {"x": 90, "y": 100},
          {"bg": bg2, "fg": fg2}, out2)

# === alpha_composite ===
base = make_rgba(100, 100)
over = make_rgba(100, 100)
save_case("alpha_composite", "alpha_composite", {},
          {"bg": base, "fg": over}, Image.alpha_composite(base, over))

# === rotate expand ===
r1 = make_rgba(90, 60)
save_case("rotate_90", "rotate_expand", {"angle": 90},
          {"src": r1}, r1.rotate(90, expand=True))
save_case("rotate_180", "rotate_expand", {"angle": 180},
          {"src": r1}, r1.rotate(180, expand=True))
save_case("rotate_37", "rotate_expand", {"angle": 37},
          {"src": r1}, r1.rotate(37, expand=True))

# === crop ===
c1 = make_rgba(150, 150)
save_case("crop", "crop", {"left": 20, "top": 30, "right": 120, "bottom": 110},
          {"src": c1}, c1.crop((20, 30, 120, 110)))

# === convert L 灰度 ===
g1 = make_gradient(64, 48)
save_case("to_gray", "to_gray", {}, {"src": g1}, g1.convert("L"))

json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), ensure_ascii=False)
print(f"已生成 {len(manifest)} 组图像操作夹具")
