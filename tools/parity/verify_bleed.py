# -*- coding: utf-8 -*-
"""阶段 B 出口门：镜像出血导出链对等验证（旧栈基准生成端）。
以与 Rust export 子命令完全相同的条件（同 cache-seed、同 workspace、
同导出参数）用旧栈 ExportHelper 导出每卡型 1 张，产物作为对比基准。
SSIM 对比由 arkham-cli compare 完成（见 tools/check_bleed.sh）。
用法：tools/parity/.venv/bin/python tools/parity/verify_bleed.py <基准输出目录>
"""
import json, os, sys, tempfile, types, glob, base64, io

TMP_HOME = tempfile.mkdtemp(prefix="verify-bleed-")
os.environ["HOME"] = TMP_HOME
HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
ASSETS = os.path.join(WORKSHOP, "assets")
CORPUS = os.path.abspath(os.path.join(WORKSHOP, "..", "render-parity-fixtures", "corpus"))
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/arkham-bleed/baseline"
SEED = os.path.join(WORKSHOP, "fixtures", "golden-env", "text-box-cache-seed.json")
sys.path.insert(0, OLD)

# 与 verify_all.py 相同的 bin 模块 stub（隔离日志与全局配置目录）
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
from PIL import Image
from ResourceManager import FontManager, ImageManager
from create_card import CardCreator
from ExportHelper import ExportHelper

# 与 Rust export 子命令一致的验收参数（镜像出血 / 裁剪 / 2mm / 300dpi）
EXPORT_PARAMS = {
    "format": "PNG",
    "size": "63.5mm × 88.9mm (2.5″ × 3.5″)",
    "dpi": 300,
    "bleed": 2,
    "bleed_mode": "裁剪",
    "bleed_model": "镜像出血",
}

fm = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang="zh")
im = ImageManager(image_folder=os.path.join(ASSETS, "images"))
im.set_working_directory(os.path.join(WORKSHOP, "fixtures", "workspace-assets"))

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


def finish_card(card, d, silence):
    """与 workspace_manager.generate_card_image 一致的页脚流程（silence 全空值）"""
    if d.get("type") == "调查员小卡":
        return
    if silence:
        card.set_footer_information("", "", "", "", footer_icon=None, footer_icon_font=None)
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


class FakeWorkspaceManager:
    """ExportHelper 所需的最小 WorkspaceManager 面（无文件系统/网络依赖）"""

    def __init__(self):
        self.creator = creator
        self.font_manager = fm
        self.image_manager = im
        self.config = {}

    def generate_card_image(self, json_data, silence=False):
        fm.set_lang(json_data.get("language", "zh"))
        if silence:
            card = creator.create_card_bottom_map(dict(json_data), picture_path=decode_picture(json_data))
        else:
            card = creator.create_card(dict(json_data), picture_path=decode_picture(json_data))
        finish_card(card, json_data, silence)
        return card


def export_card(helper, d):
    """对等 ExportHelper.export_card（绕过文件读取，json 已加载）"""
    card_json = creator._preprocessing_json(dict(d))
    card_layer = helper.workspace_manager.generate_card_image(card_json, False)
    card_map = helper.workspace_manager.generate_card_image(card_json, True)
    img = helper._bleeding(card_json, card_map.image)
    img = helper._draw_text_layer(img, card_layer.get_text_layer_metadata())
    return helper._apply_image_adjustments(
        img, saturation=helper.saturation, brightness=helper.brightness, gamma=helper.gamma
    )


def main():
    os.makedirs(OUT, exist_ok=True)
    helper = ExportHelper(dict(EXPORT_PARAMS), FakeWorkspaceManager())

    # 每卡型取排序后首张（与 Rust 冒烟同口径）
    by_type = {}
    for p in sorted(glob.glob(os.path.join(CORPUS, "*.card"))):
        d = json.load(open(p, encoding="utf-8"))
        by_type.setdefault(d.get("type", "?"), (p, d))

    ok = fail = 0
    for card_type, (p, d) in sorted(by_type.items()):
        cid = os.path.basename(p)[:3]
        try:
            img = export_card(helper, d)
            img.convert("RGB").save(os.path.join(OUT, cid + ".png"))
            ok += 1
            print(f"[OK ] {cid} {card_type}")
        except Exception as e:
            fail += 1
            print(f"[ERR] {cid} {card_type} -> {e}")

    print(f"\n基准导出完成：成功 {ok} / 失败 {fail}")
    sys.exit(0 if fail == 0 else 1)


main()
