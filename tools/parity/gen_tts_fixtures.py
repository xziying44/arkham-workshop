#!/usr/bin/env python3
"""TTS 脚本生成对等夹具：直接调用旧 bin/tts_script_generator.py，
为多组卡牌输出 (输入卡, 期望 GMNotes, 期望 LuaScript) 到 fixtures/tts/。

夹具供 crates/arkham-core/tests/tts_parity.rs 逐字节比对 Rust 实现。
所有场景均提供显式 tts_config.script_id，绕开 uuid8 随机兜底，确保确定性。
旧生成器需 templates/*.lua（脚本通过 __file__ 定位旧仓库 templates）。
"""
import json
import os
import sys

OLD_ROOT = os.path.abspath(
    os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew")
)
sys.path.insert(0, os.path.join(OLD_ROOT, "bin"))
import tts_script_generator as tg  # noqa: E402

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "..", "fixtures", "tts")


def v2(**extra):
    """构造 v2 tts_config，含显式 script_id"""
    cfg = {"version": "v2", "script_id": "ABCD1234"}
    cfg.update(extra)
    return cfg


# 场景：(名称, 卡数据)
SCENARIOS = [
    (
        "asset_basic",
        {
            "type": "支援卡",
            "class": "守护者",
            "traits": ["盟友", "武器"],
            "cost": 3,
            "level": 2,
            "slot": "双手",
            "tts_config": v2(),
        },
    ),
    (
        "event_uses",
        {
            "type": "事件卡",
            "class": "潜修者",
            "traits": ["法术"],
            "cost": 1,
            "tts_config": v2(entryTokens=[{"type": "Resource", "token": "resource", "count": 2}]),
        },
    ),
    (
        "investigator",
        {
            "type": "调查员",
            "class": "探求者",
            "traits": ["学者"],
            "tts_config": v2(
                investigator={
                    "willpowerIcons": 3,
                    "intellectIcons": 5,
                    "combatIcons": 2,
                    "agilityIcons": 2,
                    "extraToken": ["Tablet"],
                },
                signatures=[{"id": "SIG00001", "count": 1}, {"id": "SIG00001", "count": 1}, {"id": "SIG00002", "count": 2}],
                enablePhaseButtons=True,
            ),
        },
    ),
    (
        "location_double",
        {
            "type": "地点卡",
            "traits": ["地窖"],
            "location_icon": "绿菱",
            "location_link": ["红十", "蓝三角"],
            "victory": 1,
            "clues": "2<调查员>",
            "location_type": "已揭示",
            "back": {
                "type": "地点卡",
                "location_icon": "紫月",
                "location_link": ["绿菱"],
            },
            "tts_config": v2(),
        },
    ),
    (
        "act_threshold",
        {
            "type": "场景卡",
            "traits": ["序幕"],
            "threshold": "3<调查员>",
            "tts_config": v2(),
        },
    ),
    (
        "agenda_threshold",
        {
            "type": "密谋卡",
            "threshold": "8",
            "tts_config": v2(),
        },
    ),
    (
        "scenario_reference",
        {
            "type": "冒险参考卡",
            "scenario_type": 0,
            "skull": "-2 伤害",
            "cultist": "抽一张遭遇卡",
            "tts_config": v2(),
        },
    ),
    (
        "seal_asset",
        {
            "type": "支援卡",
            "class": "潜修者",
            "traits": ["法术"],
            "language": "zh",
            "tts_config": v2(seal={"enabled": True, "tokens": ["Skull", "Cultist"], "max": 2}),
        },
    ),
    (
        "upgrade_sheet",
        {
            "type": "定制卡",
            "tts_config": v2(
                upgrade={"coordinates": [[68, 206], [108, 206], [68, 290], [89, 580]]}
            ),
        },
    ),
    (
        "legacy_passthrough",
        {
            "type": "支援卡",
            "tts_config": {"version": "v1"},
            "tts_script": {"GMNotes": "{\"id\":\"OLD\"}", "LuaScript": "-- old"},
        },
    ),
]


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    gen = tg.TtsScriptGenerator(workspace_manager=None)
    index = []
    for name, card in SCENARIOS:
        result = gen.generate(json.loads(json.dumps(card)))
        fixture = {
            "card": card,
            "expected_gmnotes": result["GMNotes"],
            "expected_lua": result["LuaScript"],
        }
        with open(os.path.join(OUT_DIR, f"{name}.json"), "w", encoding="utf-8") as f:
            json.dump(fixture, f, ensure_ascii=False, indent=2)
        index.append(name)
        print(f"✓ {name}: GMNotes {len(result['GMNotes'])}B, Lua {len(result['LuaScript'])}B")
    with open(os.path.join(OUT_DIR, "index.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, ensure_ascii=False, indent=2)
    print(f"共 {len(index)} 个场景 → {os.path.abspath(OUT_DIR)}")


if __name__ == "__main__":
    main()
