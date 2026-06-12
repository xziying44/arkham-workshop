//! 富文本解析器：逐行移植旧引擎 rich_text_render/HtmlTextParser.py。
//!
//! 行为契约以 fixtures/parser/cases.json（旧实现对 154 卡语料 + 合成用例的
//! 解析输出）为准，逐项一致。控制流与怪癖照抄，包括：
//! - U+00C0..=U+00FF 区间整体视为"英文字符"（含 × ÷，旧实现如此）；
//! - 标点集为 ASCII 标点且不含连字符 '-'（由旧实现行为反推，见夹具）；
//! - 数字间连字符并入 NUMBER、英文单词内连字符/撇号并入 ENGLISH；
//! - &nbsp; 经 \x00 占位符在英文块内还原为空格；
//! - 未闭合/无效标签整体当普通文本重新分词。

use std::collections::BTreeMap;

/// 文本类型，值与 Python TextType 枚举的 value 一致
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextType {
    English,
    Number,
    Punctuation,
    Space,
    Other,
    HtmlStart,
    HtmlEnd,
    HtmlSelfClose,
    EnglishBlock,
}

impl TextType {
    pub fn as_str(self) -> &'static str {
        match self {
            TextType::English => "english",
            TextType::Number => "number",
            TextType::Punctuation => "punctuation",
            TextType::Space => "space",
            TextType::Other => "other",
            TextType::HtmlStart => "html_start",
            TextType::HtmlEnd => "html_end",
            TextType::HtmlSelfClose => "html_self_close",
            TextType::EnglishBlock => "english_block",
        }
    }
}

/// 解析结果项，对应 Python ParsedItem
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedItem {
    pub tag: String,
    pub ttype: TextType,
    pub attributes: BTreeMap<String, String>,
    pub content: String,
}

impl ParsedItem {
    fn text(ttype: TextType, content: impl Into<String>) -> Self {
        ParsedItem {
            tag: "text".into(),
            ttype,
            attributes: BTreeMap::new(),
            content: content.into(),
        }
    }
}

/// 有效标签表（与旧实现 valid_tags 一致）
const VALID_TAGS: &[&str] = &[
    "b", "i", "u", "p", "font", "flavor", "em", "br", "hr", "par", "flex", "trait", "nbsp",
    "center", "right", "img", "size", "iblock", "column", "col",
];

/// 自闭合标签表
const SELF_CLOSE_TAGS: &[&str] = &["br", "hr", "par", "flex", "nbsp", "size"];

/// &nbsp; 占位符（与旧实现一致）
const NBSP_PLACEHOLDER: char = '\x00';

/// Python str.isspace 语义（含 \x1c..\x1f，Rust is_whitespace 不含）
fn is_py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Python str.isdigit 常用子集（ASCII、全角数字、上标 ¹²³）。
/// 语料以 ASCII 数字为主，差异由夹具测试兜底。
fn is_py_digit(c: char) -> bool {
    c.is_ascii_digit()
        || ('\u{ff10}'..='\u{ff19}').contains(&c)
        || matches!(c, '\u{b2}' | '\u{b3}' | '\u{b9}')
}

/// 是否为英文字符：ASCII 字母，或 U+00C0..=U+00FF（旧实现的范围判断，含 × ÷）
pub fn is_english_character(c: char) -> bool {
    c.is_ascii_alphabetic() || (192..=255).contains(&(c as u32))
}

/// 标点集：旧实现 classify_character 内联字符串的精确集合
/// （由 BMP 全码点行为反推，注意不含 '-'）
fn is_punct(c: char) -> bool {
    matches!(
        c,
        '!' | '"' | '#' | '$' | '%' | '&' | '\'' | '(' | ')' | '*' | '+' | ',' | '.' | '/'
            | ':' | ';' | '<' | '=' | '>' | '?' | '@' | '[' | '\\' | ']' | '^' | '_' | '`'
            | '{' | '|' | '}' | '~'
    )
}

/// 分类字符类型；'\n' 返回 None（由调用方特殊处理为 br）
pub fn classify_character(c: char) -> Option<TextType> {
    if c == '\n' {
        None
    } else if is_py_space(c) {
        Some(TextType::Space)
    } else if is_english_character(c) {
        Some(TextType::English)
    } else if is_py_digit(c) {
        Some(TextType::Number)
    } else if is_punct(c) {
        Some(TextType::Punctuation)
    } else {
        Some(TextType::Other)
    }
}

/// Python \w 语义（unicode 字母数字 + 下划线）
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// 标签匹配结果（等价 re.search(html_tag_pattern, s) 的捕获组）
struct TagMatch {
    /// 相对搜索起点的匹配起始（字符索引）
    start: usize,
    /// 匹配总长度（字符数）
    len: usize,
    is_closing: bool,
    /// 已转小写的标签名
    name: String,
    /// 属性原文（标签名与 '>' 之间，已去前导空白）
    attrs: String,
}

/// 等价 Python re.search(r'<(/?)([a-zA-Z][a-zA-Z0-9]*)\s*([^>]*?)>', s)
fn find_tag(s: &[char]) -> Option<TagMatch> {
    let n = s.len();
    for start in 0..n {
        if s[start] != '<' {
            continue;
        }
        let mut j = start + 1;
        let is_closing = j < n && s[j] == '/';
        if is_closing {
            j += 1;
        }
        if j >= n || !s[j].is_ascii_alphabetic() {
            continue;
        }
        let name_start = j;
        j += 1;
        while j < n && s[j].is_ascii_alphanumeric() {
            j += 1;
        }
        let name: String = s[name_start..j].iter().collect::<String>().to_lowercase();
        // \s*（贪婪）
        let mut k = j;
        while k < n && is_py_space(s[k]) {
            k += 1;
        }
        // ([^>]*?)> ：取到第一个 '>'
        let mut m = k;
        while m < n && s[m] != '>' {
            m += 1;
        }
        if m >= n {
            continue; // 无 '>'，此起点不成立
        }
        let attrs: String = s[k..m].iter().collect();
        return Some(TagMatch {
            start,
            len: m + 1 - start,
            is_closing,
            name,
            attrs,
        });
    }
    None
}

/// 等价 Python parse_attributes：findall(r'(\w+)\s*=\s*(?:"([^"]*)"|\'([^\']*)\'|([^\s>]+))')
pub fn parse_attributes(attr_string: &str) -> BTreeMap<String, String> {
    let s: Vec<char> = attr_string.chars().collect();
    let n = s.len();
    let mut out = BTreeMap::new();
    let mut i = 0;
    while i < n {
        if !is_word_char(s[i]) {
            i += 1;
            continue;
        }
        let name_start = i;
        let mut j = i;
        while j < n && is_word_char(s[j]) {
            j += 1;
        }
        let name: String = s[name_start..j].iter().collect();
        // \s* = \s*
        let mut k = j;
        while k < n && is_py_space(s[k]) {
            k += 1;
        }
        if k >= n || s[k] != '=' {
            i = name_start + 1; // 等价正则引擎前移一位重试
            continue;
        }
        k += 1;
        while k < n && is_py_space(s[k]) {
            k += 1;
        }
        // 三种取值形式：双引号 / 单引号 / 无引号
        let value;
        let next_i;
        if k < n && (s[k] == '"' || s[k] == '\'') {
            let quote = s[k];
            let mut m = k + 1;
            while m < n && s[m] != quote {
                m += 1;
            }
            if m < n {
                value = s[k + 1..m].iter().collect::<String>();
                next_i = m + 1;
            } else {
                // 引号未闭合：回退到无引号分支（引号本身计入值）
                let mut m2 = k;
                while m2 < n && !is_py_space(s[m2]) && s[m2] != '>' {
                    m2 += 1;
                }
                if m2 == k {
                    i = name_start + 1;
                    continue;
                }
                value = s[k..m2].iter().collect::<String>();
                next_i = m2;
            }
        } else {
            let mut m2 = k;
            while m2 < n && !is_py_space(s[m2]) && s[m2] != '>' {
                m2 += 1;
            }
            if m2 == k {
                i = name_start + 1;
                continue;
            }
            value = s[k..m2].iter().collect::<String>();
            next_i = m2;
        }
        out.insert(name, value);
        i = next_i;
    }
    out
}

pub struct RichTextParser;

impl RichTextParser {
    pub fn new() -> Self {
        RichTextParser
    }

    /// 简单模式分词（非 zh 语言）：只分英文块与空格块，支持 &nbsp; 连接符
    pub fn simple_split_text(&self, text: &str) -> Vec<ParsedItem> {
        if text.is_empty() {
            return vec![];
        }
        let mut result = vec![];
        // 处理换行：在每个换行处插入 br（与旧实现的递归等价）
        if text.contains('\n') {
            for (i, part) in text.split('\n').enumerate() {
                if i > 0 {
                    result.push(ParsedItem {
                        tag: "br".into(),
                        ttype: TextType::HtmlSelfClose,
                        attributes: BTreeMap::new(),
                        content: String::new(),
                    });
                }
                if !part.is_empty() {
                    result.extend(self.simple_split_text(part));
                }
            }
            return result;
        }

        let with_placeholder = text.replace("&nbsp;", &NBSP_PLACEHOLDER.to_string());
        let mut current_block = String::new();
        for c in with_placeholder.chars() {
            if is_py_space(c) {
                if !current_block.is_empty() {
                    let content = current_block.replace(NBSP_PLACEHOLDER, " ");
                    result.push(ParsedItem::text(TextType::EnglishBlock, content));
                    current_block.clear();
                }
                result.push(ParsedItem::text(TextType::Space, " "));
            } else {
                current_block.push(c);
            }
        }
        if !current_block.is_empty() {
            let content = current_block.replace(NBSP_PLACEHOLDER, " ");
            result.push(ParsedItem::text(TextType::EnglishBlock, content));
        }
        result
    }

    /// 完整模式分词（zh）：按字符类型分割，处理换行/连字符/数字范围/撇号
    pub fn split_text_by_type(&self, text: &str) -> Vec<ParsedItem> {
        if text.is_empty() {
            return vec![];
        }
        let s: Vec<char> = text.chars().collect();
        let n = s.len();
        let mut result = vec![];
        let mut current_text = String::new();
        let mut current_type: Option<TextType> = None;

        let mut i = 0;
        while i < n {
            let c = s[i];
            if c == '\n' {
                if !current_text.is_empty() {
                    result.push(ParsedItem::text(current_type.unwrap(), current_text.clone()));
                    current_text.clear();
                    current_type = None;
                }
                result.push(ParsedItem {
                    tag: "br".into(),
                    ttype: TextType::HtmlSelfClose,
                    attributes: BTreeMap::new(),
                    content: String::new(),
                });
                i += 1;
                continue;
            }

            let mut char_type = classify_character(c).unwrap();

            // 连字符特判：数字范围 / 英文单词内部
            if c == '-' && i > 0 && i < n - 1 {
                let prev = s[i - 1];
                let next = s[i + 1];
                if prev.is_ascii_digit()
                    && next.is_ascii_digit()
                    && current_type == Some(TextType::Number)
                {
                    current_text.push(c);
                    i += 1;
                    continue;
                } else if is_english_character(prev) && is_english_character(next) {
                    char_type = TextType::English;
                }
            }
            // 撇号特判：英文单词内部
            if c == '\'' && i > 0 && i < n - 1 {
                let prev = s[i - 1];
                let next = s[i + 1];
                if is_english_character(prev) && is_english_character(next) {
                    char_type = TextType::English;
                }
            }

            match current_type {
                None => {
                    current_type = Some(char_type);
                    current_text = c.to_string();
                }
                Some(t) if t == char_type => current_text.push(c),
                Some(t) => {
                    if !current_text.is_empty() {
                        result.push(ParsedItem::text(t, current_text.clone()));
                    }
                    current_text = c.to_string();
                    current_type = Some(char_type);
                }
            }
            i += 1;
        }
        if !current_text.is_empty() {
            result.push(ParsedItem::text(current_type.unwrap(), current_text));
        }
        result
    }

    /// 查找匹配的闭合标签位置（支持同名嵌套），返回闭合标签起始字符索引
    fn find_matching_close_tag(
        &self,
        s: &[char],
        start_pos: usize,
        tag_name: &str,
    ) -> Option<usize> {
        let mut pos = start_pos;
        let mut tag_count = 1i32;
        while pos < s.len() && tag_count > 0 {
            let m = match find_tag(&s[pos..]) {
                Some(m) => m,
                None => break,
            };
            if m.name == tag_name {
                if m.is_closing {
                    tag_count -= 1;
                } else {
                    tag_count += 1;
                }
            }
            pos += m.start + m.len;
            if tag_count == 0 {
                return Some(pos - m.len);
            }
        }
        None
    }

    /// 按语言分词（zh/zh-CHT 用完整模式，其余用简单模式）
    fn split_by_lang(&self, text: &str, lang: &str) -> Vec<ParsedItem> {
        if lang == "zh" || lang == "zh-CHT" {
            self.split_text_by_type(text)
        } else {
            self.simple_split_text(text)
        }
    }

    /// 解析富文本，等价旧实现 RichTextParser.parse
    pub fn parse(&self, html_text: &str, lang: &str) -> Vec<ParsedItem> {
        let s: Vec<char> = html_text.chars().collect();
        let n = s.len();
        let mut result = vec![];
        let mut i = 0;

        while i < n {
            let m = match find_tag(&s[i..]) {
                None => {
                    // 没有更多标签，处理剩余文本
                    let remaining: String = s[i..].iter().collect();
                    if !remaining.is_empty() {
                        result.extend(self.split_by_lang(&remaining, lang));
                    }
                    break;
                }
                Some(m) => m,
            };

            // 标签前的文本
            if m.start > 0 {
                let before: String = s[i..i + m.start].iter().collect();
                result.extend(self.split_by_lang(&before, lang));
            }

            let full_match: String = s[i + m.start..i + m.start + m.len].iter().collect();
            let valid = VALID_TAGS.contains(&m.name.as_str());

            if valid && !m.is_closing {
                let attributes = parse_attributes(&m.attrs);
                if SELF_CLOSE_TAGS.contains(&m.name.as_str()) || full_match.ends_with("/>") {
                    result.push(ParsedItem {
                        tag: m.name.clone(),
                        ttype: TextType::HtmlSelfClose,
                        attributes,
                        content: String::new(),
                    });
                    i += m.start + m.len;
                } else {
                    let content_start = i + m.start + m.len;
                    match self.find_matching_close_tag(&s, content_start, &m.name) {
                        Some(close_pos) => {
                            let tag_content: String =
                                s[content_start..close_pos].iter().collect();
                            result.push(ParsedItem {
                                tag: m.name.clone(),
                                ttype: TextType::HtmlStart,
                                attributes,
                                content: String::new(),
                            });
                            if !tag_content.is_empty() {
                                result.extend(self.parse(&tag_content, lang));
                            }
                            result.push(ParsedItem {
                                tag: format!("/{}", m.name),
                                ttype: TextType::HtmlEnd,
                                attributes: BTreeMap::new(),
                                content: String::new(),
                            });
                            // 移动到闭合标签之后
                            match find_tag(&s[close_pos..]) {
                                Some(cm) => i = close_pos + cm.start + cm.len,
                                None => i = n,
                            }
                        }
                        None => {
                            // 未闭合：开始标签整体当文本
                            result.extend(self.split_by_lang(&full_match, lang));
                            i += m.start + m.len;
                        }
                    }
                }
            } else {
                // 无效标签或闭合标签：当文本处理
                result.extend(self.split_by_lang(&full_match, lang));
                i += m.start + m.len;
            }
        }
        result
    }
}

impl Default for RichTextParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> serde_json::Value {
        let data = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fixtures/parser/cases.json"
        ))
        .expect("读取解析夹具失败");
        serde_json::from_str(&data).unwrap()
    }

    /// 标点集与旧实现行为反推结果逐码点一致
    #[test]
    fn 标点集与旧实现一致() {
        let fix = fixture();
        let expected: Vec<u32> = fix["punct_codepoints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u32)
            .collect();
        let mut got = vec![];
        for cp in 0x20u32..0x10000 {
            if let Some(c) = char::from_u32(cp) {
                if classify_character(c) == Some(TextType::Punctuation) {
                    got.push(cp);
                }
            }
        }
        assert_eq!(got, expected, "标点集码点不一致");
    }

    /// 全部语料/合成用例与旧实现解析输出逐项一致
    #[test]
    fn 与旧实现解析输出一致() {
        let fix = fixture();
        let parser = RichTextParser::new();
        let mut checked = 0;
        for case in fix["cases"].as_array().unwrap() {
            let text = case["text"].as_str().unwrap();
            let lang = case["lang"].as_str().unwrap();
            let expected = case["items"].as_array().unwrap();
            let got = parser.parse(text, lang);
            assert_eq!(
                got.len(),
                expected.len(),
                "项数不一致 lang={lang} text={text:?}\n实得: {got:#?}"
            );
            for (g, e) in got.iter().zip(expected) {
                assert_eq!(g.tag, e["tag"].as_str().unwrap(), "tag 不一致 text={text:?}");
                assert_eq!(
                    g.ttype.as_str(),
                    e["type"].as_str().unwrap(),
                    "type 不一致 text={text:?} item={g:?}"
                );
                assert_eq!(
                    g.content,
                    e["content"].as_str().unwrap(),
                    "content 不一致 text={text:?}"
                );
                let e_attrs: BTreeMap<String, String> = e["attributes"]
                    .as_object()
                    .unwrap()
                    .iter()
                    .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string()))
                    .collect();
                assert_eq!(g.attributes, e_attrs, "attributes 不一致 text={text:?}");
            }
            checked += 1;
        }
        assert!(checked >= 1700, "夹具用例数异常: {checked}");
    }
}
