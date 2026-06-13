//! 文本格式化（_format_global / _format_text / _format_flavor_text 对等）。
//! 全部用 fancy-regex 对齐 Python `re` 的非贪婪与 lookahead 语义。

use super::tables::{span_icon, TEXT_FORMAT_RULES};
use fancy_regex::{Captures, Regex};
use serde_json::Value;
use std::sync::OnceLock;

/// 全局预处理：把整张卡 JSON 序列化为串，替换图标代码与全角标点后再解析回来
/// （对等 ArkhamDBConverter._format_global）。
pub fn format_global(data: &Value) -> Value {
    fn rules() -> &'static Vec<(Regex, &'static str)> {
        static RULES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
        RULES.get_or_init(|| {
            TEXT_FORMAT_RULES
                .iter()
                .map(|(p, r)| (Regex::new(p).expect("TEXT_FORMAT 规则编译失败"), *r))
                .collect()
        })
    }
    fn trait_re() -> &'static Regex {
        static RE: OnceLock<Regex> = OnceLock::new();
        RE.get_or_init(|| Regex::new(r"\[\[(.*?)]]").unwrap())
    }

    // ensure_ascii=False 等价：serde_json 默认不转义非 ASCII
    let mut s = serde_json::to_string(data).expect("卡牌 JSON 序列化失败");
    for (re, rep) in rules() {
        s = re.replace_all(&s, *rep).into_owned();
    }
    // [[Trait]] → {Trait}
    s = trait_re().replace_all(&s, "{$1}").into_owned();
    // 全角标点归一
    s = s
        .replace('‧', "·")
        .replace('（', "(")
        .replace('）', ")")
        .replace('?', "？");

    serde_json::from_str(&s).expect("预处理后 JSON 解析失败")
}

/// 单字段文本格式化（对等 _format_text）。
pub fn format_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let r = compiled();
    let mut t = text.to_string();

    // 1. span 图标标签
    t = r
        .span
        .replace_all(&t, |caps: &Captures| {
            let attr = caps.get(1).map_or("", |m| m.as_str());
            if let Ok(Some(cm)) = r.span_class.captures(attr) {
                if let Some(cls) = cm.get(1) {
                    for c in cls.as_str().split_whitespace() {
                        if let Some(icon) = span_icon(c) {
                            return icon.to_string();
                        }
                    }
                }
            }
            String::new()
        })
        .into_owned();

    // 2. blockquote 引用 → flavor 标签
    t = r.blockquote.replace_all(&t, r#"<flavor quote="true" padding="20" flavor align="left" flex="false">$1</flavor>"#).into_owned();
    // 3-6. 粗斜体组合 → {..}
    t = r.bi1.replace_all(&t, "{$1}").into_owned();
    t = r.bi2.replace_all(&t, "{$1}").into_owned();
    t = r.ib1.replace_all(&t, "{$1}").into_owned();
    t = r.ib2.replace_all(&t, "{$1}").into_owned();
    // 7. [[..]] → {..}
    t = r.trait_br.replace_all(&t, "{$1}").into_owned();
    // 8. 粗体 → 【..】
    t = r.bold.replace_all(&t, "【$1】").into_owned();
    // 9. 段落 → 文本 + 换行
    t = r.para.replace_all(&t, "$1\n").into_owned();
    // 10. 删除含 FAQ/Erratum 的斜体注释
    t = r.faq.replace_all(&t, "").into_owned();
    // 11. 斜体 → [..]
    t = r.italic.replace_all(&t, "[$1]").into_owned();
    // 12. 换行+cite 合并
    t = t.replace("\n<cite>", "<cite>");
    // 13. cite → 换行引用
    t = r.cite.replace_all(&t, "<br>[-$1]").into_owned();
    // 14. [..] → 斜体
    t = r.bracket.replace_all(&t, "<i>$1</i>").into_owned();
    // 15-16. 列表项 → bul
    t = r.bul_sp.replace_all(&t, "\n<bul> ").into_owned();
    t = r.bul.replace_all(&t, "\n<bul> ").into_owned();
    // 17-18. hdr → 【】
    t = r.hdr_close.replace_all(&t, "】").into_owned();
    t = r.hdr_open.replace_all(&t, "【").into_owned();
    // 19-20. 行首列表项
    t = r.bul_head_sp.replace_all(&t, "<bul> ").into_owned();
    t = r.bul_head.replace_all(&t, "<bul> ").into_owned();

    t
}

/// 风味文本格式化（对等 _format_flavor_text）：先通用格式化，删换行，再处理 cite。
pub fn format_flavor_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let mut t = format_text(text);
    t = t.replace('\n', "");
    // <cite>XXX</cite> → \n——XXX
    cite_flavor_re()
        .replace_all(&t, "\n——$1")
        .into_owned()
}

fn cite_flavor_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"<cite>(.*?)</cite>").unwrap())
}

/// 预编译的 _format_text 规则集合
struct TextRules {
    span: Regex,
    span_class: Regex,
    blockquote: Regex,
    bi1: Regex,
    bi2: Regex,
    ib1: Regex,
    ib2: Regex,
    trait_br: Regex,
    bold: Regex,
    para: Regex,
    faq: Regex,
    italic: Regex,
    cite: Regex,
    bracket: Regex,
    bul_sp: Regex,
    bul: Regex,
    hdr_close: Regex,
    hdr_open: Regex,
    bul_head_sp: Regex,
    bul_head: Regex,
}

fn compiled() -> &'static TextRules {
    static RULES: OnceLock<TextRules> = OnceLock::new();
    RULES.get_or_init(|| {
        let c = |p: &str| Regex::new(p).expect("_format_text 规则编译失败");
        TextRules {
            span: c(r"<span([^>]*)></span>"),
            span_class: c(r#"class="([^"]*)""#),
            blockquote: c(r"<blockquote><i>(.*?)</i></blockquote>"),
            bi1: c(r"<b><i>(.*?)</i></b>"),
            bi2: c(r"<b><i>(.*?)</b></i>"),
            ib1: c(r"<i><b>(.*?)</b></i>"),
            ib2: c(r"<i><b>(.*?)</i></b>"),
            trait_br: c(r"\[\[(.*?)]]"),
            bold: c(r"<b>(.*?)</b>"),
            para: c(r"<p>(.*?)</p>"),
            // IGNORECASE + lookahead，对齐 Python re.IGNORECASE
            faq: c(r"(?i)<i>(?:(?!</i>).)*?(?:FAQ|Erratum)(?:(?!</i>).)*?</i>"),
            italic: c(r"<i>(.*?)</i>"),
            cite: c(r"<cite>(.*?)</cite>"),
            bracket: c(r"\[([^]]+)]"),
            bul_sp: c(r"\n- "),
            bul: c(r"\n-"),
            hdr_close: c(r"</hdr>"),
            hdr_open: c(r"<hdr>"),
            bul_head_sp: c(r"^- "),
            bul_head: c(r"^-(?![0-9X])"),
        }
    })
}
