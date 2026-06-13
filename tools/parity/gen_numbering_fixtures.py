#!/usr/bin/env python3
"""编号方案对等夹具生成器：直接调用旧 bin/card_numbering.py，
为多组场景输出 (输入, 期望方案, 期望应用结果) 到 fixtures/numbering/。

夹具供 crates/arkham-core/tests/numbering_parity.rs 逐字节比对 Rust 实现。
旧模块为纯 Python（仅 typing 依赖），系统 python3 可直接运行。
"""
import json
import os
import sys

OLD_BIN = os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew", "bin")
sys.path.insert(0, os.path.abspath(OLD_BIN))
import card_numbering as cn  # noqa: E402

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "..", "fixtures", "numbering")


def card(filename, ctype, **kw):
    """构造一张卡（含 filename），kw 透传 name/class/level/encounter_group/quantity 等"""
    return {"filename": filename, "type": ctype, **kw}


def encounter(name, order=0):
    return {"name": name, "order": order}


# 场景集合：每项 = (名称, 卡列表, 遭遇组列表, 选项)
SCENARIOS = [
    (
        "no_encounter_player",
        [
            card("g1.card", "支援卡", name="守卫", **{"class": "守护者"}, level=2),
            card("inv.card", "调查员", name="罗兰", **{"class": "守护者"}),
            card("seeker.card", "事件卡", name="洞察", **{"class": "探求者"}, level=0),
            card("g0.card", "技能卡", name="勇气", **{"class": "守护者"}, level=1),
        ],
        [],
        {"no_encounter_position": "before", "start_number": 1},
    ),
    (
        "encounter_groups_order",
        [
            card("e1.card", "敌人卡", name="食尸鬼", encounter_group="腐化", quantity=3),
            card("e2.card", "诡计卡", name="低语", encounter_group="腐化", quantity=1),
            card("e3.card", "地点卡", name="墓地", encounter_group="亡灵", quantity=2),
            card("free.card", "故事卡", name="序章"),
        ],
        [encounter("亡灵", order=1), encounter("腐化", order=0)],
        {"no_encounter_position": "before", "start_number": 1},
    ),
    (
        "no_encounter_after",
        [
            card("e1.card", "敌人卡", name="猎犬", encounter_group="狩猎", quantity=2),
            card("free.card", "事件卡", name="逃跑", **{"class": "生存者"}, level=0),
        ],
        [encounter("狩猎", order=0)],
        {"no_encounter_position": "after", "start_number": 10},
    ),
    (
        "signature_and_bonded",
        [
            card("weak.card", "事件卡", name="梦魇", bonded_to="inv.card"),
            card(
                "inv.card",
                "调查员",
                name="黛西",
                **{"class": "探求者"},
                tts_config={"signatures": [{"path": "sig1.card"}, {"path": "sig2.card"}]},
            ),
            card("sig2.card", "技能卡", name="博学", **{"class": "探求者"}, level=0),
            card("sig1.card", "支援卡", name="禁书", **{"class": "探求者"}, level=0),
            card("other.card", "支援卡", name="手电", **{"class": "中立"}, level=1),
        ],
        [],
        {"no_encounter_position": "before", "start_number": 1},
    ),
    (
        "footer_and_minicard_excluded",
        [
            card("mini.card", "调查员小卡", name="小卡"),
            card("a.card", "支援卡", name="物资", **{"class": "流浪者"}, level=3),
            card("b.card", "支援卡", name="工具", **{"class": "流浪者"}, level="2"),
        ],
        [],
        {
            "no_encounter_position": "before",
            "start_number": 1,
            "footer_copyright": "© 测试",
            "footer_icon_path": "icons/test.png",
        },
    ),
]


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    index = []
    for name, cards, sets, opts in SCENARIOS:
        plan = cn.generate_numbering_plan(
            cards_data=[dict(c) for c in cards],
            encounter_sets=sets,
            no_encounter_position=opts.get("no_encounter_position", "before"),
            start_number=opts.get("start_number", 1),
            footer_copyright=opts.get("footer_copyright", ""),
            footer_icon_path=opts.get("footer_icon_path", ""),
        )
        applied = cn.apply_numbering_plan([dict(c) for c in cards], plan)
        fixture = {
            "cards": cards,
            "encounter_sets": sets,
            "options": opts,
            "expected_plan": plan,
            "expected_applied": applied,
        }
        path = os.path.join(OUT_DIR, f"{name}.json")
        with open(path, "w", encoding="utf-8") as f:
            json.dump(fixture, f, ensure_ascii=False, indent=2)
        index.append(name)
        print(f"✓ {name}: {len(plan)} 张卡")
    with open(os.path.join(OUT_DIR, "index.json"), "w", encoding="utf-8") as f:
        json.dump(index, f, ensure_ascii=False, indent=2)
    print(f"共 {len(index)} 个场景 → {os.path.abspath(OUT_DIR)}")


if __name__ == "__main__":
    main()
