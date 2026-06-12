# -*- coding: utf-8 -*-
"""三方验证：本机旧栈完整管线渲指定语料卡，与 Rust candidate 和 golden 分别对比。
用法：tools/parity/.venv/bin/python tools/parity/verify_local.py <id> [<id>...]
依赖 /tmp/candidate 已有 Rust 渲染输出。
"""
import json, os, sys, tempfile, types, glob

TMP_HOME = tempfile.mkdtemp(prefix="verify-local-")
os.environ["HOME"] = TMP_HOME
HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
ASSETS = os.path.join(WORKSHOP, "assets")
CORPUS = os.path.abspath(os.path.join(WORKSHOP, "..", "render-parity-fixtures", "corpus"))
GOLDEN = os.path.abspath(os.path.join(WORKSHOP, "..", "render-parity-fixtures", "golden"))
sys.path.insert(0, OLD)

_stub_bin = types.ModuleType("bin")
_stub_logger = types.ModuleType("bin.logger")
class _SilentLogger:
    def info(self, *a, **k): pass
    def exception(self, *a, **k): pass
_stub_logger.logger_manager = _SilentLogger()
_stub_cfg = types.ModuleType("bin.config_directory_manager")
class _TmpConfigDir:
    def get_global_config_dir(self): return TMP_HOME
    def get_language_config_file_path(self): return os.path.join(TMP_HOME, "language_config.json")
_stub_cfg.config_dir_manager = _TmpConfigDir()
sys.modules["bin"] = _stub_bin
sys.modules["bin.logger"] = _stub_logger
sys.modules["bin.config_directory_manager"] = _stub_cfg

os.chdir(OLD)
from ResourceManager import FontManager, ImageManager
from create_card import CardCreator
import base64, io
from PIL import Image


def render_one(cid):
    path = glob.glob(os.path.join(CORPUS, cid + "__*.card"))[0]
    data = json.load(open(path, encoding="utf-8"))
    fm = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang=data.get("language", "zh"))
    im = ImageManager(image_folder=os.path.join(ASSETS, "images"))
    im.set_working_directory(os.path.join(WORKSHOP, "fixtures", "workspace-assets"))
    creator = CardCreator(fm, im)
    pb = data.get("picture_base64", "")
    pic = None
    if pb:
        b = pb.split(",", 1)[1] if pb.startswith("data:image/") else pb
        pic = Image.open(io.BytesIO(base64.b64decode(b))).copy()
    card = creator.create_card(data, picture_path=pic)
    card_type = data.get("type", "")
    if card_type != "调查员小卡":
        footer_icon_font = data.get("footer_icon_font") or None
        footer_effects = footer_opacity = footer_font_color = None
        if card_type == "调查员" and data.get("investigator_footer_type", "normal") == "big-art":
            footer_effects = [
                {"type": "glow", "size": 8, "spread": 22, "opacity": 36, "color": (3, 0, 0)},
                {"type": "stroke", "size": 2, "opacity": 63, "color": (165, 157, 153)},
            ]
            footer_opacity = 75
            footer_font_color = (3, 0, 0)
        card.set_footer_information(
            data.get("illustrator", ""), data.get("footer_copyright", ""),
            data.get("encounter_group_number", ""), data.get("card_number", ""),
            footer_icon=None, footer_icon_font=footer_icon_font,
            footer_effects=footer_effects, footer_opacity=footer_opacity,
            footer_font_color=footer_font_color,
        )
    return card.image


def diffcount(a, b):
    a, b = a.convert("RGB"), b.convert("RGB")
    if a.size != b.size:
        return f"尺寸不一致 {a.size} vs {b.size}"
    ap, bp = a.load(), b.load()
    n = 0
    for y in range(a.height):
        for x in range(a.width):
            if ap[x, y] != bp[x, y]:
                n += 1
    return n


for cid in sys.argv[1:]:
    img = render_one(cid)
    img.save(f"/tmp/local_{cid}.png")
    cand = Image.open(f"/tmp/candidate/{cid}.png")
    gold = Image.open(os.path.join(GOLDEN, cid + ".png"))
    print(f"{cid}: 本机旧栈 vs Rust = {diffcount(img, cand)}，本机旧栈 vs golden = {diffcount(img, gold)}")
