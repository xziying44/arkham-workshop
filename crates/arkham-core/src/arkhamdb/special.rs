//! 底标信息注册与特殊卡处理（registered_base_mark_information /
//! _apply_special_card_handling 对等）。

use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

/// 注册底标信息：绘师、卡牌编号、遭遇组编号
pub fn register_base_mark(card: &mut Obj, d: &Obj, encounter_index: &Obj) {
    card.insert(
        "illustrator".into(),
        json!(d.get("illustrator").and_then(Value::as_str).unwrap_or("")),
    );
    // card_number = str(position)，缺省为 ""
    let card_number = match d.get("position") {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    card.insert("card_number".into(), json!(card_number));

    // 遭遇组编号取自外部索引，缺省为 ""
    let code = d.get("code").and_then(Value::as_str).unwrap_or("");
    let group = encounter_index
        .get(code)
        .and_then(Value::as_str)
        .unwrap_or("");
    card.insert("encounter_group_number".into(), json!(group));
}

/// 替换字段中的子串（仅当字段为字符串时生效）
fn replace_in(card: &mut Obj, key: &str, from: &str, to: &str) {
    if let Some(s) = card.get(key).and_then(Value::as_str) {
        let v = s.replace(from, to);
        card.insert(key.into(), json!(v));
    }
}

/// 特殊卡处理（_apply_special_card_handling）。玩家卡通常不命中任何分支；
/// 此处忠实复刻各 code 的字段改写，并对字段存在性做保护以避免越界。
pub fn apply_special(card: &mut Obj, d: &Obj, is_back: bool) {
    let code = d.get("code").and_then(Value::as_str).unwrap_or("").to_string();

    const BIG_ART_BACK: &[&str] = &[
        "01145", "02314", "04048", "04049", "04318", "03322a", "03323a", "03276b", "03279b",
        "05199", "05247", "05248",
    ];
    if BIG_ART_BACK.contains(&code.as_str()) && is_back {
        card.insert("type".into(), json!("场景卡-大画"));
        card.insert("footer_copyright".into(), json!(""));
        card.insert("footer_icon_font".into(), json!(""));
        card.insert("encounter_group_number".into(), json!(""));
        card.insert("illustrator".into(), json!(""));
        card.insert("card_number".into(), json!(""));
    }
    if code == "08681" && !is_back {
        card.insert("type".into(), json!("密谋卡-大画"));
        card.insert("footer_copyright".into(), json!(""));
        card.insert("footer_icon_font".into(), json!(""));
        card.insert("encounter_group_number".into(), json!(""));
        card.insert("illustrator".into(), json!(""));
        card.insert("card_number".into(), json!(""));
    }
    if ["04121", "04122", "04210", "04214"].contains(&code.as_str()) && !is_back {
        card.insert("threshold".into(), json!("-"));
    }
    if code == "04277" {
        card.insert("scenario_type".into(), json!(1));
        if let Some(Value::Object(sc)) = card.get_mut("scenario_card") {
            sc.insert("resource_name".into(), json!("当前深度"));
        }
    }

    // 序列号后缀替换（仅当字段存在）
    const SERIAL_AC: &[&str] = &[
        "04125a", "04126a", "04127", "04128a", "04129", "04130a", "04131", "04132", "03278",
        "03279a", "03280", "03282",
    ];
    if SERIAL_AC.contains(&code.as_str()) && card.contains_key("serial_number") {
        if is_back {
            replace_in(card, "serial_number", "b", "d");
        } else {
            replace_in(card, "serial_number", "a", "c");
        }
    }
    const SERIAL_EF: &[&str] = &[
        "04133a", "04134a", "04135", "04136", "04137a", "04138", "04139", "04140",
    ];
    if SERIAL_EF.contains(&code.as_str()) && card.contains_key("serial_number") {
        if is_back {
            replace_in(card, "serial_number", "b", "f");
        } else {
            replace_in(card, "serial_number", "a", "e");
        }
    }

    // 风味文本字体替换
    if code == "02292" {
        replace_in(
            card,
            "flavor",
            "这<i>【不可能】</i>在这儿！",
            r#"这<font name="江城斜宋体">不可能</font>在这儿！"#,
        );
    }
    if ["03062", "03318"].contains(&code.as_str()) && is_back {
        replace_in(
            card,
            "flavor",
            "现在【真正的】晚宴终于可以开始了",
            r#"现在<font name="江城斜宋体">真正的</font>晚宴终于可以开始了"#,
        );
    }

    // 密谋调查员数
    if ["03121", "03122", "03123"].contains(&code.as_str()) && !is_back {
        if let Some(t) = card.get("threshold").and_then(Value::as_str) {
            let v = format!("{t}<调查员>");
            card.insert("threshold".into(), json!(v));
        }
    }
    if ["03278", "03279a", "03279b", "03280", "03281"].contains(&code.as_str()) && !is_back {
        card.insert("mirror".into(), json!(true));
    }
    if ["03283", "03284"].contains(&code.as_str()) && is_back {
        if let Some(f) = card.get("flavor").and_then(Value::as_str) {
            let head = f.split("<hr>").next().unwrap_or("").to_string();
            card.insert("flavor".into(), json!(head));
        }
    }
    if ["03065", "03066", "03067", "03068", "03069"].contains(&code.as_str()) {
        card.insert("Notes".into(), json!(if is_back { "front" } else { "back" }));
    }
    if code == "04130a" {
        card.insert("threshold".into(), json!("-"));
    }
    if code == "08679" {
        if let Some(a) = card.get("attack").and_then(Value::as_str).map(str::to_string) {
            card.insert("attack".into(), json!(format!("{a}<调查员>")));
            // 复刻原实现：evade 基于已改写的 attack 再追加一次
            let a2 = card.get("attack").and_then(Value::as_str).unwrap_or("").to_string();
            card.insert("evade".into(), json!(format!("{a2}<调查员>")));
        }
    }
}
