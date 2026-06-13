#!/usr/bin/env python3
"""ArkhamDB 导入对等夹具生成器。

用旧实现 bin/arkhamdb2card.py 的 ArkhamDBConverter 对一批代表性玩家卡（取自
本地 remaek_card/db_cards.json 静态库，非真实 API 调用）与一张合成的“格式化压力卡”
生成期望 .card JSON，供 Rust 集成测试逐字段对等比对。

输出：fixtures/arkhamdb/<name>.json，含 {source, side, expected}；index.json 为名单。
"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
HOMEBREW = os.path.abspath(os.path.join(WORKSHOP, "..", "arkham-homebrew"))
sys.path.insert(0, os.path.join(HOMEBREW, "bin"))

from arkhamdb2card import ArkhamDBConverter  # noqa: E402

OUT_DIR = os.path.join(WORKSHOP, "fixtures", "arkhamdb")

# 代表性真实卡（code, 是否取背面）：覆盖调查员双面 / 唯一支援 / 多职阶 / 事件 / 技能 / 基础弱点
REAL_CARDS = [
    ("inv_front", "01001", False),
    ("inv_back", "01001", True),
    ("asset_unique", "01006", False),
    ("asset_multiclass", "05116", False),
    ("event_taboo", "01010", False),
    ("event_supply", "01088", False),
    ("weakness_basic", "01096", False),
]


def load_db():
    path = os.path.join(HOMEBREW, "remaek_card", "db_cards.json")
    with open(path, "r", encoding="utf-8") as f:
        return json.load(f)


def pick_extra(db):
    """自动补一张带槽位+生命理智的支援、一张带投入图标的技能。"""
    extra = []
    slot_asset = next(
        (c for c in db if c.get("type_code") == "asset" and c.get("slot")
         and c.get("health") is not None), None)
    if slot_asset:
        extra.append(("asset_slot", slot_asset["code"], False))
    skill = next(
        (c for c in db if c.get("type_code") == "skill" and c.get("skill_willpower")), None)
    if skill:
        extra.append(("skill_icon", skill["code"], False))
    return extra


def synthetic_stress():
    """合成格式化压力卡：覆盖图标代码 / [[特性]] / 粗斜体 / 封印 / hdr / 列表 / cite。"""
    return {
        "code": "T0001",
        "type_code": "asset",
        "name": "测试卡",
        "subname": "压力样例",
        "faction_code": "mystic",
        "xp": 3,
        "cost": 2,
        "slot": "Arcane",
        "health": 2,
        "sanity": 2,
        "skill_willpower": 1,
        "skill_wild": 1,
        "traits": "法术. 仪式.",
        "position": 77,
        "illustrator": "Tester",
        "text": "[action]花费1[willpower]：[[法术]]生效。[seal_a]\n"
                "<b>【强调】</b> 与 <i>斜体</i> 文本。\n"
                "- 列表项甲\n- 列表项乙",
        "flavor": "<i>风味引文</i><cite>作者</cite>",
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    db = load_db()
    idx = {c.get("code"): c for c in db}

    cards = list(REAL_CARDS) + pick_extra(db)
    names = []

    for name, code, is_back in cards:
        raw = idx.get(code)
        if raw is None:
            print(f"跳过缺失卡 {code}")
            continue
        conv = ArkhamDBConverter(json.loads(json.dumps(raw)))
        expected = conv.convert_back() if is_back else conv.convert_front()
        if expected is None:
            print(f"跳过空结果 {code}")
            continue
        write_fixture(name, raw, is_back, expected)
        names.append(name)

    # 合成压力卡
    syn = synthetic_stress()
    conv = ArkhamDBConverter(json.loads(json.dumps(syn)))
    write_fixture("stress_format", syn, False, conv.convert_front())
    names.append("stress_format")

    with open(os.path.join(OUT_DIR, "index.json"), "w", encoding="utf-8") as f:
        json.dump(names, f, ensure_ascii=False, indent=2)
    print(f"已生成 {len(names)} 个夹具 → {OUT_DIR}")


def write_fixture(name, source, is_back, expected):
    payload = {
        "source": source,
        "side": "back" if is_back else "front",
        "expected": expected,
    }
    with open(os.path.join(OUT_DIR, f"{name}.json"), "w", encoding="utf-8") as f:
        json.dump(payload, f, ensure_ascii=False, indent=2)


if __name__ == "__main__":
    main()
