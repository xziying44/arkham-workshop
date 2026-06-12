# -*- coding: utf-8 -*-
"""用旧引擎 enhanced_draw.py 生成特效校准夹具。

强制 use_opencv=False 走 PIL 回退路径（golden 生成环境无 OpenCV，
README 只列 Pillow+numpy）。蒙版用几何形状生成，不依赖字体。
另附 PIL GaussianBlur / MaxFilter / lighter / fill_mask_L 的原语夹具。
"""
import json
import os
import importlib.util

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops

OLD = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew"))
_spec = importlib.util.spec_from_file_location("enhanced_draw", os.path.join(OLD, "enhanced_draw.py"))
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
StrokeEffect = _mod.StrokeEffect
ShadowEffect = _mod.ShadowEffect
OuterGlowEffect = _mod.OuterGlowEffect

OUT = "fixtures/effects"
os.makedirs(OUT, exist_ok=True)
manifest = []


def make_mask(w=160, h=120):
    """几何形状蒙版（模拟文字笔画的硬边形状）"""
    mask = Image.new("L", (w, h), 0)
    d = ImageDraw.Draw(mask)
    d.ellipse((20, 20, 70, 70), fill=255)
    d.rectangle((90, 30, 130, 90), fill=255)
    d.line((10, 100, 150, 105), fill=255, width=4)
    return mask


def make_base(w=160, h=120):
    """确定性彩色底图"""
    rng = np.random.RandomState(11)
    return Image.fromarray(rng.randint(0, 256, (h, w, 4), dtype=np.uint8), "RGBA")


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


mask = make_mask()
base = make_base()

# === 原语 ===
save_case("gaussian_l", "gaussian_blur_l", {"radius": 4.0},
          {"src": mask}, mask.filter(ImageFilter.GaussianBlur(radius=4.0)))
save_case("gaussian_l_frac", "gaussian_blur_l", {"radius": 2.5},
          {"src": mask}, mask.filter(ImageFilter.GaussianBlur(radius=2.5)))
save_case("gaussian_rgba", "gaussian_blur_rgba", {"radius": 3.0},
          {"src": base}, base.filter(ImageFilter.GaussianBlur(radius=3.0)))

expanded = mask.copy()
for _ in range(5):
    expanded = expanded.filter(ImageFilter.MaxFilter(3))
save_case("max_expand", "max_expand", {"size": 5}, {"src": mask}, expanded)

a_img = make_base()
b_img = make_base(); b_img = b_img.transpose(Image.ROTATE_180)
save_case("lighter", "lighter", {}, {"a": a_img, "b": b_img},
          ImageChops.lighter(a_img, b_img))

# fill_mask_L：透明层上画彩色蒙版（ImageDraw.bitmap 走 fill_mask_L）
layer = Image.new("RGBA", mask.size, (0, 0, 0, 0))
d = ImageDraw.Draw(layer)
d.bitmap((0, 0), mask, fill=(200, 50, 25, 255))
save_case("fill_mask_transparent", "fill_mask_l",
          {"r": 200, "g": 50, "b": 25, "a": 255}, {"mask": mask}, layer)

layer2 = base.copy()
d2 = ImageDraw.Draw(layer2)
d2.bitmap((0, 0), mask, fill=(10, 220, 120, 180))
save_case("fill_mask_over", "fill_mask_l",
          {"r": 10, "g": 220, "b": 120, "a": 180}, {"bg": base, "mask": mask}, layer2)

# === 特效类（PIL 回退路径）===
stroke = StrokeEffect(size=2, opacity=63, color=(165, 157, 153), use_opencv=False)
save_case("stroke", "stroke", {"size": 2, "opacity": 63, "color": [165, 157, 153]},
          {"base": base, "mask": mask}, stroke.apply(base.copy(), mask))

shadow = ShadowEffect(size=8, spread=20, opacity=60, color=(0, 0, 0), use_opencv=False)
save_case("shadow", "shadow", {"size": 8, "spread": 20, "opacity": 60, "color": [0, 0, 0]},
          {"base": base, "mask": mask}, shadow.apply(base.copy(), mask))

glow = OuterGlowEffect(size=8, spread=22, opacity=36, color=(3, 0, 0), use_opencv=False)
save_case("glow", "glow", {"size": 8, "spread": 22, "opacity": 36, "color": [3, 0, 0]},
          {"base": base, "mask": mask}, glow.apply(base.copy(), mask))

glow0 = OuterGlowEffect(size=6, spread=0, opacity=70, color=(255, 200, 0), use_opencv=False)
save_case("glow_spread0", "glow", {"size": 6, "spread": 0, "opacity": 70, "color": [255, 200, 0]},
          {"base": base, "mask": mask}, glow0.apply(base.copy(), mask))

glow100 = OuterGlowEffect(size=6, spread=100, opacity=70, color=(255, 200, 0), use_opencv=False)
save_case("glow_spread100", "glow", {"size": 6, "spread": 100, "opacity": 70, "color": [255, 200, 0]},
          {"base": base, "mask": mask}, glow100.apply(base.copy(), mask))

json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), ensure_ascii=False)
print(f"已生成 {len(manifest)} 组特效夹具")
