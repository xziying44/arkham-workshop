# -*- coding: utf-8 -*-
"""受控环境重渲指定 golden 基准图（BLOCKER.md 解法②，用户已于 2026-06-12 授权）。

背景：138-143 共 6 张升级卡的 golden 携带生成机当时的私有文本盒缓存状态，
用户提供的 text_box_cache.json 覆盖不全（这 6 张正文词覆盖率仅 31-48%），
经裁决授权在受控环境重渲这 6 张作为新基准。

受控条件（与 verify_all.py / arkham-cli render --cache-seed 完全同态）：
- 隔离 HOME（无历史持久化缓存）
- 注入 fixtures/golden-env/text-box-cache-seed.json 种子
- 按语料顺序渲全部卡（缓存累积与全量验收一致），只落盘目标卡
- 旧栈完整管线渲染（新基准与 Rust 引擎已证 154/154 逐像素同态全等，
  即新基准可被两个引擎独立复现）

用法：
    tools/parity/.venv/bin/python tools/parity/rerender_golden.py 138 139 140 141 142 143
原 golden 自动备份到 fixtures/golden-env/replaced-golden-backup/。
"""
import base64
import glob
import io
import json
import os
import shutil
import sys
import tempfile
import types

TMP_HOME = tempfile.mkdtemp(prefix="rerender-golden-")
os.environ["HOME"] = TMP_HOME
WORKSHOP = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OLD = os.path.join(os.path.dirname(WORKSHOP), "arkham-homebrew")
ASSETS = os.path.join(WORKSHOP, "assets")
CORPUS = os.path.join(os.path.dirname(WORKSHOP), "render-parity-fixtures", "corpus")
GOLDEN = os.path.join(os.path.dirname(WORKSHOP), "render-parity-fixtures", "golden")
SEED = os.path.join(WORKSHOP, "fixtures", "golden-env", "text-box-cache-seed.json")
BACKUP = os.path.join(WORKSHOP, "fixtures", "golden-env", "replaced-golden-backup")

sys.path.insert(0, OLD)
_stub_bin = types.ModuleType("bin")
_stub_logger = types.ModuleType("bin.logger")


class _L:
    def info(self, *a, **k):
        pass

    def exception(self, *a, **k):
        pass


_stub_logger.logger_manager = _L()
_stub_cfg = types.ModuleType("bin.config_directory_manager")


class _C:
    def get_global_config_dir(self):
        return TMP_HOME

    def get_language_config_file_path(self):
        return os.path.join(TMP_HOME, "language_config.json")


_stub_cfg.config_dir_manager = _C()
sys.modules["bin"] = _stub_bin
sys.modules["bin.logger"] = _stub_logger
sys.modules["bin.config_directory_manager"] = _stub_cfg
os.chdir(OLD)

from PIL import Image  # noqa: E402
from ResourceManager import FontManager, ImageManager  # noqa: E402
from create_card import CardCreator  # noqa: E402

targets = set(sys.argv[1:])
if not targets:
    print(__doc__)
    sys.exit(2)

fm = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang="zh")
im = ImageManager(image_folder=os.path.join(ASSETS, "images"))
im.set_working_directory(os.path.join(WORKSHOP, "fixtures", "workspace-assets"))
creator = CardCreator(fm, im)

# 注入与 Rust --cache-seed 相同的种子（与 verify_all.py 相同方式）
seed = json.load(open(SEED, encoding="utf-8"))
for e in seed["entries"]:
    key = fm._build_text_box_key(e["family"], e["size"], e["text"])
    fm._store_text_box_cache_entry(key, e["family"], e["size"], e["text"], e["w"], e["h"])


def decode_picture(d):
    pb = d.get("picture_base64", "")
    if not pb:
        return None
    b = pb.split(",", 1)[1] if pb.startswith("data:image/") else pb
    return Image.open(io.BytesIO(base64.b64decode(b))).copy()


def finish_card(card, d):
    card.set_footer_information(
        d.get("illustrator", ""),
        d.get("footer_copyright", ""),
        d.get("encounter_group_number", ""),
        d.get("card_number", ""),
        footer_icon=None,
        footer_icon_font=d.get("footer_icon_font") or None,
        footer_effects=None,
        footer_opacity=None,
        footer_font_color=None,
    )


def render_card(d):
    fm.set_lang(d.get("language", "zh"))
    card = creator.create_card(dict(d), picture_path=decode_picture(d))
    finish_card(card, d)
    return card.image


os.makedirs(BACKUP, exist_ok=True)
paths = sorted(glob.glob(os.path.join(CORPUS, "*.card")))
done = 0
for p in paths:
    cid = os.path.basename(p)[:3]
    d = json.load(open(p, encoding="utf-8"))
    img = render_card(d)  # 全量按序渲染保持缓存累积一致
    # 双面卡背面也渲（背面渲染同样写缓存，与 verify_all/Rust render 同态）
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
        render_card(bj)
    if cid in targets:
        dst = os.path.join(GOLDEN, cid + ".png")
        bak = os.path.join(BACKUP, cid + ".png")
        if os.path.exists(dst) and not os.path.exists(bak):
            shutil.copy2(dst, bak)
        img.save(dst)
        done += 1
        print(f"[重渲] {cid} -> {dst}（原图已备份）")

print(f"\n完成：重渲 {done} 张，备份目录 {BACKUP}")
