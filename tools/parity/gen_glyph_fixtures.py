# -*- coding: utf-8 -*-
"""用 Pillow 12.1.1 生成字形校准夹具：度量值 + 单行渲染图。

覆盖 assets/fonts 全部字体 × 字号 × 样本文本（中/英/数字/标点/图标字符/混排）。
Rust raster 模块的硬门：getlength/per_char_length/getbbox/ascent_descent 完全一致；
软门：渲染图 alpha 与夹具 PNG 平均绝对差 ≤ 1.0 且 ≥99% 像素差 ≤ 8。
"""
import json
import os

from PIL import Image, ImageDraw, ImageFont

FONTS_DIR = "assets/fonts"
OUT = "fixtures/glyphs"
SIZES = [16, 20, 24, 28, 32, 40]
TEXTS = {
    "zh": "调查员发现了线索，混乱中保持冷静。",
    "en": "The quick brown fox jumps over 13 lazy dogs!",
    "num": "0123456789 +1 -2 X",
    "punct": "“引号”（括号）【强制】—…：；",
    "mix": "对Agility敏捷+2进行检定(3)",
}

os.makedirs(OUT, exist_ok=True)
manifest = []
for fn in sorted(os.listdir(FONTS_DIR)):
    if not fn.lower().endswith((".ttf", ".otf")):
        continue
    for size in SIZES:
        try:
            font = ImageFont.truetype(os.path.join(FONTS_DIR, fn), size)
        except Exception as e:
            print(f"跳过 {fn}@{size}: {e}")
            continue
        for key, text in TEXTS.items():
            try:
                entry = {
                    "font": fn,
                    "size": size,
                    "case": key,
                    "text": text,
                    "getlength": font.getlength(text),
                    "getbbox": list(font.getbbox(text)),
                    "ascent_descent": list(font.getmetrics()),
                    "per_char_length": [font.getlength(c) for c in text],
                }
                img = Image.new(
                    "RGBA",
                    (int(font.getlength(text)) + 40, size * 3),
                    (0, 0, 0, 0),
                )
                ImageDraw.Draw(img).text(
                    (10, 10), text, font=font, fill=(0, 0, 0, 255)
                )
                png = f"{fn}__{size}__{key}.png"
                img.save(os.path.join(OUT, png))
                entry["png"] = png
                manifest.append(entry)
            except Exception as e:
                # 个别字体缺字形属正常（如图标字体渲中文），如实记录后继续
                print(f"记录失败 {fn}@{size}/{key}: {e}")

json.dump(
    manifest,
    open(os.path.join(OUT, "manifest.json"), "w"),
    ensure_ascii=False,
)
print(f"已生成 {len(manifest)} 条字形夹具")
