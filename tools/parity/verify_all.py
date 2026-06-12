# -*- coding: utf-8 -*-
"""全量同态对等验证：本机旧栈按与 Rust render 子命令完全相同的条件
（同 cache-seed、同语料顺序、同单例缓存累积、同 workspace）渲染全部 154 张，
与 Rust 候选图逐像素对比。这是对生死门本体（渲染与旧引擎一致）的直接验证，
不经过 golden 代理。
用法：tools/parity/.venv/bin/python tools/parity/verify_all.py [Rust候选图目录]
"""
import json, os, sys, tempfile, types, glob, base64, io

TMP_HOME = tempfile.mkdtemp(prefix="verify-all-")
os.environ["HOME"] = TMP_HOME
HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
ASSETS = os.path.join(WORKSHOP, "assets")
CORPUS = os.path.abspath(os.path.join(WORKSHOP, "..", "render-parity-fixtures", "corpus"))
CANDIDATE = sys.argv[1] if len(sys.argv) > 1 else "/tmp/arkham-parity/candidate"
SEED = os.path.join(WORKSHOP, "fixtures", "golden-env", "text-box-cache-seed.json")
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
import numpy as np
from PIL import Image
from ResourceManager import FontManager, ImageManager
from create_card import CardCreator

# 单例管理器（与 Rust Pipeline 一致：跨卡缓存累积）
fm = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang="zh")
im = ImageManager(image_folder=os.path.join(ASSETS, "images"))
im.set_working_directory(os.path.join(WORKSHOP, "fixtures", "workspace-assets"))

# 注入与 Rust --cache-seed 相同的种子
seed = json.load(open(SEED, encoding="utf-8"))
for e in seed["entries"]:
    key = fm._build_text_box_key(e["family"], e["size"], e["text"])
    fm._store_text_box_cache_entry(key, e["family"], e["size"], e["text"], e["w"], e["h"])

creator = CardCreator(fm, im)

def decode_picture(d):
    pb = d.get("picture_base64", "")
    if not pb:
        return None
    b = pb.split(",", 1)[1] if pb.startswith("data:image/") else pb
    try:
        return Image.open(io.BytesIO(base64.b64decode(b))).copy()
    except Exception:
        return None

def finish_card(card, d):
    """与 Rust generate_card_image 一致的页脚流程"""
    if d.get("type") == "调查员小卡":
        return
    footer_icon_font = d.get("footer_icon_font") or None
    fe = fo = fc = None
    if d.get("type") == "调查员" and d.get("investigator_footer_type", "normal") == "big-art":
        fe = [
            {"type": "glow", "size": 8, "spread": 22, "opacity": 36, "color": (3, 0, 0)},
            {"type": "stroke", "size": 2, "opacity": 63, "color": (165, 157, 153)},
        ]
        fo, fc = 75, (3, 0, 0)
    card.set_footer_information(
        d.get("illustrator", ""), d.get("footer_copyright", ""),
        d.get("encounter_group_number", ""), d.get("card_number", ""),
        footer_icon=None, footer_icon_font=footer_icon_font,
        footer_effects=fe, footer_opacity=fo, footer_font_color=fc,
    )

def render_card(d):
    fm.set_lang(d.get("language", "zh"))
    card = creator.create_card(dict(d), picture_path=decode_picture(d))
    finish_card(card, d)
    return card.image

def diffcount(img, path):
    if not os.path.exists(path):
        return "候选缺失"
    a = np.array(img.convert("RGB")).astype(int)
    b = np.array(Image.open(path).convert("RGB")).astype(int)
    if a.shape != b.shape:
        return f"尺寸不一致 {a.shape} vs {b.shape}"
    return int((np.abs(a - b).sum(axis=2) > 0).sum())

paths = sorted(glob.glob(os.path.join(CORPUS, "*.card")))
zero = mismatch = err = 0
for p in paths:
    cid = os.path.basename(p)[:3]
    d = json.load(open(p, encoding="utf-8"))
    try:
        img = render_card(d)
        r = diffcount(img, os.path.join(CANDIDATE, cid + ".png"))
        results = [("", r)]
        # 双面卡（与 Rust render_cmd 一致）
        if str(d.get("version", "")) == "2.0" and d.get("back"):
            bj = dict(d["back"])
            bj.setdefault("version", d.get("version", "2.0"))
            if "front_name" not in bj and isinstance(d.get("name"), str):
                bj["front_name"] = d["name"]
            bj["is_back"] = True
            share = bj.get("share_front_picture")
            if share == "1" or (share and share != "0"):
                if d.get("picture_base64"):
                    bj["picture_base64"] = d["picture_base64"]
                if d.get("picture_layout"):
                    bj["picture_layout"] = d["picture_layout"]
                bj.setdefault("image_filter", "grayscale")
            back_img = render_card(bj)
            results.append(("_back", diffcount(back_img, os.path.join(CANDIDATE, cid + "_back.png"))))
        for suffix, r in results:
            tag = cid + suffix
            if r == 0:
                zero += 1
                print(f"[=0] {tag}")
            else:
                mismatch += 1
                print(f"[≠ ] {tag}: {r}")
    except Exception as e:
        err += 1
        print(f"[ER] {cid}: {e}")

print(f"\n逐像素全等 {zero} / 有差异 {mismatch} / 渲染错误 {err}")
