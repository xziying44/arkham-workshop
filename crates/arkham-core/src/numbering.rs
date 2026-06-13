//! 卡牌自动编号（对等旧 bin/card_numbering.py）：
//! 分组（无遭遇组/各遭遇组）→ 组内排序（玩家卡职阶/等级 + 签名/Bonded 父子挂接，
//! 非玩家卡类型序）→ 遭遇组编号计算 → 卡牌序号分配 → 生成/应用方案。
//! 全程以 serde_json::Value 表示卡牌，保持 Python dict 取值与缺省语义。

use serde_json::{json, Value};
use std::collections::BTreeMap;

/// 卡牌类型排序优先级（其它类型 999）
fn card_type_order(t: &str) -> i64 {
    match t {
        "调查员" => 0,
        "支援卡" => 1,
        "事件卡" => 2,
        "技能卡" => 3,
        "冒险参考卡" => 4,
        "场景卡" => 5,
        "密谋卡" => 6,
        "地点卡" => 7,
        "敌人卡" => 8,
        "诡计卡" => 9,
        "故事卡" => 10,
        _ => 999,
    }
}

/// 玩家卡类型集合
fn is_player_card_type(t: &str) -> bool {
    matches!(
        t,
        "调查员"
            | "调查员背面"
            | "调查员小卡"
            | "支援卡"
            | "事件卡"
            | "技能卡"
            | "大画-支援卡"
            | "大画-事件卡"
            | "大画-技能卡"
            | "定制卡"
    )
}

/// 玩家卡职阶优先级（其它 999）
fn player_class_priority(c: &str) -> i64 {
    match c {
        "守护者" => 0,
        "探求者" => 1,
        "潜修者" => 2,
        "流浪者" => 3,
        "生存者" => 4,
        "多职阶" => 10,
        "中立" => 11,
        "弱点" => 12,
        _ => 999,
    }
}

/// 取字符串字段（缺省/非串 → ""）
fn s(card: &Value, key: &str) -> String {
    card.get(key).and_then(|v| v.as_str()).unwrap_or("").to_string()
}

/// 统一相对路径格式（反斜杠转斜杠、去首尾空白、剥离开头 ./）
fn normalize_card_path(path: &str) -> String {
    let mut n = path.replace('\\', "/").trim().to_string();
    while let Some(rest) = n.strip_prefix("./") {
        n = rest.to_string();
    }
    n
}

/// 大画卡类型归一为基础类型再排序
fn normalize_type_for_sort(t: &str) -> &str {
    t.strip_prefix("大画-").unwrap_or(t)
}

fn type_priority(t: &str) -> i64 {
    card_type_order(normalize_type_for_sort(t))
}

fn is_player_card(card: &Value) -> bool {
    is_player_card_type(&s(card, "type"))
}

/// 排序用等级：bool→999；整数 ≥0 取值否则 999；字符串可解析 ≥0 取值否则 999；其它 999
fn level_for_sort(card: &Value) -> i64 {
    match card.get("level") {
        Some(Value::Bool(_)) => 999,
        Some(Value::Number(n)) => n.as_i64().filter(|&v| v >= 0).unwrap_or(999),
        Some(Value::String(st)) => st.parse::<i64>().ok().filter(|&v| v >= 0).unwrap_or(999),
        _ => 999,
    }
}

/// 卡牌数量（缺省 1）
fn quantity(card: &Value) -> i64 {
    card.get("quantity").and_then(|v| v.as_i64()).unwrap_or(1)
}

/// 提取可建立关联的稳定标识（去重，保序）：filename → tts_config.script_id → id → code
fn reference_values(card: &Value) -> Vec<String> {
    let mut values = vec![];
    let filename = normalize_card_path(&s(card, "filename"));
    if !filename.is_empty() {
        values.push(filename);
    }
    if let Some(sid) = card
        .get("tts_config")
        .and_then(|t| t.get("script_id"))
        .and_then(|v| v.as_str())
        .filter(|v| !v.is_empty())
    {
        values.push(sid.to_string());
    }
    for key in ["id", "code"] {
        if let Some(v) = card.get(key).and_then(|v| v.as_str()).filter(|v| !v.is_empty()) {
            values.push(v.to_string());
        }
    }
    let mut seen = std::collections::HashSet::new();
    values.into_iter().filter(|v| seen.insert(v.clone())).collect()
}

/// 稳定标识 → 文件名映射（原值与归一化值都登记）
fn build_reference_map(cards: &[Value]) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for card in cards {
        let filename = normalize_card_path(&s(card, "filename"));
        if filename.is_empty() {
            continue;
        }
        for value in reference_values(card) {
            map.insert(value.clone(), filename.clone());
            let nv = normalize_card_path(&value);
            if !nv.is_empty() {
                map.insert(nv, filename.clone());
            }
        }
    }
    map
}

fn resolve_related(reference: &str, map: &BTreeMap<String, String>) -> String {
    if reference.is_empty() {
        return String::new();
    }
    let nr = normalize_card_path(reference);
    if let Some(f) = map.get(&nr) {
        return f.clone();
    }
    map.get(reference).cloned().unwrap_or_default()
}

/// 父子关系：返回 (父映射, 关系类型映射 signature|bonded, 子序号映射)
type Relations = (
    BTreeMap<String, String>,
    BTreeMap<String, String>,
    BTreeMap<String, i64>,
);

fn build_relations(cards: &[Value]) -> Relations {
    let reference_map = build_reference_map(cards);
    let mut parent: BTreeMap<String, String> = BTreeMap::new();
    let mut relation: BTreeMap<String, String> = BTreeMap::new();
    let mut order: BTreeMap<String, i64> = BTreeMap::new();

    // 签名卡：调查员 tts_config.signatures 列表
    for card in cards {
        let filename = normalize_card_path(&s(card, "filename"));
        if filename.is_empty() || s(card, "type") != "调查员" {
            continue;
        }
        let Some(signatures) = card
            .get("tts_config")
            .and_then(|t| t.get("signatures"))
            .and_then(|v| v.as_array())
        else {
            continue;
        };
        for (index, item) in signatures.iter().enumerate() {
            if !item.is_object() {
                continue;
            }
            let child = resolve_related(&s(item, "path"), &reference_map);
            if child.is_empty() || child == filename {
                continue;
            }
            parent.insert(child.clone(), filename.clone());
            relation.insert(child.clone(), "signature".into());
            order.insert(child, index as i64);
        }
    }

    // Bonded 卡：尚无父的卡按 bonded 键解析
    const BONDED_KEYS: [&str; 4] =
        ["bonded_to", "bonded_parent", "bonded_parent_id", "bonded_parent_path"];
    for card in cards {
        let child = normalize_card_path(&s(card, "filename"));
        if child.is_empty() || parent.contains_key(&child) {
            continue;
        }
        for key in BONDED_KEYS {
            let parent_filename = resolve_related(&s(card, key), &reference_map);
            if !parent_filename.is_empty() && parent_filename != child {
                parent.insert(child.clone(), parent_filename);
                relation.insert(child.clone(), "bonded".into());
                order.insert(child, 0);
                break;
            }
        }
    }
    (parent, relation, order)
}

/// 保序收集卡牌的 (归一化文件名, 卡) 列表（剔除空文件名）
fn cards_by_filename(cards: &[Value]) -> Vec<(String, Value)> {
    cards
        .iter()
        .filter_map(|c| {
            let f = normalize_card_path(&s(c, "filename"));
            (!f.is_empty()).then(|| (f, c.clone()))
        })
        .collect()
}

/// 非玩家卡排序：类型序 → name → filename
fn sort_non_player(cards: &[Value]) -> Vec<Value> {
    let mut v = cards.to_vec();
    v.sort_by(|a, b| {
        (type_priority(&s(a, "type")), s(a, "name"), normalize_card_path(&s(a, "filename"))).cmp(
            &(type_priority(&s(b, "type")), s(b, "name"), normalize_card_path(&s(b, "filename"))),
        )
    });
    v
}

/// 玩家卡排序：根卡按职阶/调查员优先/等级/类型/name/filename；签名卡与 Bonded 卡递归挂父卡后
fn sort_player(cards: &[Value]) -> Vec<Value> {
    if cards.is_empty() {
        return vec![];
    }
    let by_file = cards_by_filename(cards);
    let lookup: BTreeMap<&str, &Value> = by_file.iter().map(|(f, c)| (f.as_str(), c)).collect();
    let (parent, relation, order) = build_relations(cards);

    // 父 → 直接子列表
    let mut children: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (child, par) in &parent {
        if lookup.contains_key(par.as_str()) && lookup.contains_key(child.as_str()) {
            children.entry(par.clone()).or_default().push(child.clone());
        }
    }

    let root_key = |filename: &str| -> (i64, i64, i64, i64, String, String) {
        let card = lookup[filename];
        (
            player_class_priority(&s(card, "class")),
            if s(card, "type") == "调查员" { 0 } else { 1 },
            level_for_sort(card),
            type_priority(&s(card, "type")),
            s(card, "name"),
            filename.to_string(),
        )
    };
    // 子排序键：signature 关系一组（0），bonded 一组（1），内部规则不同
    let child_key = |filename: &str| -> (i64, i64, i64, i64, String, String) {
        let card = lookup[filename];
        if relation.get(filename).map(String::as_str) == Some("signature") {
            (
                0,
                type_priority(&s(card, "type")),
                level_for_sort(card),
                order.get(filename).copied().unwrap_or(999),
                s(card, "name"),
                filename.to_string(),
            )
        } else {
            (
                1,
                level_for_sort(card),
                type_priority(&s(card, "type")),
                999,
                s(card, "name"),
                filename.to_string(),
            )
        }
    };

    // 递归展开子树
    fn expand(
        parent_filename: &str,
        children: &BTreeMap<String, Vec<String>>,
        child_key: &dyn Fn(&str) -> (i64, i64, i64, i64, String, String),
        out: &mut Vec<String>,
    ) {
        let mut direct = children.get(parent_filename).cloned().unwrap_or_default();
        direct.sort_by(|a, b| child_key(a).cmp(&child_key(b)));
        for child in direct {
            out.push(child.clone());
            expand(&child, children, child_key, out);
        }
    }

    // 根卡 = 无父的卡（保序后按 root_key 排）
    let mut roots: Vec<String> =
        by_file.iter().map(|(f, _)| f.clone()).filter(|f| !parent.contains_key(f)).collect();
    roots.sort_by(|a, b| root_key(a).cmp(&root_key(b)));

    let mut result = vec![];
    for root in roots {
        result.push(lookup[root.as_str()].clone());
        let mut sub = vec![];
        expand(&root, &children, &child_key, &mut sub);
        for child in sub {
            result.push(lookup[child.as_str()].clone());
        }
    }
    result
}

/// 组内排序：含被玩家父卡挂接的子卡归入玩家卡侧；玩家卡排序 + 非玩家卡排序拼接
fn sort_in_group(cards: &[Value]) -> Vec<Value> {
    let by_file = cards_by_filename(cards);
    let lookup: BTreeMap<&str, &Value> = by_file.iter().map(|(f, c)| (f.as_str(), c)).collect();
    let (parent, _, _) = build_relations(cards);
    let attached: std::collections::HashSet<String> = parent
        .iter()
        .filter(|(_, par)| lookup.get(par.as_str()).is_some_and(|c| is_player_card(c)))
        .map(|(child, _)| child.clone())
        .collect();

    let mut players = vec![];
    let mut non_players = vec![];
    for card in cards {
        let f = normalize_card_path(&s(card, "filename"));
        if is_player_card(card) || attached.contains(&f) {
            players.push(card.clone());
        } else {
            non_players.push(card.clone());
        }
    }
    if players.is_empty() {
        return sort_non_player(&non_players);
    }
    let mut result = sort_player(&players);
    result.extend(sort_non_player(&non_players));
    result
}

/// 按遭遇组分组（保留特殊键 _no_encounter；未匹配遭遇组的卡归入无遭遇组）
fn group_by_encounter(cards: &[Value], encounter_sets: &[Value]) -> (Vec<Value>, BTreeMap<String, Vec<Value>>) {
    let mut groups: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut no_encounter = vec![];
    let names: std::collections::HashSet<String> =
        encounter_sets.iter().map(|e| s(e, "name")).collect();
    for set in encounter_sets {
        groups.entry(s(set, "name")).or_default();
    }
    for card in cards {
        let eg = s(card, "encounter_group");
        if eg.is_empty() || !names.contains(&eg) {
            no_encounter.push(card.clone());
        } else {
            groups.entry(eg).or_default().push(card.clone());
        }
    }
    (no_encounter, groups)
}

/// 遭遇组按 order 升序（缺省 0，稳定排序）
fn sort_encounter_sets(encounter_sets: &[Value]) -> Vec<Value> {
    let mut v = encounter_sets.to_vec();
    v.sort_by_key(|e| e.get("order").and_then(|o| o.as_i64()).unwrap_or(0));
    v
}

/// 为一个遭遇组内卡牌计算 encounter_group_number（n/总 或 起-止/总）
fn calc_encounter_numbers(cards: &[Value]) -> Vec<Value> {
    let total: i64 = cards.iter().map(quantity).sum();
    let mut pos = 0;
    let mut result = vec![];
    for card in cards {
        let q = quantity(card);
        let mut copy = card.clone();
        let num = if q == 1 {
            format!("{}/{}", pos + 1, total)
        } else {
            format!("{}-{}/{}", pos + 1, pos + q, total)
        };
        copy["encounter_group_number"] = json!(num);
        pos += q;
        result.push(copy);
    }
    result
}

/// 生成编号方案（对等 generate_numbering_plan）。
/// 剔除「调查员小卡」；无遭遇组卡按 position 在前/后合并；分配连续 card_number。
pub fn generate_numbering_plan(
    cards_data: &[Value],
    encounter_sets: &[Value],
    no_encounter_position: &str,
    start_number: i64,
    footer_copyright: &str,
    footer_icon_path: &str,
) -> Vec<Value> {
    let cards: Vec<Value> =
        cards_data.iter().filter(|c| s(c, "type") != "调查员小卡").cloned().collect();

    let (no_encounter_raw, mut grouped) = group_by_encounter(&cards, encounter_sets);
    let no_encounter = sort_in_group(&no_encounter_raw);
    for v in grouped.values_mut() {
        *v = sort_in_group(v);
    }

    // 遭遇组卡按排序后的遭遇组顺序，逐组算遭遇组编号
    let mut encounter_cards = vec![];
    for set in sort_encounter_sets(encounter_sets) {
        let name = s(&set, "name");
        if let Some(g) = grouped.get(&name) {
            if !g.is_empty() {
                encounter_cards.extend(calc_encounter_numbers(g));
            }
        }
    }

    let all_sorted = if no_encounter_position == "before" {
        [no_encounter, encounter_cards].concat()
    } else {
        [encounter_cards, no_encounter].concat()
    };

    // 分配序号并裁剪为方案字段
    let mut result = vec![];
    let mut number = start_number;
    for card in all_sorted {
        let mut item = json!({
            "filename": s(&card, "filename"),
            "name": s(&card, "name"),
            "type": s(&card, "type"),
            "class": s(&card, "class"),
            "encounter_group": s(&card, "encounter_group"),
            "encounter_group_number": s(&card, "encounter_group_number"),
            "card_number": number.to_string(),
            "quantity": quantity(&card),
        });
        if !footer_copyright.is_empty() {
            item["footer_copyright"] = json!(footer_copyright);
        }
        if !footer_icon_path.is_empty() {
            item["footer_icon_path"] = json!(footer_icon_path);
        }
        result.push(item);
        number += 1;
    }
    result
}

/// 应用编号方案到卡牌数据（对等 apply_numbering_plan，纯函数版）：
/// 按 filename 匹配，写回 encounter_group_number/card_number 及可选 footer 字段
pub fn apply_numbering_plan(cards_data: &[Value], numbering_plan: &[Value]) -> Vec<Value> {
    let plan_map: BTreeMap<String, &Value> =
        numbering_plan.iter().map(|p| (s(p, "filename"), p)).collect();
    let mut result = vec![];
    for card in cards_data {
        let mut copy = card.clone();
        if let Some(plan) = plan_map.get(&s(card, "filename")) {
            copy["encounter_group_number"] = json!(s(plan, "encounter_group_number"));
            copy["card_number"] = json!(s(plan, "card_number"));
            if let Some(fc) = plan.get("footer_copyright") {
                copy["footer_copyright"] = fc.clone();
            }
            if let Some(fi) = plan.get("footer_icon_path") {
                copy["footer_icon_path"] = fi.clone();
            }
        }
        result.push(copy);
    }
    result
}
