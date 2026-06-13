//! GMNotes 构建（对等 tts_script_generator.generate_gmnotes）：
//! 统一 base_data（id/type/traits/class/数值/起始标志/uses）后按卡型分支补字段，
//! 最终 json.dumps(ensure_ascii=False, indent=2)。键插入序须与 Python 逐字一致。

use super::{
    join_traits, map_class, map_icon, map_type, parse_modifier, parse_threshold, str_field, TtsGenerator,
};
use serde_json::{json, Map, Value};

/// 冒险参考卡 token 键（中文字段名 → TTS 标签）
const SCENARIO_TOKEN_KEYS: &[(&str, &str)] =
    &[("Skull", "skull"), ("Cultist", "cultist"), ("Tablet", "tablet"), ("Elder Thing", "elder_thing")];

/// 构建冒险参考卡某一面的 tokens（仅 scenario_type ∈ {0,1} 生成；对等 _build_scenario_tokens）
pub(crate) fn build_scenario_tokens(side: &Value) -> Map<String, Value> {
    let mut tokens = Map::new();
    let st = side.get("scenario_type").map(int_or_zero).unwrap_or(0);
    if st != 0 && st != 1 {
        return tokens;
    }
    let sc = side.get("scenario_card").filter(|v| v.is_object());
    let get_value = |flat_key: &str, nested_key: &str| -> Option<String> {
        if let Some(v) = side.get(flat_key).and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            return Some(v.to_string());
        }
        if let Some(sc) = sc {
            if let Some(nv) = sc.get(nested_key).and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
                return Some(nv.to_string());
            }
        }
        None
    };
    for (label, nk) in SCENARIO_TOKEN_KEYS {
        let flat = format!("scenario_card.{nk}");
        if let Some(txt) = get_value(&flat, nk) {
            let mut entry = Map::new();
            entry.insert("description".into(), json!(txt));
            entry.insert("modifier".into(), json!(parse_modifier(&txt)));
            tokens.insert((*label).into(), Value::Object(entry));
        }
    }
    tokens
}

/// Python int(x) 容错版：数字取整，字符串可解析则解析，否则 0
fn int_or_zero(v: &Value) -> i64 {
    match v {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)).unwrap_or(0),
        Value::String(s) => s.trim().parse().ok().or_else(|| s.trim().parse::<f64>().ok().map(|f| f as i64)).unwrap_or(0),
        _ => 0,
    }
}

/// icons/connections 配置 → (icons_str, conns_str)（对等 _cfg_icons_and_conns）
fn cfg_icons_and_conns(cfg: Option<&Value>) -> (Option<String>, Option<String>) {
    let Some(cfg) = cfg else { return (None, None) };
    let map_list = |v: &Value| -> Option<String> {
        if let Some(arr) = v.as_array() {
            if arr.is_empty() {
                return None;
            }
            let mapped: Vec<String> = arr
                .iter()
                .filter_map(|x| x.as_str())
                .map(map_icon)
                .filter(|s| !s.is_empty())
                .collect();
            if mapped.is_empty() {
                None
            } else {
                Some(mapped.join("|"))
            }
        } else if let Some(s) = v.as_str().filter(|s| !s.is_empty()) {
            Some(map_icon(s))
        } else {
            None
        }
    };
    let icons = cfg.get("icons").and_then(|v| map_list(v));
    let conns = cfg.get("connections").and_then(|v| map_list(v));
    (icons, conns)
}

impl TtsGenerator<'_> {
    /// 构建 base_data（各卡型公共字段，键序严格对等旧实现）
    fn build_base_data(&self, card: &Value, script_id: &str, mapped_type: &str) -> Map<String, Value> {
        let mut base = Map::new();
        base.insert("id".into(), json!(script_id));
        base.insert("type".into(), json!(mapped_type));

        if let Some(traits) = join_traits(card.get("traits").unwrap_or(&Value::Null)) {
            base.insert("traits".into(), json!(traits));
        }
        let mapped_class = map_class(&str_field(card, "class"));
        if let Some(cls) = mapped_class {
            base.insert("class".into(), json!(cls));
        }
        // 三类遭遇卡固定 class = Mythos（已存在则原位更新，否则追加）
        if matches!(mapped_type, "Act" | "Agenda" | "ScenarioReference") {
            base.insert("class".into(), json!("Mythos"));
        }

        for key in ["level", "cost", "victory"] {
            match card.get(key) {
                Some(v) if !v.is_null() => {
                    // level/cost 为负则跳过
                    if matches!(key, "level" | "cost") && v.as_f64().is_some_and(|n| n < 0.0) {
                        continue;
                    }
                    base.insert(key.into(), v.clone());
                }
                _ => {}
            }
        }

        let game_start = card.get("tts_config").and_then(|c| c.get("gameStart")).cloned().unwrap_or(Value::Null);
        if game_start.get("startsInPlay").and_then(|v| v.as_bool()).unwrap_or(false) {
            base.insert("startsInPlay".into(), json!(true));
        }
        if game_start.get("startsInHand").and_then(|v| v.as_bool()).unwrap_or(false) {
            base.insert("startsInHand".into(), json!(true));
        }

        if mapped_type != "Location" {
            let tts_config = card.get("tts_config").cloned().unwrap_or(Value::Null);
            let uses = self.compose_uses(card, &tts_config, false, None);
            if !uses.is_empty() {
                base.insert("uses".into(), json!(uses));
            }
        }
        base
    }

    pub(crate) fn generate_gmnotes(&self, card: &Value) -> String {
        let card_type = str_field(card, "type");
        let card_type = card_type.trim();
        let tts_config = card.get("tts_config").cloned().unwrap_or(Value::Null);
        let script_id = self.ensure_script_id(card);
        let mapped_type = map_type(card_type);
        let base = self.build_base_data(card, &script_id, mapped_type);

        let gm: Map<String, Value> = match mapped_type {
            "Investigator" => self.gm_investigator(&tts_config, base),
            "Asset" | "Event" => gm_asset_event(card, base),
            "Location" => self.gm_location(card, &tts_config, &script_id, base),
            "Act" => gm_threshold(card, base, "Act", "clueThreshold", "clueThresholdPerInvestigator"),
            "Agenda" => gm_threshold(card, base, "Agenda", "doomThreshold", "doomThresholdPerInvestigator"),
            "ScenarioReference" => gm_scenario_reference(card, base),
            _ => base,
        };

        serde_json::to_string_pretty(&Value::Object(gm)).unwrap_or_else(|_| "// JSON generation failed".into())
    }

    fn gm_investigator(&self, tts_config: &Value, base: Map<String, Value>) -> Map<String, Value> {
        let inv = tts_config.get("investigator").cloned().unwrap_or(Value::Null);
        let icon = |key: &str, default: i64| inv.get(key).and_then(|v| v.as_i64()).unwrap_or(default);
        let mut gm = base;
        gm.insert("type".into(), json!("Investigator"));
        gm.insert("willpowerIcons".into(), json!(icon("willpowerIcons", 3)));
        gm.insert("intellectIcons".into(), json!(icon("intellectIcons", 3)));
        gm.insert("combatIcons".into(), json!(icon("combatIcons", 2)));
        gm.insert("agilityIcons".into(), json!(icon("agilityIcons", 2)));
        let extra = inv.get("extraToken").and_then(|v| v.as_array());
        let extra_str = match extra {
            Some(arr) if !arr.is_empty() => {
                arr.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("|")
            }
            _ => "None".into(),
        };
        gm.insert("extraToken".into(), json!(extra_str));

        // 签名卡：path 形式解析卡文件取 id，否则 id 形式聚合
        let sig_entries = tts_config.get("signatures").and_then(|v| v.as_array());
        let sigs = match sig_entries {
            Some(arr) if !arr.is_empty() => {
                if arr[0].get("path").is_some() {
                    self.aggregate_signatures_from_paths(arr)
                } else {
                    self.aggregate_signatures_by_id(arr)
                }
            }
            _ => vec![],
        };
        if !sigs.is_empty() {
            gm.insert("signatures".into(), json!(sigs));
        }
        gm
    }

    fn gm_location(&self, card: &Value, tts_config: &Value, script_id: &str, base: Map<String, Value>) -> Map<String, Value> {
        let cfg_location = tts_config.get("location").filter(|v| v.is_object());
        let cfg_location_front = tts_config.get("locationFront").filter(|v| v.is_object());
        let cfg_location_back = tts_config.get("locationBack").filter(|v| v.is_object());

        let make_location = |side: &Value, cfg: Option<&Value>| -> Value {
            let (cfg_icons, cfg_conns) = cfg_icons_and_conns(cfg);
            // icons 优先级：本面 cfg → legacy location cfg → 卡面 location_icon → "Diamond"
            let icons = cfg_icons
                .or_else(|| cfg_icons_and_conns(cfg_location).0)
                .or_else(|| {
                    side.get("location_icon")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(map_icon)
                })
                .unwrap_or_else(|| "Diamond".into());
            let connections = cfg_conns.or_else(|| cfg_icons_and_conns(cfg_location).1).unwrap_or_else(|| {
                side.get("location_link")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|x| x.as_str()).map(map_icon).collect::<Vec<_>>().join("|"))
                    .unwrap_or_default()
            });
            let mut loc = Map::new();
            loc.insert("icons".into(), json!(icons));
            loc.insert("connections".into(), json!(connections));
            if let Some(v) = card_side_victory(side) {
                loc.insert("victory".into(), v);
            }
            let uses = self.compose_uses(card, tts_config, true, Some(side));
            if !uses.is_empty() {
                loc.insert("uses".into(), json!(uses));
            }
            Value::Object(loc)
        };

        let front = card;
        let back = card.get("back").filter(|v| v.is_object());
        let front_is_loc = front.get("type").and_then(|v| v.as_str()) == Some("地点卡");
        let back_is_loc = back.is_some_and(|b| b.get("type").and_then(|v| v.as_str()) == Some("地点卡"));

        if !front_is_loc && !back_is_loc {
            // 单面回退：base + location
            let mut gm = base;
            gm.insert("location".into(), make_location(front, cfg_location_front.or(cfg_location)));
            return gm;
        }

        let mut gm = Map::new();
        gm.insert("id".into(), json!(script_id));
        gm.insert("type".into(), json!("Location"));
        gm.insert("traits".into(), json!(join_traits(front.get("traits").unwrap_or(&Value::Null)).unwrap_or_default()));
        if front_is_loc {
            gm.insert("locationFront".into(), make_location(front, cfg_location_front));
        }
        if back_is_loc {
            gm.insert("locationBack".into(), make_location(back.unwrap(), cfg_location_back));
        }
        gm
    }
}

/// 取某一面的 victory（非空才返回）
fn card_side_victory(side: &Value) -> Option<Value> {
    side.get("victory").filter(|v| !v.is_null()).cloned()
}

/// Asset/Event：base + 透传 slot/各属性图标（对等分支）
fn gm_asset_event(card: &Value, base: Map<String, Value>) -> Map<String, Value> {
    let mut gm = base;
    for k in ["slot", "willpowerIcons", "intellectIcons", "combatIcons", "agilityIcons"] {
        if let Some(v) = card.get(k).filter(|v| !v.is_null()) {
            gm.insert(k.into(), v.clone());
        }
    }
    gm
}

/// Act/Agenda：base + type + 阈值字段（per-investigator 走专用键）
fn gm_threshold(card: &Value, base: Map<String, Value>, type_name: &str, key: &str, per_key: &str) -> Map<String, Value> {
    let mut gm = base;
    gm.insert("type".into(), json!(type_name));
    if let Some((value, per)) = parse_threshold(card.get("threshold").unwrap_or(&Value::Null)) {
        gm.insert(if per { per_key } else { key }.into(), json!(value));
    }
    gm
}

/// 冒险参考卡：base + type + front/back tokens
fn gm_scenario_reference(card: &Value, base: Map<String, Value>) -> Map<String, Value> {
    let mut gm = base;
    gm.insert("type".into(), json!("ScenarioReference"));
    let mut tokens_obj = Map::new();
    let front_tokens = build_scenario_tokens(card);
    if !front_tokens.is_empty() {
        tokens_obj.insert("front".into(), Value::Object(front_tokens));
    }
    if let Some(back) = card.get("back").filter(|v| v.is_object()) {
        if back.get("type").and_then(|v| v.as_str()) == Some("冒险参考卡") {
            let back_tokens = build_scenario_tokens(back);
            if !back_tokens.is_empty() {
                tokens_obj.insert("back".into(), Value::Object(back_tokens));
            }
        }
    }
    if !tokens_obj.is_empty() {
        gm.insert("tokens".into(), Value::Object(tokens_obj));
    }
    gm
}
