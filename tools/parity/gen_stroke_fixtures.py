# -*- coding: utf-8 -*-
"""用旧引擎 PIL draw.text(stroke_width=...) 生成描边文字对照夹具。

对应 Card.set_number_value 的数值描边路径（FT_Stroker）。
"""
import json
import os

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
FONTS = os.path.join(WORKSHOP, "assets", "fonts")
OUT = os.path.join(WORKSHOP, "fixtures", "stroke")
os.makedirs(OUT, exist_ok=True)

CASES = [
    {"name": "bolton_num", "font": "Bolton.ttf", "size": 36, "text": "3", "xy": [40, 30],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
    {"name": "bolton_two_digit", "font": "Bolton.ttf", "size": 58, "text": "12", "xy": [30, 20],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
    {"name": "bolton_x_cap", "font": "Bolton.ttf", "size": 36, "text": "X", "xy": [40, 26],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
    {"name": "icons_x", "font": "arkham-icons.ttf", "size": 36, "text": "x", "xy": [40, 30],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
    {"name": "simfang_star", "font": "simfang.ttf", "size": 42, "text": "*", "xy": [40, 30],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
    # 浮点坐标（modf 小数路径）与同色（仅画 stroke 层）
    {"name": "frac_coord", "font": "Bolton.ttf", "size": 40, "text": "7", "xy": [33.6, 21.3],
     "fill": "#ffffff", "stroke_width": 2, "stroke_fill": "#202020"},
    {"name": "same_ink", "font": "Bolton.ttf", "size": 40, "text": "9", "xy": [40, 25],
     "fill": "#101010", "stroke_width": 3, "stroke_fill": "#101010"},
    # 调查员图标（set_number_value 第二笔）
    {"name": "icons_per", "font": "arkham-icons.ttf", "size": 27, "text": "v", "xy": [45, 40],
     "fill": "#f8f1e4", "stroke_width": 2, "stroke_fill": "#060001"},
]

for case in CASES:
    img = Image.new("RGBA", (120, 110), (60, 90, 60, 255))
    draw = ImageDraw.Draw(img)
    font = ImageFont.truetype(os.path.join(FONTS, case["font"]), case["size"])
    draw.text(tuple(case["xy"]), case["text"], font=font, fill=case["fill"],
              stroke_width=case["stroke_width"], stroke_fill=case["stroke_fill"])
    img.save(os.path.join(OUT, case["name"] + ".png"))
    print("生成", case["name"])

with open(os.path.join(OUT, "cases.json"), "w", encoding="utf-8") as f:
    json.dump(CASES, f, ensure_ascii=False, indent=1)
