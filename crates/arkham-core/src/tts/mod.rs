//! TTS 脚本生成（对等旧 bin/tts_script_generator.py）：
//! 为卡牌生成 GMNotes（统一 JSON 元数据）与 LuaScript（调查员阶段按钮/封印/升级表）。
//! v2 走 tts_config 配置生成；非 v2 直接回传 card_data.tts_script 旧字段。
//!
//! 拆分：mod=映射与 script_id 与入口，gmnotes=GMNotes 构建，lua=LuaScript 模板替换。

mod gmnotes;
mod lua;
pub mod object;

use crate::workspace::Workspace;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// TTS 脚本生成器：templates_dir 提供 Lua 模板，workspace 用于解析签名/绑定卡相对路径
pub struct TtsGenerator<'a> {
    templates_dir: PathBuf,
    workspace: Option<&'a Workspace>,
}

/// 生成结果（GMNotes + LuaScript）
#[derive(Debug, Clone, serde::Serialize, PartialEq)]
pub struct TtsScripts {
    #[serde(rename = "GMNotes")]
    pub gmnotes: String,
    #[serde(rename = "LuaScript")]
    pub lua_script: String,
}

/// 字符串字段取值（缺省/非串 → ""）
pub(crate) fn str_field(v: &Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or("").to_string()
}

/// 职阶中文 → TTS 英文（未收录 → None）
fn map_class(value: &str) -> Option<&'static str> {
    match value {
        "守护者" => Some("Guardian"),
        "探求者" => Some("Seeker"),
        "流浪者" => Some("Rogue"),
        "潜修者" => Some("Mystic"),
        "生存者" => Some("Survivor"),
        "中立" => Some("Neutral"),
        _ => None,
    }
}

/// 卡型中文 → TTS 英文（未收录 → "Asset"，对等旧默认支援卡）
pub(crate) fn map_type(card_type: &str) -> &'static str {
    match card_type {
        "调查员" => "Investigator",
        "调查员小卡" => "Minicard",
        "支援卡" => "Asset",
        "事件卡" => "Event",
        "地点卡" => "Location",
        "技能卡" => "Skill",
        "调查员背面" => "InvestigatorBack",
        "定制卡" => "UpgradeSheet",
        "故事卡" => "Story",
        "诡计卡" => "Treachery",
        "敌人卡" => "Enemy",
        "密谋卡" | "密谋卡-大画" => "Agenda",
        "场景卡" | "场景卡-大画" => "Act",
        "冒险参考卡" => "ScenarioReference",
        "玩家卡背" => "PlayerCardBack",
        "遭遇卡背" => "EncounterCardBack",
        _ => "Asset",
    }
}

/// 地点图标中文 → TTS 名（未收录 → 原值）
fn map_icon(value: &str) -> String {
    match value {
        "绿菱" => "diamond",
        "暗红漏斗" => "hourglass",
        "橙心" => "heart",
        "浅褐水滴" => "blob",
        "深紫星" => "star",
        "深绿斜二" => "equals",
        "深蓝T" => "T",
        "紫月" => "crescent",
        "红十" => "plus",
        "红方" => "square.svg",
        "蓝三角" => "triangle",
        "褐扭" => "wave",
        "青花" => "3circles",
        "黄圆" => "circle",
        "粉桃" => "spades",
        other => other,
    }
    .to_string()
}

/// traits 列表 → ". " 连接 + 末尾 "."（空/非列表 → None）
pub(crate) fn join_traits(traits: &Value) -> Option<String> {
    let arr = traits.as_array()?;
    let items: Vec<&str> = arr.iter().filter_map(|t| t.as_str()).collect();
    if arr.is_empty() || items.len() != arr.len() {
        // 旧实现：仅当为非空字符串列表时连接；含非串元素时 Python join 会抛错，此处按无值处理
        if items.is_empty() {
            return None;
        }
    }
    if items.is_empty() {
        None
    } else {
        Some(format!("{}.", items.join(". ")))
    }
}

/// 取第一个正整数；含 <调查员> 标记 → per-investigator（对等 _parse_threshold）
pub(crate) fn parse_threshold(text: &Value) -> Option<(i64, bool)> {
    let s = text.as_str()?;
    if s.trim().is_empty() {
        return None;
    }
    let digits: String = s.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    let val: i64 = digits.parse().ok()?;
    Some((val, s.contains("<调查员>")))
}

/// 取第一个整数（可负）作为 token 修正值，默认 0（对等 _parse_modifier）
pub(crate) fn parse_modifier(desc: &str) -> i64 {
    let bytes = desc.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = if i > 0 && bytes[i - 1] == b'-' { i - 1 } else { i };
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            return desc[start..j].parse().unwrap_or(0);
        }
        i += 1;
    }
    0
}

impl<'a> TtsGenerator<'a> {
    pub fn new(templates_dir: impl Into<PathBuf>, workspace: Option<&'a Workspace>) -> Self {
        Self { templates_dir: templates_dir.into(), workspace }
    }

    pub(crate) fn templates_dir(&self) -> &Path {
        &self.templates_dir
    }

    /// 经工作区解析相对路径读卡 JSON（无工作区/路径空/读取失败 → None）
    pub(crate) fn read_card_json_by_path(&self, rel_path: &str) -> Option<Value> {
        let ws = self.workspace?;
        if rel_path.is_empty() {
            return None;
        }
        let abs = ws.resolve(rel_path).ok()?;
        if !abs.exists() {
            return None;
        }
        serde_json::from_str(&std::fs::read_to_string(abs).ok()?).ok()
    }

    /// 从卡 JSON 提取稳定 script id：v2 tts_config.script_id → 旧 GMNotes.id → 卡 id 归一
    pub(crate) fn extract_script_id_from_card_json(&self, card_json: &Value) -> Option<String> {
        if let Some(sid) = card_json
            .get("tts_config")
            .and_then(|c| c.get("script_id"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            return Some(sid.to_string());
        }
        if let Some(gm) = card_json.get("tts_script").and_then(|t| t.get("GMNotes")).and_then(|v| v.as_str()) {
            if let Ok(gmj) = serde_json::from_str::<Value>(gm) {
                if let Some(id) = gmj.get("id").filter(|v| !v.is_null()) {
                    return Some(value_to_py_str(id));
                }
            }
        }
        let raw: String = str_field(card_json, "id").replace('-', "").to_uppercase();
        if raw.is_empty() {
            None
        } else if raw.len() >= 8 {
            Some(raw[..8].to_string())
        } else {
            Some(raw)
        }
    }

    /// 解析卡的 script_id（对等 _ensure_script_id）：
    /// 调查员小卡绑定调查员 → 基 id + "-m"；定制卡绑定卡 → 基 id + "-c"；
    /// 否则 tts_config.script_id → 卡 id 派生 8 位 → uuid8 兜底
    pub(crate) fn ensure_script_id(&self, card: &Value) -> String {
        let tts_config = card.get("tts_config").cloned().unwrap_or(Value::Null);
        let card_type = str_field(card, "type");
        let card_type = card_type.trim();

        // 小卡/定制卡绑定后缀
        let bind_suffix = match card_type {
            "调查员小卡" => Some(("mini", "-m")),
            "定制卡" => Some(("custom", "-c")),
            _ => None,
        };
        if let Some((cfg_key, suffix)) = bind_suffix {
            let rel_path = tts_config
                .get(cfg_key)
                .and_then(|m| m.get("bind"))
                .and_then(|b| b.get("path"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty());
            if let Some(rel_path) = rel_path {
                if let Some(ref_json) = self.read_card_json_by_path(rel_path) {
                    if let Some(base_sid) = self.extract_script_id_from_card_json(&ref_json) {
                        return format!("{base_sid}{suffix}");
                    }
                }
            }
        }

        if let Some(sid) = tts_config.get("script_id").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            return sid.to_string();
        }
        let base = str_field(card, "id");
        if !base.is_empty() {
            let sid: String = base.replace('-', "").to_uppercase();
            if sid.len() >= 8 {
                return sid[..8].to_string();
            }
        }
        uuid8()
    }

    /// 签名卡（id 形式）按 id 聚合 count（对等 _aggregate_signatures_by_id）
    pub(crate) fn aggregate_signatures_by_id(&self, signatures: &[Value]) -> Vec<Value> {
        let mut agg: Map<String, Value> = Map::new();
        for item in signatures {
            let cid = value_to_py_str(item.get("id").unwrap_or(&Value::Null));
            let cid = cid.trim().to_string();
            let count = item.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
            if cid.is_empty() || count <= 0 {
                continue;
            }
            let prev = agg.get(&cid).and_then(|v| v.as_i64()).unwrap_or(0);
            agg.insert(cid, json!(prev + count));
        }
        if agg.is_empty() {
            vec![]
        } else {
            vec![Value::Object(agg)]
        }
    }

    /// 签名卡（path 形式）解析卡文件取 script_id 后聚合（对等 _aggregate_signatures_from_paths）
    pub(crate) fn aggregate_signatures_from_paths(&self, signatures: &[Value]) -> Vec<Value> {
        let mut agg: Map<String, Value> = Map::new();
        for item in signatures {
            let rel_path = value_to_py_str(item.get("path").unwrap_or(&Value::Null));
            let rel_path = rel_path.trim().to_string();
            let count = item.get("count").and_then(|v| v.as_i64()).unwrap_or(0);
            if rel_path.is_empty() || count <= 0 {
                continue;
            }
            let Some(card_json) = self.read_card_json_by_path(&rel_path) else { continue };
            let sid = self.extract_script_id_from_card_json(&card_json).unwrap_or_else(uuid8);
            // 写回 script_id 避免后续随机（对等 _persist_script_id）
            self.persist_script_id(&rel_path, card_json, &sid);
            let prev = agg.get(&sid).and_then(|v| v.as_i64()).unwrap_or(0);
            agg.insert(sid, json!(prev + count));
        }
        if agg.is_empty() {
            vec![]
        } else {
            vec![Value::Object(agg)]
        }
    }

    /// 将 script_id 写回卡文件（仅工作区内、且尚非同值 v2 时；失败静默，对等 _persist_script_id）
    fn persist_script_id(&self, rel_path: &str, mut card_json: Value, script_id: &str) {
        let Some(ws) = self.workspace else { return };
        if rel_path.is_empty() || script_id.is_empty() {
            return;
        }
        let Ok(abs) = ws.resolve(rel_path) else { return };
        if !abs.exists() {
            return;
        }
        let existing = card_json.get("tts_config").cloned().unwrap_or(Value::Null);
        let same = existing.get("script_id").and_then(|v| v.as_str()) == Some(script_id)
            && existing.get("version").and_then(|v| v.as_str()).map(|s| s.to_lowercase()) == Some("v2".into());
        if same {
            return;
        }
        let mut tcfg = existing.as_object().cloned().unwrap_or_default();
        tcfg.insert("version".into(), json!("v2"));
        tcfg.insert("script_id".into(), json!(script_id));
        if let Some(obj) = card_json.as_object_mut() {
            obj.insert("tts_config".into(), Value::Object(tcfg));
            obj.remove("tts_script");
        }
        if let Ok(text) = serde_json::to_string_pretty(&card_json) {
            let _ = std::fs::write(abs, text);
        }
    }

    /// 组装 uses（地点线索 + entryTokens/legacy uses，对等 _compose_uses）
    pub(crate) fn compose_uses(&self, card: &Value, tts_config: &Value, is_location: bool, current_side: Option<&Value>) -> Vec<Value> {
        let mut uses = vec![];
        let version = str_field(tts_config, "version").to_lowercase();

        if is_location {
            if let Some(side) = current_side {
                if let Some(entry) = parse_clues(side.get("clues").unwrap_or(&Value::Null)) {
                    if side.get("location_type").and_then(|v| v.as_str()) == Some("已揭示") {
                        uses.push(entry);
                    }
                }
            }
        }

        if let Some(entry_tokens) = tts_config.get("entryTokens").and_then(|v| v.as_array()) {
            uses.extend(entry_tokens.iter().filter(|e| e.is_object()).cloned());
        } else if version != "v2" {
            if let Some(legacy) = card.get("uses").and_then(|v| v.as_array()) {
                uses.extend(legacy.iter().filter(|u| u.is_object()).cloned());
            }
        }
        uses
    }

    /// 统一入口：v2 走配置生成，否则回传旧 tts_script 字段（对等 generate）
    pub fn generate(&self, card_data: &Value) -> TtsScripts {
        let tts_config = card_data.get("tts_config").cloned().unwrap_or(Value::Null);
        let version = str_field(&tts_config, "version").to_lowercase();
        if version != "v2" {
            let legacy = card_data.get("tts_script").cloned().unwrap_or(Value::Null);
            return TtsScripts {
                gmnotes: str_field(&legacy, "GMNotes"),
                lua_script: str_field(&legacy, "LuaScript"),
            };
        }
        TtsScripts {
            gmnotes: self.generate_gmnotes(card_data),
            lua_script: self.generate_lua(card_data),
        }
    }
}

/// 线索串 "1<调查员>" 或 "4" → uses 条目（对等 _parse_clues）
fn parse_clues(clues: &Value) -> Option<Value> {
    let s = clues.as_str()?;
    if s.is_empty() {
        return None;
    }
    // 正则 ^(\d+)(<调查员>)?$
    let per = s.ends_with("<调查员>");
    let num_part = if per { &s[..s.len() - "<调查员>".len()] } else { s };
    if num_part.is_empty() || !num_part.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let count: i64 = num_part.parse().ok()?;
    let mut entry = Map::new();
    entry.insert("type".into(), json!("Clue"));
    entry.insert("token".into(), json!("clue"));
    if per {
        entry.insert("countPerInvestigator".into(), json!(count));
    } else {
        entry.insert("count".into(), json!(count));
    }
    Some(Value::Object(entry))
}

/// 8 位大写十六进制随机串（对等 uuid.uuid4().hex[:8].upper()）。
/// 仅在无法派生稳定 id 时兜底；脚本生成的确定性测试应提供显式 script_id 绕过。
fn uuid8() -> String {
    // 不依赖外部 uuid crate：用进程相关熵生成 8 位十六进制
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    let addr = &nanos as *const _ as usize;
    format!("{:08X}", (nanos as usize ^ addr) as u32)
}

/// Python str() 语义（仅覆盖 GMNotes id 取值会遇到的类型）：字符串原样，数字/布尔转 Python 风格
pub(crate) fn value_to_py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True".into() } else { "False".into() },
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}
