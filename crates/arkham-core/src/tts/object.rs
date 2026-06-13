//! TTS 物品（卡牌对象）导出（bin/tts_card_converter.py 单卡组装对等）。
//!
//! 把一张 .card 数据组装为 Tabletop Simulator 的卡牌对象 JSON：标签、Transform、
//! GMNotes/LuaScript（v2 走脚本生成器，旧数据读 tts_script 并对地点卡合并 GMNotes）、
//! CustomDeck 条目。GUID 与 Transform 抖动属随机量，由调用方注入以便确定性测试。

use super::{TtsGenerator, TtsScripts};
use serde_json::{json, Map, Value};

/// CustomDeck / CardID 等图集定位参数
pub struct TtsObjectParams<'a> {
    pub card_id: i64,
    pub custom_deck_id: &'a str,
    pub face_url: &'a str,
    pub back_url: &'a str,
    pub num_width: i64,
    pub num_height: i64,
    pub unique_back: bool,
}

/// 按卡型/职阶取 TTS 标签（get_card_tags）
fn card_tags(card_type: &str, card_class: &str) -> Vec<Value> {
    if card_class == "弱点" {
        return vec![json!("PlayerCard")];
    }
    let tags: &[&str] = match card_type {
        "调查员" => &["Investigator", "PlayerCard"],
        "调查员小卡" => &["PlayerCard"],
        "调查员背面" => &["Investigator", "PlayerCard"],
        "定制卡" => &["PlayerCard"],
        "技能卡" => &["PlayerCard"],
        "事件卡" => &["PlayerCard"],
        "支援卡" => &["Asset", "PlayerCard"],
        "敌人卡" => &["ScenarioCard"],
        "诡计卡" => &["ScenarioCard"],
        "地点卡" => &["Location", "ScenarioCard"],
        "密谋卡" => &["ScenarioCard"],
        "密谋卡-大画" => &["ScenarioCard"],
        "场景卡" => &["ScenarioCard"],
        "场景卡-大画" => &["ScenarioCard"],
        "故事卡" => &["ScenarioCard"],
        "冒险参考卡" => &["ScenarioCard"],
        _ => &["PlayerCard"],
    };
    tags.iter().map(|t| json!(t)).collect()
}

/// 创建 CustomDeck 条目（create_custom_deck_entry）
fn custom_deck_entry(p: &TtsObjectParams) -> Value {
    json!({
        "FaceURL": p.face_url,
        "BackURL": p.back_url,
        "NumWidth": p.num_width,
        "NumHeight": p.num_height,
        "BackIsHidden": true,
        "UniqueBack": p.unique_back,
        "Type": 0,
    })
}

/// 地点卡 GMNotes 合并处理（process_location_gm_notes）。
/// 非地点卡时仅做“解析→按 Python 默认分隔符重新序列化”的等价往返。
fn process_location_gm_notes(gm_notes: &str, front_type: &str, back_card: Option<&Value>) -> String {
    if gm_notes.is_empty() {
        // 对应 front_gm_data == {} → 返回 ""
        return String::new();
    }
    let mut front: Map<String, Value> = match serde_json::from_str(gm_notes) {
        Ok(Value::Object(m)) => m,
        Ok(_) => return gm_notes.to_string(),
        Err(_) => return gm_notes.to_string(),
    };

    if front_type == "地点卡" && front.get("type").and_then(Value::as_str) == Some("Location") {
        if let Some(v) = front.remove("location") {
            front.insert("locationFront".into(), v);
        }
    }

    if let Some(back) = back_card {
        let back_type = back.get("type").and_then(Value::as_str).unwrap_or("");
        let back_gm = back
            .get("tts_script")
            .and_then(|s| s.get("GMNotes"))
            .and_then(Value::as_str)
            .unwrap_or("");
        if !back_gm.is_empty() {
            if let Ok(Value::Object(back_data)) = serde_json::from_str::<Value>(back_gm).map(|v| v) {
                if back_type == "地点卡"
                    && back_data.get("type").and_then(Value::as_str) == Some("Location")
                {
                    if let Some(loc) = back_data.get("location") {
                        front.insert("locationBack".into(), loc.clone());
                    }
                }
            }
        }
    }

    if front.is_empty() {
        String::new()
    } else {
        py_dumps(&Value::Object(front))
    }
}

/// 从 card 数据组装卡牌对象（create_card_object_from_data）
pub fn build_card_object(
    generator: &TtsGenerator,
    card_data: &Value,
    back_card: Option<&Value>,
    params: &TtsObjectParams,
    guid: &str,
    transform: Value,
) -> Value {
    let card_type = card_data.get("type").and_then(Value::as_str).unwrap_or("");
    let card_class = card_data.get("class").and_then(Value::as_str).unwrap_or("");
    let tags = card_tags(card_type, card_class);

    let (gm_notes, lua_script) = resolve_scripts(generator, card_data, back_card, card_type);
    let is_investigator = matches!(card_type, "调查员" | "Investigator");

    assemble_object(
        guid,
        transform,
        card_data.get("name").and_then(Value::as_str).unwrap_or(""),
        card_data.get("subtitle").and_then(Value::as_str).unwrap_or(""),
        &gm_notes,
        &lua_script,
        tags,
        is_investigator,
        params,
    )
}

/// 从图片路径组装卡牌对象（create_card_object_from_image）：无脚本、默认标签
pub fn build_image_object(
    image_name: &str,
    params: &TtsObjectParams,
    guid: &str,
    transform: Value,
) -> Value {
    assemble_object(
        guid,
        transform,
        image_name,
        "",
        "",
        "",
        vec![json!("PlayerCard")],
        false,
        params,
    )
}

/// 解析脚本：v2 走生成器，旧数据读 tts_script 并对地点卡合并 GMNotes
fn resolve_scripts(
    generator: &TtsGenerator,
    card_data: &Value,
    back_card: Option<&Value>,
    card_type: &str,
) -> (String, String) {
    let is_v2 = card_data
        .get("tts_config")
        .and_then(|c| c.get("version"))
        .map(|v| match v {
            Value::String(s) => s.to_lowercase() == "v2",
            _ => false,
        })
        .unwrap_or(false);

    if is_v2 {
        let mut combined = card_data.clone();
        if let (Some(obj), Some(back)) = (combined.as_object_mut(), back_card) {
            obj.insert("back".into(), back.clone());
        }
        let TtsScripts {
            gmnotes,
            lua_script,
        } = generator.generate(&combined);
        return (gmnotes, lua_script);
    }

    let script = |c: &Value, key: &str| -> String {
        c.get("tts_script")
            .and_then(|s| s.get(key))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    };
    let mut gm = script(card_data, "GMNotes");
    let mut lua = script(card_data, "LuaScript");
    if let Some(back) = back_card {
        if gm.is_empty() {
            gm = script(back, "GMNotes");
        }
        if lua.is_empty() {
            lua = script(back, "LuaScript");
        }
    }
    let gm = process_location_gm_notes(&gm, card_type, back_card);
    (gm, lua)
}

/// 组装固定结构（两种入口共用骨架）
#[allow(clippy::too_many_arguments)]
fn assemble_object(
    guid: &str,
    transform: Value,
    nickname: &str,
    description: &str,
    gm_notes: &str,
    lua_script: &str,
    tags: Vec<Value>,
    is_investigator: bool,
    params: &TtsObjectParams,
) -> Value {
    let mut o = Map::new();
    o.insert("GUID".into(), json!(guid));
    o.insert("Name".into(), json!("Card"));
    o.insert("Transform".into(), transform);
    o.insert("Nickname".into(), json!(nickname));
    o.insert("Description".into(), json!(description));
    o.insert("GMNotes".into(), json!(gm_notes));
    o.insert("AltLookAngle".into(), json!({"x": 0.0, "y": 0.0, "z": 0.0}));
    o.insert(
        "ColorDiffuse".into(),
        json!({"r": 0.713235259, "g": 0.713235259, "b": 0.713235259}),
    );
    o.insert("Tags".into(), Value::Array(tags));
    o.insert("LayoutGroupSortIndex".into(), json!(0));
    o.insert("Value".into(), json!(0));
    o.insert("Locked".into(), json!(false));
    o.insert("Grid".into(), json!(true));
    o.insert("Snap".into(), json!(true));
    o.insert("IgnoreFoW".into(), json!(false));
    o.insert("MeasureMovement".into(), json!(false));
    o.insert("DragSelectable".into(), json!(true));
    o.insert("Autoraise".into(), json!(true));
    o.insert("Sticky".into(), json!(true));
    o.insert("Tooltip".into(), json!(true));
    o.insert("GridProjection".into(), json!(false));
    o.insert("HideWhenFaceDown".into(), json!(!is_investigator));
    o.insert("Hands".into(), json!(true));
    o.insert("CardID".into(), json!(params.card_id));
    o.insert("SidewaysCard".into(), json!(is_investigator));
    let mut deck = Map::new();
    deck.insert(params.custom_deck_id.to_string(), custom_deck_entry(params));
    o.insert("CustomDeck".into(), Value::Object(deck));
    o.insert("LuaScript".into(), json!(lua_script));
    o.insert("LuaScriptState".into(), json!(""));
    o.insert("XmlUI".into(), json!(""));
    Value::Object(o)
}

/// 等价 Python `json.dumps(obj, ensure_ascii=False)`：默认分隔符 ", " 与 ": "
fn py_dumps(value: &Value) -> String {
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, SpacedFormatter);
    use serde::Serialize;
    value.serialize(&mut ser).expect("GMNotes 序列化失败");
    String::from_utf8(buf).expect("GMNotes UTF-8 失败")
}

/// 带空格分隔符的 JSON 格式器，对齐 Python json.dumps 默认 separators
struct SpacedFormatter;
impl serde_json::ser::Formatter for SpacedFormatter {
    fn begin_array_value<W: ?Sized + std::io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }
    fn begin_object_key<W: ?Sized + std::io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> std::io::Result<()> {
        if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }
    fn begin_object_value<W: ?Sized + std::io::Write>(&mut self, w: &mut W) -> std::io::Result<()> {
        w.write_all(b": ")
    }
}
