#!/usr/bin/env python3
"""TTS 物品（卡牌对象）导出对等夹具：调用旧 bin/tts_card_converter.py 的
create_card_object_from_data / create_card_object_from_image 生成期望对象。

GUID 与 Transform 为随机量，连同结果一并写入夹具；Rust 测试注入相同 GUID/Transform
后比对其余字段（含 GMNotes/LuaScript/Tags/CustomDeck 等）逐字段相等。
"""
import json
import os
import sys

OLD_ROOT = os.path.abspath(
    os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew")
)
import importlib  # noqa: E402
import types  # noqa: E402

# 注入仅含 __path__ 的 bin 桩包，避免触发 bin/__init__.py 的 reportlab 等重依赖
_bin = types.ModuleType("bin")
_bin.__path__ = [os.path.join(OLD_ROOT, "bin")]
sys.modules["bin"] = _bin
TTSCardConverter = importlib.import_module("bin.tts_card_converter").TTSCardConverter  # noqa: E402

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "..", "fixtures", "tts_object")


def v2(**extra):
    cfg = {"version": "v2", "script_id": "ABCD1234"}
    cfg.update(extra)
    return cfg


PARAMS = {
    "card_id": 2700,
    "custom_deck_id": "2700",
    "face_url": "https://example.invalid/face.jpg",
    "back_url": "https://example.invalid/back.jpg",
    "num_width": 7,
    "num_height": 3,
    "unique_back": False,
}

# (名称, card 数据, 是否图片对象)
SCENARIOS = [
    ("asset_v2", {
        "type": "支援卡", "class": "守护者", "name": "测试支援", "subtitle": "副标题",
        "traits": ["盟友", "武器"], "cost": 3, "level": 2, "slot": "双手",
        "tts_config": v2(),
    }, False),
    ("investigator_v2", {
        "type": "调查员", "class": "探求者", "name": "测试调查员",
        "traits": ["学者"],
        "tts_config": v2(investigator={
            "willpower": 3, "intellect": 5, "combat": 2, "agility": 2,
            "health": 6, "sanity": 8,
        }),
    }, False),
    ("weakness_v2", {
        "type": "诡计卡", "class": "弱点", "name": "测试弱点",
        "tts_config": v2(),
    }, False),
    ("old_tts_script", {
        "type": "支援卡", "class": "中立", "name": "旧脚本卡",
        "tts_script": {
            "GMNotes": '{"id": "abc123", "type": "Asset", "class": "Neutral"}',
            "LuaScript": "-- 旧 Lua 脚本\nreturn 1",
        },
    }, False),
    ("image_card", "测试图片卡", True),
]


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    conv = TTSCardConverter(OLD_ROOT)
    names = []
    for name, data, is_image in SCENARIOS:
        if is_image:
            obj = conv.create_card_object_from_image(
                f"/tmp/{data}.png", PARAMS["card_id"], PARAMS["custom_deck_id"],
                PARAMS["face_url"], PARAMS["back_url"],
                PARAMS["num_width"], PARAMS["num_height"], PARAMS["unique_back"])
            payload = {"kind": "image", "image_name": data, "params": PARAMS, "object": obj}
        else:
            obj = conv.create_card_object_from_data(
                json.loads(json.dumps(data)), PARAMS["card_id"], PARAMS["custom_deck_id"],
                PARAMS["face_url"], PARAMS["back_url"],
                PARAMS["num_width"], PARAMS["num_height"], None, PARAMS["unique_back"])
            payload = {"kind": "card", "card": data, "params": PARAMS, "object": obj}
        with open(os.path.join(OUT_DIR, f"{name}.json"), "w", encoding="utf-8") as f:
            json.dump(payload, f, ensure_ascii=False, indent=2)
        names.append(name)

    with open(os.path.join(OUT_DIR, "index.json"), "w", encoding="utf-8") as f:
        json.dump(names, f, ensure_ascii=False, indent=2)
    print(f"已生成 {len(names)} 个 TTS 物品夹具 → {OUT_DIR}")


if __name__ == "__main__":
    main()
