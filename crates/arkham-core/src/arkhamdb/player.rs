//! 玩家卡转换（_extract_common_player_card_properties 及 asset/event/skill/treachery/
//! investigator 各 _convert_*_front/back 对等）。

use super::tables::{faction_name, slot_name};
use super::text::{format_flavor_text, format_text};
use serde_json::{json, Map, Value};

/// 卡牌原始数据的只读访问辅助
type Obj = Map<String, Value>;

/// data.get(key) 为字符串时返回，否则空串（对等 .get(key, "")）
fn s<'a>(d: &'a Obj, key: &str) -> &'a str {
    d.get(key).and_then(Value::as_str).unwrap_or("")
}

/// data.get(key) 是否真值（对等 Python `if data.get(key):`）
fn truthy(d: &Obj, key: &str) -> bool {
    match d.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::Null) | None => false,
        Some(_) => true,
    }
}

/// 整数字段（默认 0），对等 self.data.get(key, 0)
fn int_or0(d: &Obj, key: &str) -> i64 {
    d.get(key).and_then(Value::as_i64).unwrap_or(0)
}

/// 特性串 → 列表：把 '.' 换空格后按空白切分去空
fn split_traits(raw: &str) -> Vec<Value> {
    raw.replace('.', " ")
        .split_whitespace()
        .map(|t| Value::String(t.to_string()))
        .collect()
}

/// 提取玩家卡通用属性（_extract_common_player_card_properties）
fn extract_common(d: &Obj) -> Obj {
    let mut c = Map::new();

    // 标题 / 副标题
    let mut name = s(d, "name").to_string();
    if truthy(d, "is_unique") {
        name = format!("🏅{name}");
    }
    c.insert("name".into(), Value::String(name));
    if truthy(d, "subname") {
        c.insert("subtitle".into(), json!(s(d, "subname")));
    }

    // 职阶（弱点 / 多职阶）
    match d.get("subtype_code").and_then(Value::as_str) {
        Some("weakness") => {
            c.insert("class".into(), json!("弱点"));
        }
        Some("basicweakness") => {
            c.insert("class".into(), json!("弱点"));
            c.insert("weakness_type".into(), json!("基础弱点"));
        }
        _ => {
            let factions: Vec<&str> = ["faction_code", "faction2_code", "faction3_code"]
                .iter()
                .filter_map(|code| {
                    let v = d.get(*code).and_then(Value::as_str)?;
                    if v.is_empty() {
                        return None;
                    }
                    faction_name(v)
                })
                .collect();
            if factions.len() > 1 {
                c.insert("class".into(), json!("多职阶"));
                c.insert("subclass".into(), json!(factions));
            } else if factions.len() == 1 {
                c.insert("class".into(), json!(factions[0]));
            } else {
                c.insert("class".into(), json!("中立"));
            }
        }
    }

    // 等级
    let level = d.get("xp").cloned().unwrap_or(json!(-1));
    c.insert("level".into(), level);

    // 费用：present → 原值（去 null 后不可能为 None），缺省 → -1
    let cost = if d.contains_key("cost") {
        d.get("cost").cloned().unwrap_or(json!(-2))
    } else {
        json!(-1)
    };
    c.insert("cost".into(), cost);

    // 投入图标
    let mut icons: Vec<Value> = Vec::new();
    for (key, label) in [
        ("skill_willpower", "意志"),
        ("skill_intellect", "智力"),
        ("skill_combat", "战力"),
        ("skill_agility", "敏捷"),
        ("skill_wild", "狂野"),
    ] {
        for _ in 0..int_or0(d, key) {
            icons.push(json!(label));
        }
    }
    c.insert("submit_icon".into(), Value::Array(icons));

    // 特性
    c.insert("traits".into(), Value::Array(split_traits(s(d, "traits"))));

    // 遭遇组标记
    if truthy(d, "encounter_code") {
        c.insert("is_encounter".into(), json!(true));
    }

    c
}

/// 补充正文 / 风味 / 胜利 / 复仇 / 遭遇组（asset/event/skill/treachery 共用尾段）
fn add_text_tail(c: &mut Obj, d: &Obj) {
    c.insert("body".into(), json!(format_text(s(d, "text"))));
    c.insert("flavor".into(), json!(format_flavor_text(s(d, "flavor"))));
    if let Some(v) = d.get("victory") {
        c.insert("victory".into(), v.clone());
    }
    if let Some(v) = d.get("vengeance") {
        c.insert("vengeance".into(), v.clone());
    }
    if truthy(d, "encounter_code") {
        c.insert("encounter_group".into(), json!(s(d, "encounter_code")));
    }
}

/// 支援卡正面（_convert_asset_front）
pub fn asset_front(d: &Obj) -> Obj {
    let mut c = extract_common(d);
    c.insert("health".into(), d.get("health").cloned().unwrap_or(json!(-1)));
    c.insert("horror".into(), d.get("sanity").cloned().unwrap_or(json!(-1)));

    // 槽位
    c.insert("slots".into(), Value::Null);
    c.insert("slots2".into(), Value::Null);
    let slot_str = s(d, "slot");
    if !slot_str.is_empty() {
        let parts: Vec<&str> = slot_str.split('.').map(str::trim).collect();
        if parts.len() == 1 {
            c.insert("slots".into(), opt_slot(parts[0]));
        } else if parts.len() == 2 {
            c.insert("slots".into(), opt_slot(parts[1]));
            c.insert("slots2".into(), opt_slot(parts[0]));
        }
    }
    add_text_tail(&mut c, d);
    c
}

fn opt_slot(name: &str) -> Value {
    slot_name(name).map(|v| json!(v)).unwrap_or(Value::Null)
}

/// 事件卡正面（_convert_event_front）
pub fn event_front(d: &Obj) -> Obj {
    let mut c = extract_common(d);
    add_text_tail(&mut c, d);
    c
}

/// 技能卡正面（_convert_skill_front）
pub fn skill_front(d: &Obj) -> Obj {
    let mut c = extract_common(d);
    add_text_tail(&mut c, d);
    c
}

/// 诡计卡正面（_convert_treachery_front）：有副标题则并入名称
pub fn treachery_front(d: &Obj) -> Obj {
    let mut c = extract_common(d);
    if let Some(sub) = c.get("subtitle").and_then(Value::as_str).map(str::to_string) {
        let name = c.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        c.insert("name".into(), json!(format!("{name}({sub})")));
    }
    add_text_tail(&mut c, d);
    c
}

/// 调查员正面（_convert_investigator_front）
pub fn investigator_front(d: &Obj) -> Obj {
    let mut c = Map::new();
    let mut name = s(d, "name").to_string();
    if truthy(d, "is_unique") {
        name = format!("🏅{name}");
    }
    c.insert("name".into(), json!(name));
    c.insert("subtitle".into(), json!(s(d, "subname")));
    c.insert("class".into(), faction_class(d));
    c.insert(
        "attribute".into(),
        json!([
            int_or0(d, "skill_willpower"),
            int_or0(d, "skill_intellect"),
            int_or0(d, "skill_combat"),
            int_or0(d, "skill_agility"),
        ]),
    );
    c.insert("health".into(), d.get("health").cloned().unwrap_or(Value::Null));
    c.insert("horror".into(), d.get("sanity").cloned().unwrap_or(Value::Null));
    c.insert("traits".into(), Value::Array(split_traits(s(d, "traits"))));
    c.insert("body".into(), json!(format_text(s(d, "text"))));
    c.insert("flavor".into(), json!(format_flavor_text(s(d, "flavor"))));
    c
}

/// 调查员背面（_convert_investigator_back）
pub fn investigator_back(d: &Obj) -> Obj {
    let mut c = Map::new();
    let mut name = s(d, "name").to_string();
    if truthy(d, "is_unique") {
        name = format!("🏅{name}");
    }
    c.insert("name".into(), json!(name));
    c.insert("subtitle".into(), json!(s(d, "subname")));
    c.insert("class".into(), faction_class(d));

    let mut back = Map::new();
    back.insert("other".into(), json!(format_text(s(d, "back_text"))));
    back.insert("story".into(), json!(format_text(s(d, "back_flavor"))));
    c.insert("card_back".into(), Value::Object(back));
    c
}

/// 职阶 = FACTION_MAP.get(faction_code)，缺失时 null（对等 .get 默认 None）
fn faction_class(d: &Obj) -> Value {
    d.get("faction_code")
        .and_then(Value::as_str)
        .and_then(faction_name)
        .map(|v| json!(v))
        .unwrap_or(Value::Null)
}
