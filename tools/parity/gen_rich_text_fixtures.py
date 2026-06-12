# -*- coding: utf-8 -*-
"""用旧引擎 RichTextRenderer 生成富文本渲染对照夹具。

真实栈：ResourceManager(FontManager/ImageManager) + rich_text_render 全链。
HOME 指向临时目录，避免持久化 text_box 缓存里的陈旧条目影响数值。
输出：fixtures/rich_text/cases.json（输入参数）+ <name>.png（渲染结果）。
"""
import json
import os
import sys
import tempfile
import types

# 必须在导入 ResourceManager 前隔离 HOME（配置目录/文本盒持久化缓存）
TMP_HOME = tempfile.mkdtemp(prefix="rich-text-fixture-home-")
os.environ["HOME"] = TMP_HOME

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
ASSETS = os.path.join(WORKSHOP, "assets")
sys.path.insert(0, OLD)

# stub bin 包（真实 bin/__init__ 会拉起 reportlab 等重依赖；
# ResourceManager 只用到 logger 与配置目录两个轻接口）
_stub_bin = types.ModuleType("bin")
_stub_logger = types.ModuleType("bin.logger")


class _SilentLogger:
    def info(self, *args, **kwargs):
        pass


_stub_logger.logger_manager = _SilentLogger()
_stub_cfg = types.ModuleType("bin.config_directory_manager")


class _TmpConfigDir:
    def get_global_config_dir(self):
        return TMP_HOME

    def get_language_config_file_path(self):
        return os.path.join(TMP_HOME, "language_config.json")


_stub_cfg.config_dir_manager = _TmpConfigDir()
sys.modules["bin"] = _stub_bin
sys.modules["bin.logger"] = _stub_logger
sys.modules["bin.config_directory_manager"] = _stub_cfg

from PIL import Image  # noqa: E402

from ResourceManager import FontManager, ImageManager  # noqa: E402
from rich_text_render.RichTextRenderer import (  # noqa: E402
    DrawOptions,
    RichTextRenderer,
    TextAlignment,
)

OUT = os.path.join(WORKSHOP, "fixtures", "rich_text")
os.makedirs(OUT, exist_ok=True)

ALIGN = {
    "left": TextAlignment.LEFT,
    "center": TextAlignment.CENTER,
    "right": TextAlignment.RIGHT,
}

# 内嵌图片用绝对路径（两侧引擎相同语义），以及一个缺图路径（灰块回退）
IMG_OK = os.path.join(ASSETS, "images", "UI-damage.png")
IMG_MISSING = os.path.join(ASSETS, "images", "不存在的图片xyz.png")

CASES = [
    # ---------- draw_complex_text ----------
    {
        "name": "complex_basic_zh",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 800, "color": [255, 255, 255]},
        "text": (
            "【强制】 - 你所在地点的一个{怪物}敌人被击败后：你获得2点资源，"
            "或在你的一个法术支援上放置1充能。(每轮限一次)<par>"
            "⭐效果：+1。你+2<脑>直到本轮结束。<par>"
            "<flavor>“对连身为王与神的法老之座都敢玩弄的不敬，降下惩罚。”</flavor>"
        ),
        "polygon": [[20, 20], [580, 20], [580, 780], [20, 780]],
        "padding": 10,
        "options": {"font_name": "simfang", "font_size": 34, "font_color": "#000000"},
    },
    {
        "name": "complex_icons",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 400, "color": [250, 245, 235]},
        "text": (
            "<免费>消耗1点资源：<拳><拳>测试直到成功。<br>"
            "<启动>：本轮你获得<书>+2<脚>+1。<br>"
            "<骷髅><异教徒><石板><古神><触手><旧印><祝福><诅咒><雪花><独特><点><一><?>"
        ),
        "polygon": [[15, 15], [585, 15], [585, 385], [15, 385]],
        "padding": 8,
        "options": {"font_name": "simfang", "font_size": 30, "font_color": "#1a1a1a"},
    },
    {
        "name": "complex_flavor_quote",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGBA", "width": 500, "height": 600, "color": [0, 0, 0, 0]},
        "text": (
            "开头的正文文字若干，用来检验风味前后的排布。<br>"
            "<flavor quote=\"true\" align=\"right\" padding=\"20\">"
            "这一段右对齐带引用线的风味文本，行内边距二十。</flavor>"
            "<flavor>紧随其后的默认风味居中段。</flavor>"
            "结尾正文<flex>"
        ),
        "polygon": [[10, 10], [490, 10], [490, 590], [10, 590]],
        "padding": 12,
        "options": {"font_name": "simfang", "font_size": 28, "font_color": [40, 20, 80]},
    },
    {
        "name": "complex_iblock",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 500, "color": [255, 255, 255]},
        "text": (
            "<iblock icon=\"gua\" gap=\"8\">这是一段很长的守护者图标块文本，"
            "需要自动换行并以悬挂缩进对齐到文本起点的位置，再多写一点保证换行发生。</iblock><br>"
            "<iblock icon=\"sku\">骷髅条目，较短。</iblock><br>"
            "<iblock icon=\"未知图标\" gap=\"12\">未知图标仅设置缩进的回退分支。</iblock>"
        ),
        "polygon": [[20, 20], [580, 20], [580, 480], [20, 480]],
        "padding": 10,
        "options": {"font_name": "simfang", "font_size": 30, "font_color": "#000000"},
    },
    {
        "name": "complex_column",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 600, "color": [255, 255, 255]},
        "text": (
            "分栏前的整行正文。<br>"
            "<column gap=\"10\"><col weight=\"2\">左栏的内容文字稍微多一些，测试换行。</col>"
            "<col weight=\"3\"><center>右栏居中行</center><br>右栏第二行普通文本。</col></column><br>"
            "分栏结束后的正文行。"
        ),
        "polygon": [[20, 20], [580, 20], [580, 580], [20, 580]],
        "padding": 10,
        "options": {"font_name": "simfang", "font_size": 28, "font_color": "#000000"},
    },
    {
        "name": "complex_mixed_tags",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 700, "color": [255, 255, 255]},
        "text": (
            "<center>居中的标题行</center><br><hr>"
            "<right>右对齐的一行</right><br>"
            "<font name=\"加粗字体\" addsize=\"4\" offset=\"-3\">字体标签内容</font>恢复正常"
            "<b>加粗</b><i>斜体</i><trait>特性</trait><br>"
            "前段&nbsp;不断行空格&nbsp;后段<br>"
            "<size relative=\"-6\">相对缩小的文字</size>之后保持"
        ),
        "polygon": [[20, 20], [580, 20], [580, 680], [20, 680]],
        "padding": 10,
        "options": {"font_name": "simfang", "font_size": 32, "font_color": "#101010"},
    },
    {
        "name": "complex_img_embed",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 500, "height": 400, "color": [255, 255, 255]},
        "text": (
            "图前文字<img src=\"" + IMG_OK + "\" width=\"30\" offset=\"5\">图后文字<br>"
            "按字号缩放<img src=\"" + IMG_OK + "\">继续<br>"
            "缺图回退<img src=\"" + IMG_MISSING + "\" height=\"24\">结束"
        ),
        "polygon": [[15, 15], [485, 15], [485, 385], [15, 385]],
        "padding": 8,
        "options": {"font_name": "simfang", "font_size": 30, "font_color": "#000000"},
    },
    {
        "name": "complex_en_text",
        "kind": "complex",
        "lang": "en",
        "canvas": {"mode": "RGB", "width": 600, "height": 500, "color": [255, 255, 255]},
        "text": (
            "You begin the game with 4 copies of Herta Puppet in play. "
            "When any amount of damage would be placed on you, place those damage "
            "on Herta Puppet instead.<par>"
            "<b>Forced</b> - When Herta Puppet is dealt damage: You take 1 direct horror.<par>"
            "<flavor>Test flavor text for the English layout path!</flavor>"
        ),
        "polygon": [[20, 20], [580, 20], [580, 480], [20, 480]],
        "padding": 10,
        "options": {"font_name": "ArnoPro-Regular", "font_size": 30, "font_color": "#000000"},
    },
    {
        "name": "complex_effects",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGBA", "width": 600, "height": 400, "color": [30, 30, 60, 255]},
        "text": "带特效的文字段落，阴影与描边路径。<br>第二行继续验证。",
        "polygon": [[20, 20], [580, 20], [580, 380], [20, 380]],
        "padding": 10,
        "options": {
            "font_name": "simfang",
            "font_size": 36,
            "font_color": "#f0e6c8",
            "opacity": 60,
            "has_border": True,
            "border_width": 2,
            "border_color": "#202020",
            "effects": [
                {"type": "shadow", "size": 8, "spread": 20, "opacity": 60, "color": [0, 0, 0]}
            ],
        },
    },
    {
        "name": "complex_polygon_shape",
        "kind": "complex",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 600, "color": [255, 255, 255]},
        "text": (
            "非矩形多边形区域的逐行边界采样测试文字，"
            "文本会随着区域收窄而每行变短，验证多边形采样与换行的协同。"
            "继续补充一些文字让它排满多行并触发收缩。"
        ),
        "polygon": [[50, 20], [550, 20], [420, 560], [180, 560]],
        "padding": 10,
        "options": {"font_name": "simfang", "font_size": 34, "font_color": "#000000"},
    },
    # ---------- draw_line ----------
    {
        "name": "line_center_title",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 120, "color": [255, 255, 255]},
        "text": "渲染标题测试",
        "position": [300, 60],
        "alignment": "center",
        "options": {"font_name": "汉仪小隶书简", "font_size": 48, "font_color": "#000000"},
    },
    {
        "name": "line_left_border",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 120, "color": [220, 220, 220]},
        "text": "描边文字样例",
        "position": [20, 30],
        "alignment": "left",
        "options": {
            "font_name": "simfang",
            "font_size": 40,
            "font_color": "#ffffff",
            "has_border": True,
            "border_width": 2,
            "border_color": [200, 30, 30],
        },
    },
    {
        "name": "line_right_tags",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 120, "color": [255, 255, 255]},
        "text": "<b>加粗</b>正常<font name=\"arkham-icons\">e</font>结尾",
        "position": [580, 30],
        "alignment": "right",
        "options": {"font_name": "simfang", "font_size": 36, "font_color": "#222222"},
    },
    {
        "name": "line_vertical_underline",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGBA", "width": 200, "height": 700, "color": [0, 0, 0, 0]},
        "text": "竖排标题Abc混排",
        "position": [80, 660],
        "alignment": "left",
        "vertical": True,
        "vertical_line_spacing": 1.2,
        "options": {
            "font_name": "汉仪小隶书简",
            "font_size": 44,
            "font_color": "#3a1f0f",
            "has_underline": True,
        },
    },
    {
        "name": "line_maxlen_shrink",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 120, "color": [255, 255, 255]},
        "text": "这一行文字很长需要触发贪心缩放逻辑来缩小字号",
        "position": [300, 50],
        "alignment": "center",
        "max_length": 320,
        "options": {"font_name": "simfang", "font_size": 40, "font_color": "#000000"},
    },
    {
        "name": "line_underline_zh",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 140, "color": [255, 255, 255]},
        "text": "带下划线的中文标题",
        "position": [40, 20],
        "alignment": "left",
        "options": {
            "font_name": "simfang",
            "font_size": 38,
            "font_color": "#00355f",
            "has_underline": True,
        },
    },
    {
        "name": "line_effects_glow",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGBA", "width": 600, "height": 140, "color": [10, 10, 30, 255]},
        "text": "辉光特效标题",
        "position": [300, 60],
        "alignment": "center",
        "options": {
            "font_name": "汉仪小隶书简",
            "font_size": 52,
            "font_color": "#ffd76a",
            "opacity": 70,
            "effects": [
                {"type": "glow", "size": 10, "spread": 30, "opacity": 70, "color": [255, 200, 0]}
            ],
        },
    },
    {
        "name": "line_sourcehan_offset",
        "kind": "line",
        "lang": "zh",
        "canvas": {"mode": "RGB", "width": 600, "height": 140, "color": [255, 255, 255]},
        "text": "<font name=\"SourceHanSansSC-Regular\">思源黑体偏移</font>普通",
        "position": [40, 60],
        "alignment": "left",
        "options": {"font_name": "simfang", "font_size": 36, "font_color": "#000000"},
    },
]


def build_options(cfg: dict) -> DrawOptions:
    color = cfg.get("font_color", "#000000")
    if isinstance(color, list):
        color = tuple(color)
    border = cfg.get("border_color", "#000000")
    if isinstance(border, list):
        border = tuple(border)
    return DrawOptions(
        font_name=cfg["font_name"],
        font_size=cfg["font_size"],
        font_color=color,
        has_border=cfg.get("has_border", False),
        border_color=border,
        border_width=cfg.get("border_width", 1),
        has_underline=cfg.get("has_underline", False),
        opacity=cfg.get("opacity", 100),
        effects=cfg.get("effects"),
    )


def make_canvas(cfg: dict) -> Image.Image:
    mode = cfg["mode"]
    color = tuple(cfg["color"])
    return Image.new(mode, (cfg["width"], cfg["height"]), color)


def main():
    # get_resource_path 在开发环境按相对路径解析（language_config/文件名映射），
    # 切到旧仓库根目录与旧引擎运行环境保持一致
    os.chdir(OLD)
    for case in CASES:
        lang = case["lang"]
        font_manager = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang=lang)
        image_manager = ImageManager(image_folder=os.path.join(ASSETS, "images"))
        image = make_canvas(case["canvas"])
        renderer = RichTextRenderer(font_manager, image_manager, image, lang=lang)
        options = build_options(case["options"])

        if case["kind"] == "complex":
            renderer.draw_complex_text(
                case["text"],
                polygon_vertices=[tuple(v) for v in case["polygon"]],
                padding=case["padding"],
                options=options,
            )
        else:
            renderer.draw_line(
                case["text"],
                position=tuple(case["position"]),
                alignment=ALIGN[case["alignment"]],
                options=options,
                vertical=case.get("vertical", False),
                vertical_line_spacing=case.get("vertical_line_spacing", 1.2),
                max_length=case.get("max_length"),
            )

        image.save(os.path.join(OUT, case["name"] + ".png"))
        print("生成", case["name"])

    with open(os.path.join(OUT, "cases.json"), "w", encoding="utf-8") as f:
        json.dump(CASES, f, ensure_ascii=False, indent=1)
    print(f"共 {len(CASES)} 组夹具 → {OUT}")


if __name__ == "__main__":
    main()
