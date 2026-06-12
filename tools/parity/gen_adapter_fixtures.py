# -*- coding: utf-8 -*-
"""用旧引擎 CardAdapter + _preprocessing_json 对全部语料卡生成 JSON 转换夹具。

链路与 create_card 入口一致：set_lang → _get_other_side_name → CardAdapter.convert
→ _preprocessing_json。输出 fixtures/adapter/<id>.json（期望转换结果）。
"""
import json
import os
import sys
import tempfile
import types
import glob

TMP_HOME = tempfile.mkdtemp(prefix="adapter-fixture-home-")
os.environ["HOME"] = TMP_HOME

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
CORPUS = os.path.abspath(os.path.join(HERE, "..", "..", "..",
                                      "render-parity-fixtures", "corpus"))
ASSETS = os.path.join(WORKSHOP, "assets")
sys.path.insert(0, OLD)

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

OUT = os.path.join(WORKSHOP, "fixtures", "adapter")
os.makedirs(OUT, exist_ok=True)


def main():
    os.chdir(OLD)
    from ResourceManager import FontManager, ImageManager
    from create_card import CardCreator
    from card_cdapter import CardAdapter

    font_manager = FontManager(font_folder=os.path.join(ASSETS, "fonts"), lang="zh")
    image_manager = ImageManager(image_folder=os.path.join(ASSETS, "images"))
    creator = CardCreator(font_manager, image_manager)

    files = sorted(glob.glob(os.path.join(CORPUS, "*.card")))
    assert files, "语料目录为空"
    ok = 0
    for path in files:
        cid = os.path.basename(path)[:3]
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        # 内嵌底图与转换无关且体积大，剔除（Rust 端同样剔除后对比）
        data.pop("picture_base64", None)
        language = data.get("language", "zh")
        font_manager.set_lang(language)
        other_side_name = creator._get_other_side_name(data)
        adapter = CardAdapter(data, font_manager, other_side_name=other_side_name)
        converted = adapter.convert()
        processed = creator._preprocessing_json(converted)
        with open(os.path.join(OUT, cid + ".json"), "w", encoding="utf-8") as f:
            json.dump(processed, f, ensure_ascii=False, indent=1, sort_keys=True)
        ok += 1
    print(f"适配器夹具 {ok} 张 → {OUT}")


if __name__ == "__main__":
    main()
