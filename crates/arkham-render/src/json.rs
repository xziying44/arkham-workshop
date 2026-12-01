//! 卡牌 JSON 适配与预处理（card_cdapter.CardAdapter + create_card._preprocessing_json 对等）。
//!
//! CardAdapter 把卡牌 JSON 中的标签（<守护者>/<gua> 等）转成富文本管线认识的
//! emoji/标签；_preprocessing_json 做字段缺省、类型别名、全角标点替换等。
//! 多条规则带 lookbehind（如 `(?<!\\)---`），用 fancy-regex 对齐 Python re 语义。

use anyhow::Result;
use fancy_regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

use crate::resources::FontManager;

/// 静态转化表（CONVERSION_RULES，顺序敏感；Python 编译时带 re.IGNORECASE）
fn static_rules() -> &'static Vec<(Regex, String)> {
    static RULES: OnceLock<Vec<(Regex, String)>> = OnceLock::new();
    RULES.get_or_init(|| {
        let raw: &[(&str, &str)] = &[
            // 标点替换（必须在前，顺序敏感）
            (r"(?<!\\)---", "—"),
            (r"(?<!\\)--", "–"),
            (r"(?<!\\)\.\.\.", "…"),
            // 职阶图标
            (r"<守护者>|<守卫者>|<gua>", "🛡️"),
            (r"<探求者>|<see>", "🔍"),
            (r"<流浪者>|<rog>", "🚶"),
            (r"<潜修者>|<mys>", "🧘"),
            (r"<生存者>|<求生者>|<sur>", "🏕️"),
            (r"<调查员>|<per>", "🕵️"),
            // 行动图标
            (r"<反应>|<rea>", "⭕"),
            (r"<启动>|<箭头>|<act>", "➡️"),
            (r"<免费>|<fre>", "⚡"),
            // 混沌标记
            (r"<骷髅>|<sku>", "💀"),
            (r"<异教徒>|<cul>", "👤"),
            (r"<石板>|<tab>", "📜"),
            (r"<古神>|<mon>", "👹"),
            (r"<触手>|<大失败>|<ten>", "🐙"),
            (r"<旧印>|<大成功>|<eld>", "⭐"),
            // 属性图标
            (r"<脑>|<wil>", "🧠"),
            (r"<书>|<int>", "📚"),
            (r"<拳>|<com>", "👊"),
            (r"<脚>|<agi>", "🦶"),
            (r"<\?>|<wild>", "❓"),
            // 其他游戏图标
            (r"<独特>|<uni>", "🏅"),
            (r"<点>|<bul>", "🔵"),
            (r"<祝福>|<ble>", "🌟"),
            (r"<诅咒>|<cur>", "🌑"),
            (r"<雪花>|<frost>", "❄️"),
            (r"<arrow>", "→"),
            // 常用标签
            (r"<t>(.*?)</t>", "{$1}"),
            (r"\{\{(.*?)\}\}", "【$1】"),
            (r"(?<!\\)\{([^}]*)\}", "<trait>$1</trait>"),
            (r"\n<par>\n", "<par>"),
            (r"(?<!\\)_(?![^<]*>)", "<nbsp>"),
            (r#"<size\s+"(-?\d+)">"#, r#"<size relative="$1">"#),
        ];
        raw.iter()
            .map(|(p, r)| {
                (
                    Regex::new(&format!("(?i){p}")).expect("静态规则编译失败"),
                    r.to_string(),
                )
            })
            .collect()
    })
}

/// 需要转化的字段路径（FIELDS_TO_CONVERT）
const FIELDS_TO_CONVERT: &[&str] = &[
    "name",
    "body",
    "flavor",
    "card_back.option",
    "card_back.other",
    "scenario_card.skull",
    "scenario_card.cultist",
    "scenario_card.tablet",
    "scenario_card.elder_thing",
];

/// clean_name 对等：移除独特标记
pub fn clean_name(name: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(🏅|<独特>|<uni>)").unwrap());
    re.replace_all(name, "").into_owned()
}

/// _get_other_side_name 对等：提取对侧名称，缺失时返回空字符串
pub fn get_other_side_name(card: &Value) -> String {
    let Some(obj) = card.as_object() else {
        return String::new();
    };
    let type_value = obj
        .get("type")
        .map(|v| match v {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        })
        .unwrap_or_default();
    let is_back = obj.get("is_back").map(py_truthy).unwrap_or(false)
        || type_value.contains('背')
        || type_value.ends_with("back");
    if is_back {
        for key in ["front_name", "name_front"] {
            if let Some(Value::String(s)) = obj.get(key) {
                if !s.is_empty() {
                    return s.clone();
                }
            }
        }
        if let Some(Value::Object(front)) = obj.get("front") {
            if let Some(Value::String(s)) = front.get("name") {
                return s.clone();
            }
        }
    } else {
        if let Some(Value::Object(back)) = obj.get("back") {
            if let Some(Value::String(s)) = back.get("name") {
                return s.clone();
            }
        }
        for key in ["back_name", "name_back"] {
            if let Some(Value::String(s)) = obj.get(key) {
                if !s.is_empty() {
                    return s.clone();
                }
            }
        }
    }
    String::new()
}

/// Python 真值语义（bool(x)）：false/0/""/null/空容器为假
pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().map(|f| f != 0.0).unwrap_or(true),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// CardAdapter 对等：标签 → emoji/富文本
pub struct CardAdapter {
    /// 动态规则（多语言文案 + 名称），接在静态规则之后
    dynamic_rules: Vec<(Regex, String)>,
}

impl CardAdapter {
    pub fn new(
        card_data: &Value,
        font_manager: &FontManager,
        other_side_name: Option<&str>,
    ) -> Self {
        let lang = font_manager.lang.clone().unwrap_or_default();
        let type_value = card_data
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let is_back = card_data.get("is_back").map(py_truthy).unwrap_or(false)
            || type_value.contains('背')
            || type_value.ends_with("back");

        let fullname = card_data
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let fullname = clean_name(fullname);
        let other_fullname = Self::resolve_other_side_name(card_data, is_back, other_side_name);

        // 文案规则；替换串是字面量，转义 $（fancy-regex 替换语法）
        let lit = |s: &str| s.replace('$', "$$");
        let mut dynamic: Vec<(&str, String)> = vec![
            (r"<pre>|<猎物>", lit(&font_manager.get_font_text("prey"))),
            (r"<spa>|<生成>", lit(&font_manager.get_font_text("spawn"))),
            (r"<for>|<强制>", lit(&font_manager.get_font_text("forced"))),
            (r"<hau>|<闹鬼>", lit(&font_manager.get_font_text("haunted"))),
            (r"<obj>|<目标>", lit(&font_manager.get_font_text("objective"))),
            (r"<pat>|<巡逻>", lit(&font_manager.get_font_text("patrol"))),
            (r"<rev>|<显现>", lit(&font_manager.get_font_text("revelation"))),
            (r"<fullname>|<名称>", lit(&fullname)),
            (r"<fullnameb>|<背面名称>", lit(&other_fullname)),
        ];
        let resolution = lit(&font_manager.get_font_text("resolution"));
        if matches!(lang.as_str(), "zh" | "zh-CHT") {
            dynamic.push((
                r"<upg>|<升级>",
                r#"<font name="ArnoPro-Regular" offset="3" addsize="8">☐</font>"#.to_string(),
            ));
            dynamic.push((r"<res>(.*?)</res>", format!("【(→{resolution}$1)】")));
        } else {
            dynamic.push((
                r"<upg>|<升级>",
                r#"<font name="ArnoPro-Regular">☐</font>"#.to_string(),
            ));
            dynamic.push((r"<res>(.*?)</res>", format!("→【{resolution}$1】")));
        }
        let dynamic_rules = dynamic
            .into_iter()
            .map(|(p, r)| {
                (
                    Regex::new(&format!("(?i){p}")).expect("动态规则编译失败"),
                    r,
                )
            })
            .collect();
        Self { dynamic_rules }
    }

    fn resolve_other_side_name(
        card_data: &Value,
        is_back: bool,
        other_side_name: Option<&str>,
    ) -> String {
        if let Some(name) = other_side_name {
            return clean_name(name);
        }
        if !is_back {
            if let Some(Value::Object(back)) = card_data.get("back") {
                if let Some(Value::String(s)) = back.get("name") {
                    return clean_name(s);
                }
            }
        }
        if is_back {
            if let Some(Value::Object(front)) = card_data.get("front") {
                if let Some(Value::String(s)) = front.get("name") {
                    return clean_name(s);
                }
            }
        }
        String::new()
    }

    /// convert 对等：body 的 [..] → flavor 标签 + 全字段标签转化 + victory_text
    pub fn convert(&self, mut card: Value) -> Value {
        let card_type = card
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let is_back = card.get("is_back").map(py_truthy).unwrap_or(false);
        let season2 = |v: &Value| match v.get("art_version") {
            Some(Value::String(s)) => s == "2.0",
            Some(Value::Number(n)) => n.as_f64() == Some(2.0),
            _ => false,
        };
        let is_season2 = season2(&card)
            || card.get("back").map(season2).unwrap_or(false);
        if let Some(Value::String(body)) = card.get("body") {
            if !body.is_empty() && !is_season2 {
                static BRACKET: OnceLock<Regex> = OnceLock::new();
                let re =
                    BRACKET.get_or_init(|| Regex::new(r"(?s)(?<!\\)\[([^]]+)]").unwrap());
                let body = body.clone();
                let replaced = re.replace_all(&body, |caps: &fancy_regex::Captures| {
                    let content = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                    let tag_name = if matches!(card_type.as_str(), "密谋卡" | "场景卡")
                        && is_back
                    {
                        r#"flavor align="left" flex="false" quote="true" padding="20""#
                    } else if matches!(card_type.as_str(), "密谋卡-大画" | "场景卡-大画") {
                        r#"flavor align="left" flex="false" padding="0""#
                    } else if card_type == "故事卡" {
                        r#"flavor align="left" flex="false" quote="true" padding="20""#
                    } else {
                        "flavor"
                    };
                    format!("<{tag_name}>{content}</flavor>")
                });
                card["body"] = Value::String(replaced.into_owned());
            }
        }
        for field_path in FIELDS_TO_CONVERT {
            self.convert_field(&mut card, field_path);
        }
        if let Some(vt) = card.get("victory_text") {
            if py_truthy(vt) {
                card["victory"] = vt.clone();
            }
        }
        card
    }

    fn convert_field(&self, card: &mut Value, field_path: &str) {
        let keys: Vec<&str> = field_path.split('.').collect();
        let mut current = card;
        for key in &keys[..keys.len() - 1] {
            let Some(next) = current.get_mut(*key) else {
                return;
            };
            if !next.is_object() {
                return;
            }
            current = next;
        }
        let last_key = keys[keys.len() - 1];
        let Some(Value::String(text)) = current.get(last_key) else {
            return;
        };
        let converted = self.apply_conversion(text);
        current[last_key] = Value::String(converted);
    }

    /// _apply_conversion 对等：静态规则 + 动态规则 + 反转义清理
    pub fn apply_conversion(&self, text: &str) -> String {
        let mut result = text.to_string();
        for (re, rep) in static_rules() {
            result = re.replace_all(&result, rep.as_str()).into_owned();
        }
        for (re, rep) in &self.dynamic_rules {
            result = re.replace_all(&result, rep.as_str()).into_owned();
        }
        result = result.replace(r"\{", "{");
        result = result.replace(r"\[", "[");
        result = result.replace(r"\_", "_");
        result = result.replace(r"\--", "--");
        result = result.replace(r"\...", "...");
        result
    }
}

/// _sort_submit_icons 对等：投入图标按 意/智/战/敏/狂 排序（稳定排序，未知靠后）
fn sort_submit_icons(card: &mut Value) {
    let order = |name: &str| match name {
        "意志" => 1,
        "智力" => 2,
        "战力" => 3,
        "敏捷" => 4,
        "狂野" => 5,
        _ => 999,
    };
    if let Some(Value::Array(icons)) = card.get_mut("submit_icon") {
        icons.sort_by_key(|v| order(v.as_str().unwrap_or("")));
    }
}

/// _preprocessing_json 对等：字段缺省、别名、标点替换等。
/// 注：旧实现末尾对 card_back.story 的 \n→<lr> 改的是 dumps 之前的旧 dict、
/// 返回值来自 dumps 文本，故对返回值无效——此处照抄结果（不做替换）。
pub fn preprocessing_json(mut card: Value) -> Result<Value> {
    let get_str = |c: &Value, k: &str| -> String {
        c.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string()
    };
    for k in ["name", "body", "flavor", "subtitle"] {
        let v = card.get(k).cloned().unwrap_or(Value::String(String::new()));
        card[k] = v;
    }
    if get_str(&card, "class") == "守卫者" {
        card["class"] = Value::String("守护者".into());
    }
    sort_submit_icons(&mut card);
    if let Some(Value::Array(subclass)) = card.get_mut("subclass") {
        subclass.retain(|v| !v.is_null());
    }
    match get_str(&card, "type").as_str() {
        "调查员" => card["type"] = Value::String("调查员卡".into()),
        "调查员背面" => card["type"] = Value::String("调查员卡背".into()),
        "定制卡" => card["type"] = Value::String("升级卡".into()),
        _ => {}
    }
    if card.get("level").and_then(|v| v.as_str()) == Some("无") {
        card["level"] = Value::Number((-1).into());
    }
    if let Some(Value::String(body)) = card.get("body") {
        if !body.is_empty() {
            let mut text = body.clone();
            text = text.replace("】。", "】<font name=\"加粗字体\">\u{ff61}</font>");
            text = text.replace("。】", "】<font name=\"加粗字体\">\u{ff61}</font>");
            static HR: OnceLock<Regex> = OnceLock::new();
            let re = HR.get_or_init(|| Regex::new(r"(?<!\n)<hr>").unwrap());
            text = re.replace_all(&text, "\n<hr>").into_owned();
            card["body"] = Value::String(text);
        }
    }
    if get_str(&card, "class") == "弱点" && card.get("weakness_type").is_none() {
        card["weakness_type"] = Value::String("弱点".into());
    }
    if get_str(&card, "class").is_empty() {
        card["class"] = Value::String("中立".into());
    }
    // 复仇点：victory 非非空字符串时由 vengeance 合成
    if card.get("vengeance").map(py_truthy).unwrap_or(false) {
        let victory_is_str =
            matches!(card.get("victory"), Some(Value::String(s)) if !s.is_empty());
        if !victory_is_str {
            let vengeance = card.get("vengeance").cloned().unwrap_or(Value::Null);
            let v_text = json_value_py_str(&vengeance);
            let victory_text = if card.get("victory").map(py_truthy).unwrap_or(false) {
                let victory = card.get("victory").cloned().unwrap();
                format!("复仇{}。\n胜利{}。", v_text, json_value_py_str(&victory))
            } else {
                format!("复仇{}。", v_text)
            };
            card["victory"] = Value::String(victory_text);
        }
    }
    // 全角标点替换：dumps 全文替换再 loads（key 也会被替换，照抄）
    let text = serde_json::to_string(&card)?;
    let text = text
        .replace('＜', "<")
        .replace('＞', ">")
        .replace('？', "?")
        .replace('｛', "{")
        .replace('｝', "}");
    Ok(serde_json::from_str(&text)?)
}

/// Python str(x) 的 JSON 值近似：字符串原样，数字 repr，布尔 True/False
fn json_value_py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => {
            if *b {
                "True".into()
            } else {
                "False".into()
            }
        }
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::FontManager;
    use std::path::{Path, PathBuf};

    fn assets_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    fn corpus_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../render-parity-fixtures/corpus")
    }

    fn adapter_fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/adapter")
    }

    /// 定位第一处差异路径，便于排查
    fn first_diff(a: &Value, b: &Value, path: String, out: &mut Option<String>) {
        if out.is_some() {
            return;
        }
        match (a, b) {
            (Value::Object(ma), Value::Object(mb)) => {
                for k in ma.keys().chain(mb.keys()) {
                    let va = ma.get(k).unwrap_or(&Value::Null);
                    let vb = mb.get(k).unwrap_or(&Value::Null);
                    if va != vb {
                        first_diff(va, vb, format!("{path}.{k}"), out);
                    }
                }
            }
            (Value::Array(aa), Value::Array(ab)) if aa.len() == ab.len() => {
                for (i, (va, vb)) in aa.iter().zip(ab.iter()).enumerate() {
                    if va != vb {
                        first_diff(va, vb, format!("{path}[{i}]"), out);
                    }
                }
            }
            _ => {
                let sa = serde_json::to_string(a).unwrap_or_default();
                let sb = serde_json::to_string(b).unwrap_or_default();
                *out = Some(format!(
                    "{path}:\n  rust   = {}\n  python = {}",
                    &sa[..sa.len().min(400)],
                    &sb[..sb.len().min(400)]
                ));
            }
        }
    }

    #[test]
    fn 适配器与预处理全语料一致() {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(corpus_dir())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().map(|e| e == "card").unwrap_or(false))
            .collect();
        entries.sort();
        assert_eq!(entries.len(), 154, "语料应为 154 张");

        let mut font_manager = FontManager::new(&assets_root(), "zh");
        for path in &entries {
            let cid = path.file_name().unwrap().to_str().unwrap()[..3].to_string();
            let mut data: Value =
                serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
            // 与夹具生成脚本一致：剔除内嵌底图
            data.as_object_mut().unwrap().remove("picture_base64");
            let language = data
                .get("language")
                .and_then(|v| v.as_str())
                .unwrap_or("zh")
                .to_string();
            font_manager.set_lang(&language);
            let other_side_name = get_other_side_name(&data);
            let adapter = CardAdapter::new(&data, &font_manager, Some(&other_side_name));
            let converted = adapter.convert(data);
            let processed = preprocessing_json(converted).unwrap();

            let expect_path = adapter_fixtures_dir().join(format!("{cid}.json"));
            let expected: Value =
                serde_json::from_str(&std::fs::read_to_string(&expect_path).unwrap()).unwrap();
            if processed != expected {
                let mut diff = None;
                first_diff(&processed, &expected, "$".into(), &mut diff);
                panic!("{cid} 转换不一致，首处差异 {}", diff.unwrap_or_default());
            }
        }
    }
}
