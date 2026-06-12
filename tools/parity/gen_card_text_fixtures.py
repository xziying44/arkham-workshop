# -*- coding: utf-8 -*-
"""用旧引擎 Card 装配方法生成对照夹具（批1+批2 全覆盖）。

真实栈：Card + FontManager/ImageManager 全链，stub bin 包同 gen_rich_text_fixtures。
输出：fixtures/card_text/cases.json（输入参数）+ <name>.png（渲染结果）。
"""
import json
import os
import sys
import tempfile
import types

TMP_HOME = tempfile.mkdtemp(prefix="card-text-fixture-home-")
os.environ["HOME"] = TMP_HOME

HERE = os.path.dirname(os.path.abspath(__file__))
OLD = os.path.abspath(os.path.join(HERE, "..", "..", "..", "arkham-homebrew"))
WORKSHOP = os.path.abspath(os.path.join(HERE, "..", ".."))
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

OUT = os.path.join(WORKSHOP, "fixtures", "card_text")
os.makedirs(OUT, exist_ok=True)

CASES = [
    # ---------- set_card_cost ----------
    {
        "name": "cost_normal",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_card_cost", "cost": 3}],
    },
    {
        "name": "cost_x_bigart",
        "lang": "zh", "card_type": "大画-事件卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_card_cost", "cost": -2}],
    },
    {
        "name": "cost_none",
        "lang": "zh", "card_type": "事件卡", "card_class": "探求者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_card_cost", "cost": -10}],
    },
    # ---------- set_health_and_horror ----------
    {
        "name": "hh_generic",
        "lang": "zh", "card_type": "事件卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": 3, "horror": 2}],
    },
    {
        "name": "hh_star_x",
        "lang": "zh", "card_type": "事件卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": -2, "horror": -1}],
    },
    {
        "name": "hh_none999",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": -999, "horror": -999}],
    },
    {
        "name": "hh_investigator",
        "lang": "zh", "card_type": "调查员卡", "card_class": "潜修者",
        "width": 1049, "height": 739,
        "calls": [{"method": "set_health_and_horror", "health": 9, "horror": -1}],
    },
    {
        "name": "hh_location",
        "lang": "zh", "card_type": "地点卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": 3, "horror": 2}],
    },
    {
        "name": "hh_enemy",
        "lang": "zh", "card_type": "敌人卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": 5, "horror": 4}],
    },
    {
        "name": "hh_bigart",
        "lang": "zh", "card_type": "大画-支援卡", "card_class": "潜修者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_health_and_horror", "health": 4, "horror": -2}],
    },
    # ---------- set_number_value ----------
    {
        "name": "num_per_enemy",
        "lang": "zh", "card_type": "敌人卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_number_value", "position": [300, 500],
                   "text": "3<per>", "font_size": 44}],
    },
    {
        "name": "num_dash_scenario",
        "lang": "zh", "card_type": "场景卡", "card_class": "default",
        "width": 1049, "height": 739,
        "calls": [{"method": "set_number_value", "position": [300, 300],
                   "text": "-", "font_size": 44}],
    },
    {
        "name": "num_star",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_number_value", "position": [300, 500],
                   "text": "*", "font_size": 44}],
    },
    {
        "name": "num_qx",
        "lang": "zh", "card_type": "敌人卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [
            {"method": "set_number_value", "position": [200, 400],
             "text": "?", "font_size": 44},
            {"method": "set_number_value", "position": [400, 400],
             "text": "X", "font_size": 44},
        ],
    },
    # ---------- set_footer_information ----------
    {
        "name": "footer_zh",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "张三 Artist", "footer_copyright": "© 2024 FFG 版权",
                   "encounter_group_number": "12/24", "card_number": "101a",
                   "footer_icon_font": "t"}],
    },
    {
        "name": "footer_enemy",
        "lang": "zh", "card_type": "敌人卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "李四", "footer_copyright": "© 2024 测试",
                   "encounter_group_number": "3/8", "card_number": "77"}],
    },
    {
        "name": "footer_story_icon",
        "lang": "zh", "card_type": "故事卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "", "footer_copyright": "© 2024 故事版权",
                   "encounter_group_number": "", "card_number": "9",
                   "footer_icon": "UI-伤害"}],
    },
    {
        "name": "footer_agenda",
        "lang": "zh", "card_type": "密谋卡", "card_class": "default",
        "width": 1049, "height": 739,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "画师甲", "footer_copyright": "© FFG",
                   "encounter_group_number": "2/6", "card_number": "55"}],
    },
    {
        "name": "footer_act_mirror",
        "lang": "zh", "card_type": "场景卡", "card_class": "default",
        "width": 1049, "height": 739, "is_mirror": True,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "画师乙", "footer_copyright": "© FFG",
                   "encounter_group_number": "4/6", "card_number": "56"}],
    },
    {
        "name": "footer_investigator",
        "lang": "zh", "card_type": "调查员卡", "card_class": "流浪者",
        "width": 1049, "height": 739,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "Artist Wang", "footer_copyright": "© 2024",
                   "encounter_group_number": "", "card_number": "60"}],
    },
    {
        "name": "footer_bigart",
        "lang": "zh", "card_type": "大画-技能卡", "card_class": "生存者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "插画家", "footer_copyright": "© 大画版权",
                   "encounter_group_number": "", "card_number": "88"}],
    },
    {
        "name": "footer_en",
        "lang": "en", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "John Doe", "footer_copyright": "© 2024 FFG",
                   "encounter_group_number": "5/10", "card_number": "42"}],
    },
    # ---------- draw_victory_points ----------
    {
        "name": "victory_int",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [{"method": "draw_victory_points", "position": [369, 830],
                   "victory": 2}],
    },
    {
        "name": "victory_multi",
        "lang": "zh", "card_type": "地点卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "draw_victory_points", "position": [369, 700],
                   "victory": "胜利1。<br>胜利2。"}],
    },
    {
        "name": "victory_bigart_en",
        "lang": "en", "card_type": "大画-技能卡", "card_class": "生存者",
        "width": 739, "height": 1049,
        "calls": [{"method": "draw_victory_points", "position": [369, 830],
                   "victory": 3}],
    },
    # ---------- draw_scenario_card ----------
    {
        "name": "scenario_single",
        "lang": "zh", "card_type": "冒险参考卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "draw_scenario_card",
                   "scenario_card": {
                       "skull": "失败。每有一个<诅咒>标记，难度+1。",
                       "cultist": "<font name=\"思源黑体\">揭示</font>：放置1个毁灭标记。"
                   },
                   "resource_name": ""}],
    },
    {
        "name": "scenario_groups_res",
        "lang": "zh", "card_type": "冒险参考卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [{"method": "draw_scenario_card",
                   "scenario_card": {
                       "skull": "骷髅效果：检定失败。",
                       "groups": [{"tokens": ["cultist", "tablet"],
                                   "text": "组合效果：受到1点恐惧。"}],
                       "elder_thing": "古神效果：弃掉一张手牌。"
                   },
                   "resource_name": "测试资源"}],
    },
    {
        "name": "footer_scenario_ffg",
        "lang": "zh", "card_type": "冒险参考卡", "card_class": "default",
        "width": 739, "height": 1049, "is_back": True,
        "calls": [{"method": "set_footer_information",
                   "illustrator": "", "footer_copyright": "© 2016 FFG",
                   "encounter_group_number": "1/16", "card_number": "104",
                   "footer_icon_font": "<font name=\"packicon_coreset\">i</font>"}],
    },
    # ---------- 批1 装配 ----------
    {
        "name": "batch1_level_slots",
        "lang": "zh", "card_type": "支援卡", "card_class": "守护者",
        "width": 739, "height": 1049,
        "calls": [
            {"method": "set_card_level", "level": 3},
            {"method": "add_slots", "slots": "手部"},
            {"method": "add_slots", "slots": "盟友"},
            {"method": "add_submit_icon", "icon": "意志"},
            {"method": "add_submit_icon", "icon": "战力"},
        ],
    },
    {
        "name": "batch1_bigart_level",
        "lang": "zh", "card_type": "大画-支援卡", "card_class": "潜修者",
        "width": 739, "height": 1049,
        "calls": [
            {"method": "set_card_level", "level": None},
            {"method": "add_slots", "slots": "手部"},
            {"method": "add_submit_icon", "icon": "敏捷"},
        ],
    },
    {
        "name": "batch1_custom_level",
        "lang": "zh", "card_type": "事件卡", "card_class": "潜修者",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_card_level", "level": -2}],
    },
    {
        "name": "batch1_weakness_treachery",
        "lang": "zh", "card_type": "诡计卡", "card_class": "弱点",
        "width": 739, "height": 1049,
        "calls": [
            {"method": "set_basic_weakness_icon"},
            {"method": "set_encounter_icon", "icon_name": "遭遇组-基础弱点-1"},
        ],
    },
    {
        "name": "batch1_location_icons",
        "lang": "zh", "card_type": "地点卡", "card_class": "default",
        "width": 739, "height": 1049,
        "calls": [
            {"method": "set_location_icon", "index": 0, "icon": "橙圆"},
            {"method": "set_location_icon", "index": 1, "icon": "橙心"},
            {"method": "set_location_icon", "index": 3, "icon": "深紫星"},
            {"method": "set_encounter_icon", "icon_name": "UI-伤害"},
        ],
    },
    {
        "name": "batch1_subclass",
        "lang": "zh", "card_type": "事件卡", "card_class": "多职阶",
        "width": 739, "height": 1049,
        "calls": [{"method": "set_subclass_icon", "subclass": ["守护者", "探求者"]}],
    },
]


def apply_call(card, image_manager, call):
    """按 method 分发调用旧栈 Card 方法"""
    m = call["method"]
    if m == "set_card_cost":
        card.set_card_cost(call["cost"])
    elif m == "set_health_and_horror":
        card.set_health_and_horror(call["health"], call["horror"])
    elif m == "set_number_value":
        card.set_number_value(tuple(call["position"]), call["text"],
                              font_size=call["font_size"])
    elif m == "set_footer_information":
        icon = None
        if call.get("footer_icon"):
            icon = image_manager.get_image(call["footer_icon"])
        card.set_footer_information(
            illustrator=call.get("illustrator", ""),
            footer_copyright=call.get("footer_copyright", ""),
            encounter_group_number=call.get("encounter_group_number", ""),
            card_number=call.get("card_number", ""),
            footer_icon=icon,
            footer_icon_font=call.get("footer_icon_font"),
        )
    elif m == "draw_victory_points":
        card.draw_victory_points(tuple(call["position"]), call["victory"])
    elif m == "draw_scenario_card":
        card.draw_scenario_card(call["scenario_card"], call.get("resource_name", ""))
    elif m == "set_card_level":
        card.set_card_level(call["level"])
    elif m == "add_slots":
        card.add_slots(call["slots"])
    elif m == "add_submit_icon":
        card.add_submit_icon(call["icon"])
    elif m == "set_basic_weakness_icon":
        card.set_basic_weakness_icon()
    elif m == "set_encounter_icon":
        card.set_encounter_icon(call["icon_name"])
    elif m == "set_location_icon":
        card.set_location_icon(call["index"], call["icon"])
    elif m == "set_subclass_icon":
        card.set_subclass_icon(call["subclass"])
    else:
        raise ValueError(f"未知方法: {m}")


def main():
    os.chdir(OLD)
    from ResourceManager import FontManager, ImageManager
    from Card import Card

    for case in CASES:
        font_manager = FontManager(font_folder=os.path.join(ASSETS, "fonts"),
                                   lang=case["lang"])
        image_manager = ImageManager(image_folder=os.path.join(ASSETS, "images"))
        card = Card(
            width=case["width"],
            height=case["height"],
            font_manager=font_manager,
            image_manager=image_manager,
            card_type=case["card_type"],
            card_class=case["card_class"],
            is_back=case.get("is_back", False),
            is_mirror=case.get("is_mirror", False),
        )
        for call in case["calls"]:
            apply_call(card, image_manager, call)
        card.image.save(os.path.join(OUT, case["name"] + ".png"))
        print("生成", case["name"])

    with open(os.path.join(OUT, "cases.json"), "w", encoding="utf-8") as f:
        json.dump(CASES, f, ensure_ascii=False, indent=1)
    print(f"共 {len(CASES)} 组夹具 → {OUT}")


if __name__ == "__main__":
    main()
