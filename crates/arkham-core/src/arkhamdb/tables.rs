//! ArkhamDB 转换映射表（FACTION_MAP / TYPE_MAP_FRONT / SLOT_MAP / TEXT_FORMAT_MAP /
//! SPAN_ICON_MAP 对等），以及全局文本预处理用的有序正则规则。

/// 职阶代码 → 中文职阶名（FACTION_MAP）
pub fn faction_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "guardian" => "守护者",
        "seeker" => "探求者",
        "rogue" => "流浪者",
        "mystic" => "潜修者",
        "survivor" => "生存者",
        "neutral" => "中立",
        "mythos" => "遭遇",
        _ => return None,
    })
}

/// 正面类型代码 → 中文卡牌类型名（TYPE_MAP_FRONT）
pub fn type_name_front(code: &str) -> Option<&'static str> {
    Some(match code {
        "investigator" => "调查员",
        "asset" => "支援卡",
        "event" => "事件卡",
        "skill" => "技能卡",
        "treachery" => "诡计卡",
        "enemy" => "敌人卡",
        "location" => "地点卡",
        "story" => "故事卡",
        "act" => "场景卡",
        "agenda" => "密谋卡",
        "scenario" => "冒险参考卡",
        _ => return None,
    })
}

/// 槽位英文 → 中文（SLOT_MAP）
pub fn slot_name(code: &str) -> Option<&'static str> {
    Some(match code {
        "Ally" => "盟友",
        "Body" => "身体",
        "Accessory" => "饰品",
        "Hand" => "手部",
        "Hand x2" => "双手",
        "Arcane" => "法术",
        "Arcane x2" => "双法术",
        "Tarot" => "塔罗",
        _ => return None,
    })
}

/// span 图标类名 → emoji（SPAN_ICON_MAP），顺序无关，取首个命中的类名
pub fn span_icon(class: &str) -> Option<&'static str> {
    Some(match class {
        "icon-reaction" => "⭕",
        "icon-action" => "➡️",
        "icon-free" => "⚡",
        "icon-fast" => "⚡",
        "icon-willpower" => "🧠",
        "icon-intellect" => "📚",
        "icon-combat" => "👊",
        "icon-agility" => "🦶",
        "icon-wild" => "❓",
        "icon-skull" => "💀",
        "icon-cultist" => "👤",
        "icon-tablet" => "📜",
        "icon-elder_thing" => "👹",
        "icon-auto_fail" => "🐙",
        "icon-elder_sign" => "⭐",
        "icon-bless" => "🌟",
        "icon-curse" => "🌑",
        "icon-guardian" => "🛡️",
        "icon-seeker" => "🔍",
        "icon-rogue" => "🚶",
        "icon-mystic" => "🧘",
        "icon-survivor" => "🏕️",
        _ => return None,
    })
}

/// 全局文本图标替换表（TEXT_FORMAT_MAP），顺序敏感；
/// 作用于整个卡牌 JSON 序列化串。替换串中的 `\"` 在 JSON 解析后还原为 `"`。
pub const TEXT_FORMAT_RULES: &[(&str, &str)] = &[
    // 行动图标
    (r"\[action\]", "➡️"),
    (r"\[reaction\]", "⭕"),
    (r"\[free\]", "⚡"),
    (r"\[fast\]", "⚡"),
    // 属性图标
    (r"\[willpower\]", "🧠"),
    (r"\[intellect\]", "📚"),
    (r"\[combat\]", "👊"),
    (r"\[agility\]", "🦶"),
    (r"\[wild\]", "❓"),
    // 混沌标记
    (r"\[skull\]", "💀"),
    (r"\[cultist\]", "👤"),
    (r"\[tablet\]", "📜"),
    (r"\[elder_thing\]", "👹"),
    (r"\[auto_fail\]", "🐙"),
    (r"\[elder_sign\]", "⭐"),
    // 修正
    (r"\[bless\]", "🌟"),
    (r"\[curse\]", "🌑"),
    (r"\[frost\]", "❄️"),
    (r"\[seal_a\]", r#"<font name=\"arkham-icons\">1</font>"#),
    (r"\[seal_c\]", r#"<font name=\"arkham-icons\">3</font>"#),
    (r"\[seal_b\]", r#"<font name=\"arkham-icons\">4</font>"#),
    (r"\[seal_d\]", r#"<font name=\"arkham-icons\">5</font>"#),
    (r"\[seal_e\]", r#"<font name=\"arkham-icons\">2</font>"#),
    // 其他
    (r"\[guardian\]", "🛡️"),
    (r"\[seeker\]", "🔍"),
    (r"\[rogue\]", "🚶"),
    (r"\[mystic\]", "🧘"),
    (r"\[survivor\]", "🏕️"),
    (r"\[per_investigator\]", "🕵️"),
];
