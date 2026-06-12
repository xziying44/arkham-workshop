# -*- coding: utf-8 -*-
"""用 Pillow 12.1.1 生成绘图/缩放补充夹具：
- resize BICUBIC（Image.resize 默认核，paste_image stretch 路径）/ BILINEAR
- ImageDraw.ellipse fill / outline（RGBA 覆写 + L 蒙版）
- ImageDraw.line width=1/2/4（含对角宽线的多边形扫描线路径）
- Image.crop 浮点/越界（银行家舍入 + 越界补 0）
- 无蒙版 paste（RGB 源贴 RGBA 目标 → convert("RGBA") 后覆写）
- transpose 左右/上下翻转
"""
import json
import os

import numpy as np
from PIL import Image, ImageDraw

OUT = "fixtures/draw_ops"
os.makedirs(OUT, exist_ok=True)
rng = np.random.RandomState(21)
manifest = []


def make_rgba(w, h):
    return Image.fromarray(rng.randint(0, 256, (h, w, 4), dtype=np.uint8), "RGBA")


def make_rgb(w, h):
    return Image.fromarray(rng.randint(0, 256, (h, w, 3), dtype=np.uint8), "RGB")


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


# === resize（默认 BICUBIC 与 BILINEAR）===
src = make_rgba(97, 71)
save_case("bicubic_up", "resize", {"w": 230, "h": 150, "filter": "bicubic"},
          {"src": src}, src.resize((230, 150)))
save_case("bicubic_down", "resize", {"w": 40, "h": 33, "filter": "bicubic"},
          {"src": src}, src.resize((40, 33)))
save_case("bilinear_up", "resize", {"w": 150, "h": 90, "filter": "bilinear"},
          {"src": src}, src.resize((150, 90), Image.BILINEAR))
save_case("bilinear_down", "resize", {"w": 50, "h": 40, "filter": "bilinear"},
          {"src": src}, src.resize((50, 40), Image.BILINEAR))

# === ellipse ===
base = make_rgba(120, 100)
img = base.copy()
ImageDraw.Draw(img).ellipse([(20, 15), (95, 80)], fill=(0, 0, 0, 0))
save_case("ellipse_punch", "ellipse_fill", {"x0": 20, "y0": 15, "x1": 95, "y1": 80,
                                            "ink": [0, 0, 0, 0]},
          {"base": base}, img)

img = base.copy()
ImageDraw.Draw(img).ellipse([(10, 10), (110, 88)], outline=(255, 0, 0, 200), width=3)
save_case("ellipse_outline", "ellipse_outline", {"x0": 10, "y0": 10, "x1": 110, "y1": 88,
                                                 "width": 3, "ink": [255, 0, 0, 200]},
          {"base": base}, img)

# 退化与奇偶尺寸
img = base.copy()
ImageDraw.Draw(img).ellipse([(30, 30), (31, 31)], fill=(9, 8, 7, 255))
ImageDraw.Draw(img).ellipse([(50, 50), (50, 60)], fill=(1, 2, 3, 255))
ImageDraw.Draw(img).ellipse([(70, 40), (83, 52)], fill=(200, 100, 0, 128))
save_case("ellipse_edge", "ellipse_multi",
          {"shapes": [
              {"box": [30, 30, 31, 31], "ink": [9, 8, 7, 255]},
              {"box": [50, 50, 50, 60], "ink": [1, 2, 3, 255]},
              {"box": [70, 40, 83, 52], "ink": [200, 100, 0, 128]},
          ]},
          {"base": base}, img)

# L 蒙版椭圆（copy_circle_to_image 的圆形蒙版）
mask = Image.new("L", (90, 90), 0)
ImageDraw.Draw(mask).ellipse([0, 0, 90, 90], fill=255)
save_case("ellipse_gray", "ellipse_fill_gray",
          {"x0": 0, "y0": 0, "x1": 90, "y1": 90, "ink": 255}, {}, mask)

# === line ===
img = base.copy()
d = ImageDraw.Draw(img)
d.line([(5, 5), (115, 60)], fill=(0, 255, 0, 255), width=1)
d.line([(10, 80), (10, 20)], fill=(0, 0, 255, 255), width=2)
d.line([(15, 90), (110, 95)], fill=(255, 255, 0, 255), width=4)
d.line([(100, 10), (30, 95)], fill=(255, 0, 255, 180), width=5)
save_case("lines", "lines",
          {"segments": [
              {"p": [5, 5, 115, 60], "ink": [0, 255, 0, 255], "width": 1},
              {"p": [10, 80, 10, 20], "ink": [0, 0, 255, 255], "width": 2},
              {"p": [15, 90, 110, 95], "ink": [255, 255, 0, 255], "width": 4},
              {"p": [100, 10, 30, 95], "ink": [255, 0, 255, 180], "width": 5},
          ]},
          {"base": base}, img)

# === crop（浮点银行家舍入 + 越界补 0）===
save_case("crop_float", "crop", {"box": [10.5, 5.5, 90.5, 77.5]},
          {"src": base}, base.crop((10.5, 5.5, 90.5, 77.5)))
save_case("crop_oob", "crop", {"box": [-15, -10, 140, 120]},
          {"src": base}, base.crop((-15, -10, 140, 120)))

# === 无蒙版 paste（RGB 源 → RGBA 目标）===
fg_rgb = make_rgb(40, 30)
img = base.copy()
img.paste(fg_rgb, (60, 50))
save_case("paste_rgb", "paste_overwrite", {"x": 60, "y": 50},
          {"bg": base, "fg": fg_rgb}, img)

fg_rgba = make_rgba(50, 40)
img = base.copy()
img.paste(fg_rgba, (-10, 80))  # 越界裁剪
save_case("paste_rgba_clip", "paste_overwrite", {"x": -10, "y": 80},
          {"bg": base, "fg": fg_rgba}, img)

# === 翻转 ===
save_case("flip_lr", "flip_lr", {}, {"src": base},
          base.transpose(Image.FLIP_LEFT_RIGHT))
save_case("flip_tb", "flip_tb", {}, {"src": base},
          base.transpose(Image.FLIP_TOP_BOTTOM))

json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), ensure_ascii=False)
print(f"已生成 {len(manifest)} 组绘图夹具")
