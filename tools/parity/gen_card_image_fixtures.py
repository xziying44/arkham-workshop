# -*- coding: utf-8 -*-
"""用旧引擎 Card.py 的纯图像方法生成装配夹具。

Card.py 依赖 ResourceManager / rich_text_render（拉起重依赖），
此处用 stub 模块替换后以"纯图片"构造（Card(image=...)）只测图像路径：
- paste_image：stretch/contain/cover、透明圆挖空、右侧延展、RGB 无蒙版
- paste_image_with_transform：缩放/裁剪/翻转/旋转/偏移
- copy_circle_to_image：圆形区域复制
- _draw_double_vertical_line：双竖线
- _apply_boundary_offset：边界偏移（纯几何，JSON 对照）
"""
import json
import os
import sys
import types
import importlib.util

import numpy as np
from PIL import Image

OLD = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew"))

# stub 掉 Card.py 的非 PIL 依赖（本脚本只触碰图像方法）
stub_rm = types.ModuleType("ResourceManager")
stub_rm.FontManager = object
stub_rm.ImageManager = object
sys.modules["ResourceManager"] = stub_rm
stub_pkg = types.ModuleType("rich_text_render")
stub_rtr = types.ModuleType("rich_text_render.RichTextRenderer")
stub_rtr.RichTextRenderer = object
stub_rtr.DrawOptions = object
stub_rtr.TextAlignment = object
stub_vtb = types.ModuleType("rich_text_render.VirtualTextBox")
stub_vtb.TextObject = object
stub_vtb.ImageObject = object
stub_vtb.RenderItem = object
sys.modules["rich_text_render"] = stub_pkg
sys.modules["rich_text_render.RichTextRenderer"] = stub_rtr
sys.modules["rich_text_render.VirtualTextBox"] = stub_vtb

_spec = importlib.util.spec_from_file_location("Card", os.path.join(OLD, "Card.py"))
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
Card = _mod.Card

OUT = "fixtures/card_image"
os.makedirs(OUT, exist_ok=True)
rng = np.random.RandomState(33)
manifest = []


def make_rgba(w, h):
    return Image.fromarray(rng.randint(0, 256, (h, w, 4), dtype=np.uint8), "RGBA")


def make_rgb(w, h):
    return Image.fromarray(rng.randint(0, 256, (h, w, 3), dtype=np.uint8), "RGB")


def new_card(base):
    return Card(1, 1, image=base.copy())


def save_case(name, op, params, inputs, card):
    paths = {}
    for key, img in inputs.items():
        p = f"{name}__{key}.png"
        img.save(os.path.join(OUT, p))
        paths[key] = p
    out_path = f"{name}__out.png"
    card.image.save(os.path.join(OUT, out_path))
    manifest.append({"name": name, "op": op, "params": params,
                     "inputs": paths, "output": out_path})


BASE = make_rgba(200, 160)
FG = make_rgba(80, 60)
FG_RGB = make_rgb(80, 60)

# === paste_image ===
c = new_card(BASE)
c.paste_image(FG.copy(), (20, 15, 120, 90), 'stretch')
save_case("paste_stretch", "paste_image",
          {"region": [20, 15, 120, 90], "mode": "stretch"}, {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG.copy(), (10, 10, 100, 100), 'contain')
save_case("paste_contain", "paste_image",
          {"region": [10, 10, 100, 100], "mode": "contain"}, {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG.copy(), (10, 10, 100, 100), 'cover')
save_case("paste_cover", "paste_image",
          {"region": [10, 10, 100, 100], "mode": "cover"}, {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG.copy(), (30, 30), 'contain')
save_case("paste_xy_only", "paste_image",
          {"region": [30, 30], "mode": "contain"}, {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG.copy(), (5, 5, 150, 120), 'stretch', transparent_list=(60, 50, 25))
save_case("paste_punch", "paste_image",
          {"region": [5, 5, 150, 120], "mode": "stretch",
           "transparent": [[60, 50, 25]]}, {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG.copy(), (0, 20, 90, 70), 'stretch', extension=60)
save_case("paste_extend", "paste_image",
          {"region": [0, 20, 90, 70], "mode": "stretch", "extension": 60},
          {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image(FG_RGB.copy(), (40, 40, 100, 80), 'stretch')
save_case("paste_rgb_fg", "paste_image",
          {"region": [40, 40, 100, 80], "mode": "stretch"},
          {"base": BASE, "fg_rgb": FG_RGB}, c)

# === paste_image_with_transform ===
c = new_card(BASE)
c.paste_image_with_transform(FG.copy(), (30, 20, 100, 90), {
    "scale": 1.5, "crop": {"top": 5, "right": 8, "bottom": 4, "left": 6},
    "rotation": 30, "offset": {"x": 10, "y": -5},
})
save_case("transform_full", "paste_transform",
          {"region": [30, 20, 100, 90],
           "transform": {"scale": 1.5, "crop": {"top": 5, "right": 8, "bottom": 4, "left": 6},
                         "rotation": 30, "offset": {"x": 10, "y": -5}}},
          {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image_with_transform(FG.copy(), (50, 40, 80, 60), {
    "flip_horizontal": True, "offset": {"x": 0, "y": 0},
})
save_case("transform_fliph", "paste_transform",
          {"region": [50, 40, 80, 60], "transform": {"flip_horizontal": True}},
          {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image_with_transform(FG.copy(), (50, 40, 80, 60), {
    "flip_horizontal": True, "flip_vertical": True, "scale": 0.7,
})
save_case("transform_flip2_scale", "paste_transform",
          {"region": [50, 40, 80, 60],
           "transform": {"flip_horizontal": True, "flip_vertical": True, "scale": 0.7}},
          {"base": BASE, "fg": FG}, c)

c = new_card(BASE)
c.paste_image_with_transform(FG.copy(), (60, 50), {"rotation": -90})
save_case("transform_rot90", "paste_transform",
          {"region": [60, 50], "transform": {"rotation": -90}},
          {"base": BASE, "fg": FG}, c)

# === copy_circle_to_image ===
REF = make_rgba(160, 120)
c = new_card(BASE)
c.copy_circle_to_image(REF, (70, 60, 40), (130, 90, 30))
save_case("copy_circle", "copy_circle",
          {"source": [70, 60, 40], "target": [130, 90, 30]},
          {"base": BASE, "ref": REF}, c)

c = new_card(BASE)
c.copy_circle_to_image(REF, (50, 50, 35), (60, 70, 35))
save_case("copy_circle_same_r", "copy_circle",
          {"source": [50, 50, 35], "target": [60, 70, 35]},
          {"base": BASE, "ref": REF}, c)

# === 双竖线 ===
c = new_card(BASE)
c._draw_double_vertical_line(80, 20, 100)
save_case("double_line", "double_line", {"x": 80, "y": 20, "height": 100},
          {"base": BASE}, c)

# === 边界偏移（纯几何）===
boundary_cases = []
for verts, boundary in [
    ([(100, 200), (500, 200), (500, 600), (100, 600)], {"top": 5, "left": -3}),
    ([(100, 50), (400, 50), (470, 600), (30, 600)], {"top": 10, "bottom": 8, "left": 2, "right": -4}),
    ([(0, 0), (10, 0), (10, 10), (0, 10)], {"top": None, "bottom": 3}),
]:
    card = Card(1, 1, image=Image.new("RGBA", (4, 4)))
    out = card._apply_boundary_offset(verts, boundary)
    boundary_cases.append({"vertices": verts, "boundary": boundary, "result": out})
json.dump(boundary_cases, open(os.path.join(OUT, "boundary_offset.json"), "w"))

json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), ensure_ascii=False)
print(f"已生成 {len(manifest)} 组卡牌图像夹具 + {len(boundary_cases)} 条边界偏移")
