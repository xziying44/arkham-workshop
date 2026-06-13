//! 富文本渲染器：逐行移植旧引擎 rich_text_render/RichTextRenderer.py。
//!
//! 职责：预处理（emoji/别名 → 图标字体标签）→ 解析 → 二分找最佳字号 →
//! VirtualTextBox 布局 → 落笔（EnhancedDraw 特效路径 / PIL 快速路径）。
//! 保真要点：
//! - draw_line 解析固定用 lang='zh'（旧实现 parse 默认参数，照抄）；
//! - 特殊字体的垂直偏移是覆盖而非叠加 font_offset_y；
//! - OTHER 逐字 push 失败不中断循环，只有最后一次 push 的结果生效；
//! - _normalize_color 对元组只取前 3 分量，对字符串保留 getrgb 的 4 分量；
//! - 文本落笔坐标按 ImageDraw.text 语义拆 int 截断 + 小数（math.modf）。

use std::collections::BTreeMap;
use std::sync::OnceLock;

use anyhow::{Context, Result};
use image::GrayImage;
use regex::Regex;
use serde_json::{json, Value};

use crate::compose;
use crate::effects::{self, Effect, EnhancedDraw};
use crate::layout::{DrawObject, ImageObject, RenderItem, TextObject, VirtualTextBox};
use crate::parser::{ParsedItem, RichTextParser, TextType};
use crate::resources::{FontManager, ImageManager, ImageMode, PilImage};

// ============================================
// 配置与数据对象
// ============================================

/// 文本对齐方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

/// 颜色规格：对应 Python 的 str / RGB 元组 / RGBA 元组三种传参形态
#[derive(Debug, Clone, PartialEq)]
pub enum ColorSpec {
    Str(String),
    Rgb([u8; 3]),
    Rgba([u8; 4]),
}

impl ColorSpec {
    /// TextObject._convert_color 对等：元组转十六进制字符串，字符串原样保留
    pub fn to_color_string(&self) -> String {
        match self {
            ColorSpec::Str(s) => s.clone(),
            ColorSpec::Rgb([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
            ColorSpec::Rgba([r, g, b, a]) => format!("#{r:02x}{g:02x}{b:02x}{a:02x}"),
        }
    }
}

/// 通用绘制选项（DrawOptions 对等）
#[derive(Debug, Clone)]
pub struct DrawOptions {
    pub font_name: String,
    pub font_size: i64,
    pub font_color: ColorSpec,
    pub has_border: bool,
    pub border_color: ColorSpec,
    pub border_width: i64,
    pub has_underline: bool,
    pub opacity: i64,
    pub effects: Option<Vec<Value>>,
}

impl Default for DrawOptions {
    fn default() -> Self {
        DrawOptions {
            font_name: String::new(),
            font_size: 12,
            font_color: ColorSpec::Str("#000000".into()),
            has_border: false,
            border_color: ColorSpec::Str("#000000".into()),
            border_width: 1,
            has_underline: false,
            opacity: 100,
            effects: None,
        }
    }
}

/// 默认字体配置（DefaultFonts 对等）
#[derive(Debug, Clone)]
pub struct DefaultFonts {
    pub regular: String,
    pub bold: String,
    pub italic: String,
    pub trait_: String,
}

/// 字体栈条目：字体句柄 + 名称 + 创建字号（即 PIL font.size）
#[derive(Debug, Clone)]
struct FontHandle {
    font_ref: usize,
    name: String,
    size: i64,
}

/// FontStack 对等：栈底默认字体永不弹出
struct FontStack {
    stack: Vec<FontHandle>,
}

impl FontStack {
    fn new(default: FontHandle) -> Self {
        FontStack { stack: vec![default] }
    }
    fn push(&mut self, handle: FontHandle) {
        self.stack.push(handle);
    }
    fn top(&self) -> &FontHandle {
        self.stack.last().unwrap()
    }
    fn pop(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }
}

/// HtmlTagStack 对等：栈底默认标签永不弹出
struct HtmlTagStack {
    stack: Vec<String>,
}

impl HtmlTagStack {
    fn new(default_tag: &str) -> Self {
        HtmlTagStack { stack: vec![default_tag.trim().to_lowercase()] }
    }
    fn push(&mut self, tag: &str) {
        self.stack.push(tag.trim().to_lowercase());
    }
    fn top(&self) -> &str {
        self.stack.last().unwrap()
    }
    fn pop(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }
}

/// draw_line 渲染项：坐标保留浮点（旧实现 RenderItem 直接存 float）
#[derive(Debug, Clone)]
pub struct LineRenderItem {
    pub obj: TextObject,
    pub x: f64,
    pub y: f64,
}

// ============================================
// 颜色解析（ImageColor.getrgb 子集）
// ============================================

/// CSS3 颜色名子集（PIL colormap 同值），未收录名字按 getrgb 失败处理
const COLOR_NAMES: &[(&str, [u8; 3])] = &[
    ("black", [0, 0, 0]),
    ("white", [255, 255, 255]),
    ("red", [255, 0, 0]),
    ("lime", [0, 255, 0]),
    ("green", [0, 128, 0]),
    ("blue", [0, 0, 255]),
    ("yellow", [255, 255, 0]),
    ("cyan", [0, 255, 255]),
    ("aqua", [0, 255, 255]),
    ("magenta", [255, 0, 255]),
    ("fuchsia", [255, 0, 255]),
    ("silver", [192, 192, 192]),
    ("gray", [128, 128, 128]),
    ("grey", [128, 128, 128]),
    ("maroon", [128, 0, 0]),
    ("olive", [128, 128, 0]),
    ("purple", [128, 0, 128]),
    ("teal", [0, 128, 128]),
    ("navy", [0, 0, 128]),
    ("orange", [255, 165, 0]),
    ("brown", [165, 42, 42]),
    ("pink", [255, 192, 203]),
    ("gold", [255, 215, 0]),
    ("darkred", [139, 0, 0]),
    ("darkgreen", [0, 100, 0]),
    ("darkblue", [0, 0, 139]),
    ("darkgray", [169, 169, 169]),
    ("darkgrey", [169, 169, 169]),
    ("lightgray", [211, 211, 211]),
    ("lightgrey", [211, 211, 211]),
    ("beige", [245, 245, 220]),
    ("ivory", [255, 255, 240]),
    ("tan", [210, 180, 140]),
];

/// ImageColor.getrgb 对等子集：#rgb/#rgba/#rrggbb/#rrggbbaa 与颜色名。
/// 返回 3 或 4 分量；解析失败返回 None（调用方对应 except ValueError）。
pub fn getrgb(color: &str) -> Option<Vec<u8>> {
    let s = color.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let one = |c: char| c.to_digit(16).unwrap() as u8;
        let chars: Vec<char> = hex.chars().collect();
        return match chars.len() {
            // 短格式每位重复：#1af → 11 aa ff
            3 | 4 => Some(chars.iter().map(|&c| one(c) * 17).collect()),
            6 | 8 => Some(chars.chunks(2).map(|p| one(p[0]) * 16 + one(p[1])).collect()),
            _ => None,
        };
    }
    let lower = s.to_lowercase();
    COLOR_NAMES.iter().find(|(name, _)| *name == lower).map(|(_, rgb)| rgb.to_vec())
}

/// _normalize_color 对等：元组取前 3 分量；字符串经 getrgb（保留 4 分量）；失败黑色
pub fn normalize_color(color: &ColorSpec) -> Vec<u8> {
    match color {
        ColorSpec::Rgb([r, g, b]) => vec![*r, *g, *b],
        ColorSpec::Rgba([r, g, b, _]) => vec![*r, *g, *b],
        ColorSpec::Str(s) => getrgb(s).unwrap_or_else(|| vec![0, 0, 0]),
    }
}

/// _normalize_color 的字符串入口（TextObject.color 渲染时走此路）
pub(crate) fn normalize_color_str(s: &str) -> Vec<u8> {
    getrgb(s).unwrap_or_else(|| vec![0, 0, 0])
}

/// _normalize_color 的 JSON 值入口（特效配置 color 字段：null/数组/整数/字符串）
fn normalize_color_value(v: &Value) -> [u8; 3] {
    match v {
        Value::Array(arr) if arr.len() >= 3 => {
            let c = |i: usize| arr[i].as_i64().unwrap_or(0) as u8;
            [c(0), c(1), c(2)]
        }
        Value::Number(n) => {
            let hex = format!("#{:06x}", n.as_i64().unwrap_or(0));
            let rgb = getrgb(&hex).unwrap_or_else(|| vec![0, 0, 0]);
            [rgb[0], rgb[1], rgb[2]]
        }
        Value::String(s) => {
            let rgb = getrgb(s).unwrap_or_else(|| vec![0, 0, 0]);
            [rgb[0], rgb[1], rgb[2]]
        }
        _ => [0, 0, 0],
    }
}

/// PIL getink 对等：墨色补足 alpha（RGB → alpha 255，RGBA 保留）
fn getink(color: &ColorSpec) -> [u8; 4] {
    match color {
        ColorSpec::Rgb([r, g, b]) => [*r, *g, *b, 255],
        ColorSpec::Rgba(c) => *c,
        ColorSpec::Str(s) => {
            let v = getrgb(s).unwrap_or_else(|| vec![0, 0, 0]);
            ink_from_vec(&v)
        }
    }
}

/// 3/4 分量颜色补足为 RGBA 墨色
pub(crate) fn ink_from_vec(v: &[u8]) -> [u8; 4] {
    if v.len() >= 4 {
        [v[0], v[1], v[2], v[3]]
    } else {
        [v[0], v[1], v[2], 255]
    }
}

// ============================================
// 图标块映射与文本预处理
// ============================================

/// 图标块标签的图标映射：名称 -> (字符, 字体名称)
const IBLOCK_ICON_MAP: &[(&str, char, &str)] = &[
    // Faction Icons
    ("守护者", 'e', "arkham-icons"),
    ("守卫者", 'e', "arkham-icons"),
    ("gua", 'e', "arkham-icons"),
    ("探求者", 'f', "arkham-icons"),
    ("see", 'f', "arkham-icons"),
    ("流浪者", 'g', "arkham-icons"),
    ("rog", 'g', "arkham-icons"),
    ("潜修者", 'h', "arkham-icons"),
    ("mys", 'h', "arkham-icons"),
    ("生存者", 'i', "arkham-icons"),
    ("求生者", 'i', "arkham-icons"),
    ("sur", 'i', "arkham-icons"),
    ("调查员", 'v', "arkham-icons"),
    ("per", 'v', "arkham-icons"),
    // Action Icons
    ("反应", 'l', "arkham-icons"),
    ("rea", 'l', "arkham-icons"),
    ("启动", 'j', "arkham-icons"),
    ("箭头", 'j', "arkham-icons"),
    ("act", 'j', "arkham-icons"),
    ("免费", 'k', "arkham-icons"),
    ("fre", 'k', "arkham-icons"),
    // Chaos Token Icons
    ("骷髅", 'm', "arkham-icons"),
    ("sku", 'm', "arkham-icons"),
    ("异教徒", 'n', "arkham-icons"),
    ("cul", 'n', "arkham-icons"),
    ("石板", 'o', "arkham-icons"),
    ("tab", 'o', "arkham-icons"),
    ("古神", 'p', "arkham-icons"),
    ("mon", 'p', "arkham-icons"),
    ("触手", 'r', "arkham-icons"),
    ("大失败", 'r', "arkham-icons"),
    ("ten", 'r', "arkham-icons"),
    ("旧印", 'q', "arkham-icons"),
    ("大成功", 'q', "arkham-icons"),
    ("eld", 'q', "arkham-icons"),
    // Stat Icons
    ("脑", '.', "arkham-icons"),
    ("wil", '.', "arkham-icons"),
    ("书", 'a', "arkham-icons"),
    ("int", 'a', "arkham-icons"),
    ("拳", 'b', "arkham-icons"),
    ("com", 'b', "arkham-icons"),
    ("脚", 'c', "arkham-icons"),
    ("agi", 'c', "arkham-icons"),
    ("?", 'd', "arkham-icons"),
    ("wild", 'd', "arkham-icons"),
    // Other Game Icons
    ("独特", 'w', "arkham-icons"),
    ("uni", 'w', "arkham-icons"),
    ("点", 'y', "arkham-icons"),
    ("bul", 'y', "arkham-icons"),
    ("祝福", 's', "arkham-icons"),
    ("ble", 's', "arkham-icons"),
    ("诅咒", 't', "arkham-icons"),
    ("cur", 't', "arkham-icons"),
    ("雪花", 'u', "arkham-icons"),
    ("frost", 'u', "arkham-icons"),
];

fn iblock_icon(name: &str) -> Option<(char, &'static str)> {
    IBLOCK_ICON_MAP.iter().find(|(k, _, _)| *k == name).map(|(_, c, f)| (*c, *f))
}

/// 预处理规则表（_preprocess_text 的 preprocessing_rules，按序执行）
fn preprocessing_rules() -> &'static Vec<(Regex, String)> {
    static RULES: OnceLock<Vec<(Regex, String)>> = OnceLock::new();
    RULES.get_or_init(|| {
        let icon = |c: char| format!("<font name=\"arkham-icons\">{c}</font>");
        let raw: Vec<(&str, String)> = vec![
            // 1. 格式与关键字规则（非图标）
            (r"【([^】]*)】", "<b>${1}</b>".to_string()),
            (r"<t>(.*?)</t>", "<trait>${1}</trait>".to_string()),
            (r"<relish>(.*)</relish>", "<flavor>${1}</flavor>".to_string()),
            // 2. 图标规则（Emoji | 中文标签 | SE 标签 | 其他别名）→ 字体图标
            // Faction Icons
            (r"🛡️|<守护者>|<守卫者>|<gua>", icon('e')),
            (r"🔍|<探求者>|<see>", icon('f')),
            (r"🚶|<流浪者>|<rog>", icon('g')),
            (r"🧘|<潜修者>|<mys>", icon('h')),
            (r"🏕️|<生存者>|<求生者>|<sur>", icon('i')),
            (r"🕵️|<调查员>|<per>", icon('v')),
            // Action Icons
            (r"⭕|<反应>|<rea>", icon('l')),
            (r"➡️|<启动>|<箭头>|<act>", icon('j')),
            (r"⚡|<免费>|<fre>️", icon('k')),
            // Chaos Token Icons
            (r"💀|<骷髅>|<sku>", icon('m')),
            (r"👤|<异教徒>|<cul>", icon('n')),
            (r"📜|<石板>|<tab>", icon('o')),
            (r"👹|<古神>|<mon>", icon('p')),
            (r"🐙|<触手>|<大失败>|<ten>", icon('r')),
            (r"⭐|<旧印>|<大成功>|<eld>", icon('q')),
            // Stat Icons
            (r"🧠|<脑>|<wil>", icon('.')),
            (r"📚|<书>|<int>", icon('a')),
            (r"👊|<拳>|<com>", icon('b')),
            (r"🦶|<脚>|<agi>", icon('c')),
            (r"❓|<\?>", icon('d')),
            // Other Game Icons
            (r"🏅|<独特>", icon('w')),
            (r"<一>", icon('x')),
            (r"🔵|<点>|<bul>", icon('y')),
            (r"🌟|<祝福>|<ble>", icon('s')),
            (r"🌑|<诅咒>|<cur>", icon('t')),
            (r"❄️|<雪花>|<frost>", icon('u')),
        ];
        raw.into_iter()
            .map(|(pat, rep)| (Regex::new(pat).expect("预处理规则正则非法"), rep))
            .collect()
    })
}

/// _merge_adjacent_flavor_tags 对等：合并相邻且属性相同的 flavor 标签
fn merge_adjacent_flavor_tags(text: &str) -> String {
    static FLAVOR_RE: OnceLock<Regex> = OnceLock::new();
    static ATTR_RE: OnceLock<Regex> = OnceLock::new();
    let flavor_re =
        FLAVOR_RE.get_or_init(|| Regex::new(r"(?s)<flavor([^>]*)>(.*?)</flavor>").unwrap());
    let attr_re = ATTR_RE.get_or_init(|| Regex::new(r#"(\w+)="([^"]*)""#).unwrap());

    let parse_attributes = |attr_string: &str| -> BTreeMap<String, String> {
        attr_re
            .captures_iter(attr_string)
            .map(|c| (c[1].to_string(), c[2].to_string()))
            .collect()
    };

    // merge_flavors 的单轮合并
    let merge_once = |text: &str| -> String {
        let matches: Vec<regex::Captures> = flavor_re.captures_iter(text).collect();
        if matches.len() < 2 {
            return text.to_string();
        }

        // 分组相邻且属性相同的 flavor 标签
        let mut merge_groups: Vec<Vec<usize>> = vec![];
        let mut current_group: Vec<usize> = vec![0];
        for i in 1..matches.len() {
            let prev = matches[i - 1].get(0).unwrap();
            let curr = matches[i].get(0).unwrap();
            let between = text[prev.end()..curr.start()].trim();
            if between.is_empty() {
                let prev_attrs = parse_attributes(matches[i - 1].get(1).unwrap().as_str());
                let curr_attrs = parse_attributes(matches[i].get(1).unwrap().as_str());
                if prev_attrs == curr_attrs {
                    current_group.push(i);
                    continue;
                }
            }
            // 属性不同或不相邻：开始新组
            if current_group.len() > 1 {
                merge_groups.push(std::mem::take(&mut current_group));
            }
            current_group = vec![i];
        }
        if current_group.len() > 1 {
            merge_groups.push(current_group);
        }
        if merge_groups.is_empty() {
            return text.to_string();
        }

        // 从后往前替换，避免索引偏移问题
        let mut result = text.to_string();
        for group in merge_groups.iter().rev() {
            let merged_content: Vec<&str> = group
                .iter()
                .map(|&i| matches[i].get(2).unwrap().as_str().trim())
                .filter(|s| !s.is_empty())
                .collect();
            let first = &matches[group[0]];
            let last = &matches[*group.last().unwrap()];
            let new_tag = format!(
                "<flavor{}>{}</flavor>",
                first.get(1).unwrap().as_str(),
                merged_content.join("\n")
            );
            let start = first.get(0).unwrap().start();
            let end = last.get(0).unwrap().end();
            result = format!("{}{}{}", &result[..start], new_tag, &result[end..]);
        }
        result
    };

    // 持续合并直到没有更多可合并的标签
    let mut current = text.to_string();
    loop {
        let next = merge_once(&current);
        if next == current {
            return current;
        }
        current = next;
    }
}

// ============================================
// 透明度与特效
// ============================================

/// _sanitize_opacity 对等：限定 0-100
pub(crate) fn sanitize_opacity(opacity: i64) -> i64 {
    opacity.clamp(0, 100)
}

/// _prepare_effects 对等：仅保留字典项并拷贝
pub(crate) fn prepare_effects(effects: &Option<Vec<Value>>) -> Vec<Value> {
    match effects {
        Some(list) => list.iter().filter(|v| v.is_object()).cloned().collect(),
        None => vec![],
    }
}

/// _compose_effects 对等：基础特效归一化颜色 + 旧式描边转 stroke 特效插入头部
pub(crate) fn compose_effects(
    base_effects: &[Value],
    border_width: i64,
    border_color: Option<&ColorSpec>,
) -> Vec<Value> {
    let mut effects_list = vec![];
    for effect in base_effects {
        let mut cfg = effect.clone();
        if let Some(obj) = cfg.as_object_mut() {
            if let Some(color) = obj.get("color") {
                let rgb = normalize_color_value(color);
                obj.insert("color".into(), json!([rgb[0], rgb[1], rgb[2]]));
            }
        }
        effects_list.push(cfg);
    }
    if border_width > 0 {
        // border_color 为 None 时取黑色（or "#000000" 语义）
        let v = match border_color {
            Some(c) => normalize_color(c),
            None => vec![0, 0, 0],
        };
        effects_list.insert(
            0,
            json!({
                "type": "stroke",
                "size": border_width.max(1),
                "opacity": 100,
                "color": [v[0], v[1], v[2]],
            }),
        );
    }
    effects_list
}

/// _use_enhanced_draw 对等：仅在存在透明度/特效需求时启用 EnhancedDraw
fn use_enhanced_draw(options: &DrawOptions) -> bool {
    let has_effects = options.effects.as_ref().map(|e| !e.is_empty()).unwrap_or(false);
    has_effects || options.opacity != 100
}

// ============================================
// 落笔工具（ImageDraw.text 链对等）
// ============================================

/// 文本批渲染条目（text_batch 的 (position, text, font, fill) 展开）
struct BatchTextItem {
    x: f64,
    y: f64,
    text: String,
    font_ref: usize,
    fill: Vec<u8>,
}

/// Paste.c fill_mask_L 非 RGBA 分支（RGB 模式图）：四通道统一 BLEND
fn fill_mask_blend(layer: &mut image::RgbaImage, mask: &GrayImage, ink: [u8; 4], x: i64, y: i64) {
    let (lw, lh) = (layer.width() as i64, layer.height() as i64);
    let (mw, mh) = (mask.width() as i64, mask.height() as i64);
    let dx0 = x.max(0);
    let dy0 = y.max(0);
    let dx1 = (x + mw).min(lw);
    let dy1 = (y + mh).min(lh);
    if dx0 >= dx1 || dy0 >= dy1 {
        return;
    }
    for dy in dy0..dy1 {
        for dx in dx0..dx1 {
            let mv = mask.get_pixel((dx - x) as u32, (dy - y) as u32)[0];
            let p = layer.get_pixel_mut(dx as u32, dy as u32);
            for c in 0..4 {
                p[c] = compose::blend(mv, p[c], ink[c]);
            }
        }
    }
}

/// ImageDraw 位图落笔：RGBA 模式走 fill_mask_L 的 RGBA 分支（alpha=0 特判），
/// RGB 模式走统一 BLEND（alpha 恒 255 不受影响）
fn draw_bitmap_on_pil(img: &mut PilImage, mask: &GrayImage, ink: [u8; 4], x: i64, y: i64) {
    match img.mode {
        ImageMode::Rgba => effects::fill_mask_l(&mut img.pixels, mask, ink, x, y),
        ImageMode::Rgb => fill_mask_blend(&mut img.pixels, mask, ink, x, y),
    }
}

/// ImageDraw.text 坐标拆分：int() 向零截断 + math.modf 小数部分
pub(crate) fn split_coord(v: f64) -> (i64, f64) {
    (v as i64, v - v.trunc())
}

/// ImageDraw.text 快速路径对等：栅格化 + 位图落笔
fn pil_draw_text(
    font_manager: &FontManager,
    img: &mut PilImage,
    x: f64,
    y: f64,
    text: &str,
    font_ref: usize,
    ink: [u8; 4],
) -> Result<()> {
    let (ix, fx) = split_coord(x);
    let (iy, fy) = split_coord(y);
    let font = font_manager.font(font_ref);
    let (mask, xo, yo) = font.render_mask(text, fx, fy)?;
    draw_bitmap_on_pil(img, &mask, ink, ix + xo, iy + yo);
    Ok(())
}

/// EnhancedDraw.text_batch 对等（单组：调用方保证 opacity/effects 恒定）。
/// 特效用合并蒙版只计算一次；文字层逐条按各自颜色落笔。
fn render_text_batch(
    font_manager: &FontManager,
    img: &mut PilImage,
    items: &[BatchTextItem],
    opacity: i64,
    effects_list: &[Effect],
) -> Result<()> {
    if items.is_empty() {
        return Ok(());
    }
    let (w, h) = img.pixels.dimensions();
    // 合并蒙版（mask_draw.text(pos, text, fill=255) 的累积语义）
    let mut merged = GrayImage::new(w, h);
    let mut rendered: Vec<(GrayImage, i64, i64)> = vec![];
    for it in items {
        let (ix, fx) = split_coord(it.x);
        let (iy, fy) = split_coord(it.y);
        let font = font_manager.font(it.font_ref);
        let (mask, xo, yo) = font.render_mask(&it.text, fx, fy)?;
        effects::fill_mask_l_gray(&mut merged, &mask, 255, ix + xo, iy + yo);
        rendered.push((mask, ix + xo, iy + yo));
    }

    let mut drawer = EnhancedDraw::new(img.pixels.clone());
    drawer.apply_effects(&merged, effects_list);
    for (it, (mask, x, y)) in items.iter().zip(&rendered) {
        drawer.draw_text_mask(mask, &it.fill, opacity, *x, *y);
    }
    // self.image.paste(result, (0, 0))：整图覆盖，RGB 模式丢 alpha
    img.pixels = drawer.get_image();
    if img.mode == ImageMode::Rgb {
        for p in img.pixels.pixels_mut() {
            p[3] = 255;
        }
    }
    Ok(())
}

/// ImageDraw.line 对等：width<=1 走 line32+终点补画，否则宽线扫描
fn pil_draw_line(img: &mut PilImage, seg: ((i64, i64), (i64, i64)), ink: [u8; 4], width: i64) {
    let ((x0, y0), (x1, y1)) = seg;
    compose::draw_wide_line(
        &mut img.pixels,
        x0 as i32,
        y0 as i32,
        x1 as i32,
        y1 as i32,
        ink,
        width as i32,
    );
}

/// Image.paste 对等（内嵌图片落版）：RGBA 源带自身 alpha 蒙版，其余整块覆盖
fn pil_paste_image(dst: &mut PilImage, src: &PilImage, x: i64, y: i64) {
    if src.mode == ImageMode::Rgba {
        // paste(img, (x,y), img)：蒙版取源图 alpha；RGB 目标先丢源 alpha 通道
        let mut mask = GrayImage::new(src.pixels.width(), src.pixels.height());
        for (m, p) in mask.pixels_mut().zip(src.pixels.pixels()) {
            m[0] = p[3];
        }
        if dst.mode == ImageMode::Rgb {
            let mut fg = src.pixels.clone();
            for p in fg.pixels_mut() {
                p[3] = 255;
            }
            compose::paste_masked_l(&mut dst.pixels, &fg, &mask, x, y);
        } else {
            compose::paste_masked_l(&mut dst.pixels, &src.pixels, &mask, x, y);
        }
    } else {
        compose::paste_overwrite(&mut dst.pixels, &src.pixels, x, y);
        if dst.mode == ImageMode::Rgb {
            for p in dst.pixels.pixels_mut() {
                p[3] = 255;
            }
        }
    }
}

// ============================================
// 内嵌图片标签（ImageTag 对等）
// ============================================

/// ImageTag.get_image_object 对等：按 width/height 属性或字号缩放
fn image_tag_to_object(
    item: &ParsedItem,
    image_manager: &ImageManager,
    font_size: i64,
    images: &mut Vec<PilImage>,
) -> ImageObject {
    let src = item.attributes.get("src").map(|s| s.as_str()).unwrap_or("");
    let original = image_manager.get_image_by_src(src);
    let offset_y: i64 =
        item.attributes.get("offset").and_then(|s| s.parse().ok()).unwrap_or(0);

    let (orig_w, orig_h) = original.pixels.dimensions();
    let (orig_w, orig_h) = (orig_w as i64, orig_h as i64);
    let parse_dim = |key: &str| -> Option<i64> {
        item.attributes.get(key).filter(|s| !s.is_empty()).and_then(|s| s.parse().ok())
    };
    let target_width = parse_dim("width");
    let target_height = parse_dim("height");

    let (new_width, new_height) = match (target_width, target_height) {
        // 情况1: 两个尺寸都存在，强制拉伸
        (Some(w), Some(h)) => (w, h),
        // 情况2: 只有 width，按比例缩放
        (Some(w), None) => {
            let ratio = w as f64 / orig_w as f64;
            (w, (orig_h as f64 * ratio) as i64)
        }
        // 情况3: 只有 height，按比例缩放
        (None, Some(h)) => {
            let ratio = h as f64 / orig_h as f64;
            ((orig_w as f64 * ratio) as i64, h)
        }
        // 情况4: 都不存在，按 font_size 高度缩放
        (None, None) => {
            let ratio = font_size as f64 / orig_h as f64;
            ((orig_w as f64 * ratio) as i64, font_size)
        }
    };

    let resized = PilImage {
        mode: original.mode,
        pixels: compose::resize(
            &original.pixels,
            new_width.max(0) as u32,
            new_height.max(0) as u32,
            compose::ResampleFilter::Lanczos,
        ),
    };
    let image_ref = images.len();
    images.push(resized);
    ImageObject { image_ref, height: new_height, width: new_width, offset_x: 0, offset_y }
}

// ============================================
// 富文本渲染器
// ============================================

/// 分栏布局收集器状态
struct ColumnInfo {
    current_col: usize,
    in_col: bool,
    skip_leading_br: bool,
}

pub struct RichTextRenderer<'a> {
    pub font_manager: &'a mut FontManager,
    pub image_manager: &'a ImageManager,
    pub image: &'a mut PilImage,
    parser: RichTextParser,
    pub default_fonts: DefaultFonts,
    line_spacing_multiplier: f64,
}

impl<'a> RichTextRenderer<'a> {
    pub fn new(
        font_manager: &'a mut FontManager,
        image_manager: &'a ImageManager,
        image: &'a mut PilImage,
        lang: &str,
    ) -> Self {
        let default_fonts = DefaultFonts {
            regular: font_manager.get_lang_font("正文字体").name,
            bold: font_manager.get_lang_font("加粗字体").name,
            italic: font_manager.get_lang_font("风味文本字体").name,
            trait_: font_manager.get_lang_font("特性字体").name,
        };
        let line_spacing_multiplier = if lang == "zh" || lang == "zh-CHT" { 1.2 } else { 1.1 };
        RichTextRenderer {
            font_manager,
            image_manager,
            image,
            parser: RichTextParser::new(),
            default_fonts,
            line_spacing_multiplier,
        }
    }

    /// 当前语言是否中文系（运行时分支统一从 font_manager.lang 取，与旧实现一致）
    fn lang_is_zh(&self) -> bool {
        matches!(self.font_manager.lang.as_deref(), Some("zh") | Some("zh-CHT"))
    }

    /// _preprocess_text 对等
    pub fn preprocess_text(&self, text: &str) -> String {
        let mut processed = merge_adjacent_flavor_tags(text);
        for (re, rep) in preprocessing_rules() {
            processed = re.replace_all(&processed, rep.as_str()).into_owned();
        }
        processed
    }

    /// _get_text_box 对等：经 FontManager 计算文本盒
    fn get_text_box(&self, text: &str, font_ref: Option<usize>) -> (i64, i64) {
        match font_ref {
            Some(r) => self.font_manager.get_text_box(text, r),
            None => (0, 0),
        }
    }

    /// find_best_fit_font_size 对等：二分查找能容纳全部文本的最大字号。
    /// 返回 (布局好的 VirtualTextBox, 内嵌图片表)。text 须已预处理。
    pub fn find_best_fit_font_size(
        &mut self,
        text: &str,
        polygon_vertices: &[(f64, f64)],
        padding: i64,
        options: &DrawOptions,
        min_font_size: i64,
    ) -> Result<Option<(VirtualTextBox, Vec<PilImage>)>> {
        let mut low = min_font_size;
        let mut high = options.font_size;
        let mut best: Option<(VirtualTextBox, Vec<PilImage>)> = None;

        // 解析结果与字号无关，提到二分外（旧实现每轮重复解析，结果相同）
        let lang = self.font_manager.lang.clone().unwrap_or_else(|| "zh".into());
        let parsed_items = self.parser.parse(text, &lang);

        while low <= high {
            let mid_size = (low + high) / 2;
            if mid_size == 0 {
                break;
            }
            let (fits, vbox, images) = self.try_render_with_font_size(
                &parsed_items,
                polygon_vertices,
                padding,
                options,
                mid_size,
            )?;
            if fits {
                best = vbox.map(|v| (v, images));
                low = mid_size + 1;
            } else {
                high = mid_size - 1;
            }
        }
        Ok(best)
    }

    /// _try_render_with_font_size 对等：测试给定字号能否容纳全部文本
    fn try_render_with_font_size(
        &mut self,
        parsed_items: &[ParsedItem],
        polygon_vertices: &[(f64, f64)],
        padding: i64,
        base_options: &DrawOptions,
        size_to_test: i64,
    ) -> Result<(bool, Option<VirtualTextBox>, Vec<PilImage>)> {
        // 行高：中文系与西文有不同的小字号补偿表
        let line_height = if self.lang_is_zh() {
            if size_to_test < 27 && self.line_spacing_multiplier > 1.05 {
                (size_to_test as f64 * 1.05) as i64
            } else if size_to_test < 29 && self.line_spacing_multiplier > 1.1 {
                (size_to_test as f64 * 1.1) as i64
            } else if size_to_test < 32 && self.line_spacing_multiplier > 1.15 {
                (size_to_test as f64 * 1.15) as i64
            } else {
                (size_to_test as f64 * self.line_spacing_multiplier) as i64
            }
        } else {
            let offsize = 2;
            if size_to_test < (25 + offsize) && self.line_spacing_multiplier > 0.98 {
                (size_to_test as f64 * 0.98) as i64
            } else if size_to_test < (27 + offsize) && self.line_spacing_multiplier > 1.0 {
                size_to_test
            } else if size_to_test < (29 + offsize) && self.line_spacing_multiplier > 1.05 {
                (size_to_test as f64 * 1.05) as i64
            } else {
                (size_to_test as f64 * self.line_spacing_multiplier) as i64
            }
        };

        let mut vbox = VirtualTextBox::new(polygon_vertices.to_vec(), line_height, padding, None);
        let mut images: Vec<PilImage> = vec![];

        let Some(base_ref) = self.font_manager.get_font(&base_options.font_name, size_to_test)
        else {
            // 字体加载失败：except 分支
            return Ok((false, None, images));
        };
        let mut font_stack = FontStack::new(FontHandle {
            font_ref: base_ref,
            name: base_options.font_name.clone(),
            size: size_to_test,
        });
        let mut html_tag_stack = HtmlTagStack::new("body");
        let simfang_font = self.font_manager.get_font("simfang", size_to_test);

        // 字体偏移量（font 标签的持续状态）
        let mut font_offset_y: i64 = 0;
        let mut font_addsize: i64 = 0;
        let mut size_relative: i64 = 0;

        // push 缓存（西文按词缓冲）
        let mut push_cache: Vec<DrawObject> = vec![];

        // 分栏布局收集器
        let mut column_info: Option<ColumnInfo> = None;
        let mut skip_br_after_column = false;

        // 预扫描 column 标签内 col 子标签的 weight 列表
        let scan_column_weights = |start_index: usize| -> Vec<i64> {
            let mut weights = vec![];
            let mut depth = 0i64;
            for item in &parsed_items[start_index..] {
                match item.tag.as_str() {
                    "column" => depth += 1,
                    "/column" => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    "col" if depth == 1 => {
                        let weight = item
                            .attributes
                            .get("weight")
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(1);
                        weights.push(weight);
                    }
                    _ => {}
                }
            }
            weights
        };

        // pop_cache 闭包对等
        fn pop_cache(vbox: &mut VirtualTextBox, cache: &mut Vec<DrawObject>) -> bool {
            if !cache.is_empty() {
                let items = std::mem::take(cache);
                vbox.push_array(items)
            } else {
                true
            }
        }

        let lang_is_zh = self.lang_is_zh();

        for (item_index, item) in parsed_items.iter().enumerate() {
            let mut success = true;

            // column 模式下不在 col 内部时，忽略内容类标签
            if let Some(info) = &column_info {
                if !info.in_col
                    && !matches!(item.tag.as_str(), "col" | "/col" | "/column" | "column")
                {
                    continue;
                }
            }

            match item.tag.as_str() {
                "text" => {
                    let top = font_stack.top().clone();
                    let font_name = top.name.as_str();

                    // 特殊字体偏移为覆盖语义（命中分支时丢弃 font_offset_y）
                    let mut offset_y = font_offset_y;
                    if font_name == "方正舒体" {
                        offset_y = -2;
                    } else if font_name == "SourceHanSansSC-Regular" {
                        offset_y = -9;
                    } else if font_name == "arkham-icons" && !lang_is_zh {
                        offset_y = -((size_to_test as f64 * 0.112) as i64);
                    } else if font_name == "江城斜宋体" {
                        offset_y = -9;
                    }

                    if item.ttype == TextType::Other {
                        // 一个一个 push（失败不中断循环，照抄旧实现）
                        for ch in item.content.chars() {
                            let s = ch.to_string();
                            let mut char_offset_x: i64 = 0;
                            let (mut text_width, text_height) = if font_name == "simfang-Italic" {
                                // 使用仿宋计算字体
                                let (w, h) = self.get_text_box(&s, simfang_font);
                                ((w as f64 * 0.95) as i64, h)
                            } else {
                                self.get_text_box(&s, Some(top.font_ref))
                            };
                            if ch == '﹒' {
                                text_width = (text_width as f64 * 0.5) as i64;
                                char_offset_x = -((text_width as f64 * 0.5) as i64);
                            }
                            let mut obj = TextObject::new(
                                s,
                                font_name,
                                (top.size + font_addsize) as f64,
                                text_height,
                                text_width,
                                base_options.font_color.to_color_string(),
                            );
                            obj.offset_x = char_offset_x;
                            obj.offset_y = offset_y;
                            obj.font_ref = top.font_ref;
                            success = vbox.push(DrawObject::Text(obj));
                        }
                    } else {
                        let (w, h) = self.get_text_box(&item.content, Some(top.font_ref));
                        let mut obj = TextObject::new(
                            item.content.clone(),
                            font_name,
                            top.size as f64,
                            h,
                            w,
                            base_options.font_color.to_color_string(),
                        );
                        obj.offset_y = offset_y;
                        obj.font_ref = top.font_ref;
                        if lang_is_zh {
                            vbox.push(DrawObject::Text(obj));
                        } else if item.content == " " {
                            // 释放缓存
                            success = pop_cache(&mut vbox, &mut push_cache);
                            success = success && vbox.push(DrawObject::Text(obj));
                        } else {
                            // 暂存
                            push_cache.push(DrawObject::Text(obj));
                        }
                    }
                }
                "nbsp" => {
                    // 不断行空格
                    let top = font_stack.top().clone();
                    let (w, h) = self.get_text_box(" ", Some(top.font_ref));
                    let mut obj = TextObject::new(
                        " ",
                        top.name.clone(),
                        top.size as f64,
                        h,
                        w,
                        base_options.font_color.to_color_string(),
                    );
                    obj.font_ref = top.font_ref;
                    push_cache.push(DrawObject::Text(obj));
                }
                "br" => {
                    // 忽略 /column 后紧跟的换行
                    if skip_br_after_column {
                        skip_br_after_column = false;
                        continue;
                    }
                    // col 内部忽略开头与结尾的换行
                    if let Some(info) = &mut column_info {
                        if info.in_col {
                            if info.skip_leading_br {
                                info.skip_leading_br = false;
                                continue;
                            }
                            if let Some(next) = parsed_items.get(item_index + 1) {
                                if next.tag == "/col" {
                                    continue;
                                }
                            }
                        }
                    }
                    success = pop_cache(&mut vbox, &mut push_cache);
                    if html_tag_stack.top() == "body" {
                        success = success && vbox.new_paragraph(None);
                    } else {
                        success = success && vbox.newline();
                    }
                }
                "par" => {
                    pop_cache(&mut vbox, &mut push_cache);
                    success = vbox.new_paragraph(None);
                }
                "img" => {
                    let obj =
                        image_tag_to_object(item, self.image_manager, size_to_test, &mut images);
                    success = vbox.push(DrawObject::Image(obj));
                }
                "font" => {
                    let raw_name = item
                        .attributes
                        .get("name")
                        .cloned()
                        .unwrap_or_else(|| base_options.font_name.clone());
                    font_offset_y =
                        item.attributes.get("offset").and_then(|s| s.parse().ok()).unwrap_or(0);
                    font_addsize =
                        item.attributes.get("addsize").and_then(|s| s.parse().ok()).unwrap_or(0);
                    let font_name = self.font_manager.get_lang_font(&raw_name).name;
                    let size = size_to_test + font_addsize + size_relative;
                    let font_ref = self
                        .font_manager
                        .get_font(&font_name, size)
                        .with_context(|| format!("字体加载失败: {font_name}"))?;
                    font_stack.push(FontHandle { font_ref, name: font_name, size });
                }
                "size" => {
                    size_relative =
                        item.attributes.get("relative").and_then(|s| s.parse().ok()).unwrap_or(0);
                    let font_name = font_stack.top().name.clone();
                    // 弹出当前字体，压入相对字号字体
                    font_stack.pop();
                    let size = size_to_test + font_addsize + size_relative;
                    let font_ref = self
                        .font_manager
                        .get_font(&font_name, size)
                        .with_context(|| format!("字体加载失败: {font_name}"))?;
                    font_stack.push(FontHandle { font_ref, name: font_name, size });
                }
                "b" => {
                    let name = self.default_fonts.bold.clone();
                    let font_ref = self
                        .font_manager
                        .get_font(&name, size_to_test)
                        .with_context(|| format!("字体加载失败: {name}"))?;
                    font_stack.push(FontHandle { font_ref, name, size: size_to_test });
                }
                "i" => {
                    let name = self.default_fonts.italic.clone();
                    let font_ref = self
                        .font_manager
                        .get_font(&name, size_to_test)
                        .with_context(|| format!("字体加载失败: {name}"))?;
                    font_stack.push(FontHandle { font_ref, name, size: size_to_test });
                }
                "trait" => {
                    let name = self.default_fonts.trait_.clone();
                    let font_ref = self
                        .font_manager
                        .get_font(&name, size_to_test)
                        .with_context(|| format!("字体加载失败: {name}"))?;
                    font_stack.push(FontHandle { font_ref, name, size: size_to_test });
                }
                "hr" => {
                    vbox.draw_line_to_end("center");
                }
                "p" => {
                    html_tag_stack.push("p");
                }
                "/p" => {
                    success = pop_cache(&mut vbox, &mut push_cache);
                    html_tag_stack.pop();
                }
                "center" => {
                    vbox.set_line_center();
                }
                "/center" => {
                    vbox.cancel_line_center();
                }
                "right" => {
                    vbox.set_line_right();
                }
                "/right" => {
                    vbox.cancel_line_right();
                }
                "flavor" => {
                    html_tag_stack.push("flavor");
                    // 是否添加引用线
                    if item.attributes.get("quote").map(|s| s.as_str()) == Some("true") {
                        vbox.set_guide_lines();
                    }
                    // 是否响应布局
                    if item.attributes.get("flex").map(|s| s.as_str()).unwrap_or("true") == "true"
                    {
                        vbox.add_flex();
                    }
                    let flavor_font_size = (size_to_test - 2).max(1);
                    let name = self.default_fonts.italic.clone();
                    let font_ref = self
                        .font_manager
                        .get_font(&name, flavor_font_size)
                        .with_context(|| format!("字体加载失败: {name}"))?;
                    font_stack.push(FontHandle { font_ref, name, size: flavor_font_size });
                    let padding_attr = item
                        .attributes
                        .get("padding")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(15);
                    vbox.set_line_padding(padding_attr);
                    // 是否居中
                    match item.attributes.get("align").map(|s| s.as_str()).unwrap_or("center") {
                        "center" => vbox.set_line_center(),
                        "right" => vbox.set_line_right(),
                        _ => {}
                    }
                }
                "/font" => {
                    font_offset_y = 0;
                    font_addsize = 0;
                    font_stack.pop();
                }
                "/b" | "/i" | "/trait" => {
                    font_stack.pop();
                }
                "/flavor" => {
                    success = pop_cache(&mut vbox, &mut push_cache);
                    html_tag_stack.pop();
                    font_stack.pop();
                    vbox.cancel_line_padding();
                    vbox.cancel_line_center();
                    vbox.cancel_line_right();
                    vbox.cancel_guide_lines();
                }
                "/iblock" => {
                    success = pop_cache(&mut vbox, &mut push_cache);
                    html_tag_stack.pop();
                    vbox.cancel_hanging_indent();
                }
                "/column" => {
                    // 结束分栏布局
                    success = pop_cache(&mut vbox, &mut push_cache);
                    html_tag_stack.pop();
                    success = success && vbox.finalize_column_layout();
                    skip_br_after_column = true;
                    column_info = None;
                    if !success {
                        break;
                    }
                }
                "/col" => {
                    success = pop_cache(&mut vbox, &mut push_cache);
                    html_tag_stack.pop();
                    if let Some(info) = &mut column_info {
                        info.in_col = false;
                    }
                }
                "flex" => {
                    vbox.add_flex();
                }
                "iblock" => {
                    // 图标块：渲染图标 + 间距，设置悬挂缩进
                    let icon_name = item.attributes.get("icon").map(|s| s.as_str()).unwrap_or("");
                    // gap 解析失败时取 0（旧实现 except 分支），缺省 '5'
                    let gap: i64 = item
                        .attributes
                        .get("gap")
                        .map(|s| s.as_str())
                        .unwrap_or("5")
                        .parse()
                        .unwrap_or(0);

                    if let Some((icon_char, icon_font_name)) = iblock_icon(icon_name) {
                        let icon_ref = self
                            .font_manager
                            .get_font(icon_font_name, size_to_test)
                            .with_context(|| format!("字体加载失败: {icon_font_name}"))?;
                        let icon_str = icon_char.to_string();
                        let (icon_width, icon_height) =
                            self.get_text_box(&icon_str, Some(icon_ref));

                        // 图标垂直偏移（与普通 arkham-icons 一致）
                        let icon_offset_y = if icon_font_name == "arkham-icons" && !lang_is_zh {
                            -((size_to_test as f64 * 0.112) as i64)
                        } else {
                            0
                        };

                        let mut icon_obj = TextObject::new(
                            icon_str,
                            icon_font_name,
                            size_to_test as f64,
                            icon_height,
                            icon_width,
                            base_options.font_color.to_color_string(),
                        );
                        icon_obj.offset_y = icon_offset_y;
                        icon_obj.font_ref = icon_ref;
                        success = vbox.push(DrawObject::Text(icon_obj));

                        // 第一行添加实际间距
                        if gap > 0 {
                            success = success && vbox.add_horizontal_space(gap);
                        }
                        // 悬挂缩进 = 图标宽度 + 间距
                        vbox.set_hanging_indent(icon_width + gap);
                    } else if gap > 0 {
                        // 未知图标名称，仅设置间距作为缩进
                        vbox.set_hanging_indent(gap);
                    }
                    html_tag_stack.push("iblock");
                }
                "column" => {
                    let column_gap: i64 = item
                        .attributes
                        .get("gap")
                        .map(|s| s.as_str())
                        .unwrap_or("0")
                        .parse()
                        .unwrap_or(0);
                    let mut column_weights = scan_column_weights(item_index);
                    if column_weights.is_empty() {
                        column_weights = vec![1];
                    }
                    success = vbox.start_column_layout(&column_weights, column_gap);
                    if !success {
                        break;
                    }
                    column_info =
                        Some(ColumnInfo { current_col: 0, in_col: false, skip_leading_br: false });
                    html_tag_stack.push("column");
                }
                "col" => {
                    let Some(info) = &mut column_info else {
                        // col 出现在 column 外部，忽略
                        continue;
                    };
                    if info.current_col == 0 {
                        // 第一个 col：分栏已在 column 中启动
                        info.current_col = 1;
                    } else {
                        success = vbox.switch_to_next_column();
                        info.current_col += 1;
                        if !success {
                            break;
                        }
                    }
                    info.in_col = true;
                    info.skip_leading_br = true;
                    html_tag_stack.push("col");
                }
                _ => {}
            }

            if !success {
                return Ok((false, None, images));
            }
        }

        if !pop_cache(&mut vbox, &mut push_cache) {
            return Ok((false, None, images));
        }
        Ok((true, Some(vbox), images))
    }

    /// draw_complex_text 对等：在多边形区域内绘制复杂文本，自动寻找最佳字号
    pub fn draw_complex_text(
        &mut self,
        text: &str,
        polygon_vertices: &[(f64, f64)],
        padding: i64,
        options: &DrawOptions,
        ignore_silence: bool,
    ) -> Result<(Vec<RenderItem>, Vec<PilImage>)> {
        let text = self.preprocess_text(text);

        let best = self.find_best_fit_font_size(&text, polygon_vertices, padding, options, 8)?;
        let Some((mut vbox, images)) = best else {
            // 文本内容过多，最小字号也无法容纳：旧实现仅打印并返回
            return Ok((vec![], vec![]));
        };

        let mut render_list = vbox.get_render_list();
        for item in render_list.iter_mut() {
            if let DrawObject::Text(obj) = &mut item.obj {
                obj.opacity = options.opacity;
                obj.effects = options.effects.clone();
            }
        }

        // 辅助线与 <hr> 线条（不受 silence 限制，与旧实现一致）
        let line_ink = getink(&options.font_color);
        for segment in vbox.get_guide_line_segments().to_vec() {
            pil_draw_line(self.image, segment, line_ink, 2);
        }
        for segment in vbox.get_drawn_lines().to_vec() {
            pil_draw_line(self.image, segment, line_ink, 2);
        }

        let silence = self.font_manager.silence;
        let use_enhanced = (!silence || ignore_silence) && use_enhanced_draw(options);

        if !silence || ignore_silence {
            let text_opacity = sanitize_opacity(options.opacity);
            let composed_effects: Vec<Effect> = if use_enhanced {
                let base = prepare_effects(&options.effects);
                compose_effects(
                    &base,
                    if options.has_border { options.border_width } else { 0 },
                    Some(&options.border_color),
                )
                .iter()
                .map(Effect::from_config)
                .collect::<Result<_>>()?
            } else {
                vec![]
            };

            // 分离文本与图片项
            let mut text_items: Vec<BatchTextItem> = vec![];
            let mut fast_text_items: Vec<(f64, f64, String, usize, Vec<u8>)> = vec![];
            let mut image_items: Vec<(i64, i64, usize)> = vec![];

            for render_item in &render_list {
                match &render_item.obj {
                    DrawObject::Text(obj) => {
                        let x = (render_item.x + obj.offset_x) as f64;
                        let y = (render_item.y + obj.offset_y) as f64;
                        let fill = normalize_color_str(&obj.color);
                        if use_enhanced {
                            text_items.push(BatchTextItem {
                                x,
                                y,
                                text: obj.text.clone(),
                                font_ref: obj.font_ref,
                                fill,
                            });
                        } else {
                            fast_text_items.push((x, y, obj.text.clone(), obj.font_ref, fill));
                        }
                    }
                    DrawObject::Image(obj) => {
                        let x = render_item.x + obj.offset_x;
                        let y = render_item.y + obj.offset_y;
                        image_items.push((x, y, obj.image_ref));
                    }
                }
            }

            // 批量渲染文本
            if use_enhanced && !text_items.is_empty() {
                render_text_batch(
                    self.font_manager,
                    self.image,
                    &text_items,
                    text_opacity,
                    &composed_effects,
                )?;
            } else {
                for (x, y, t, font_ref, fill) in &fast_text_items {
                    if options.has_border {
                        self.draw_border_text(
                            *x,
                            *y,
                            t,
                            *font_ref,
                            &options.border_color,
                            options.border_width,
                        )?;
                    }
                    pil_draw_text(
                        self.font_manager,
                        self.image,
                        *x,
                        *y,
                        t,
                        *font_ref,
                        ink_from_vec(fill),
                    )?;
                }
            }

            // 绘制内嵌图片
            for (x, y, image_ref) in image_items {
                pil_paste_image(self.image, &images[image_ref], x, y);
            }
        }

        // 内嵌图片随渲染列表返回（导出文字层重绘需按 image_ref 取图）
        Ok((render_list, images))
    }

    /// _draw_border_text 对等：快速路径的旧式 8 方向描边
    fn draw_border_text(
        &mut self,
        x: f64,
        y: f64,
        text: &str,
        font_ref: usize,
        border_color: &ColorSpec,
        border_width: i64,
    ) -> Result<()> {
        if border_width <= 0 {
            return Ok(());
        }
        // border_color 为空字符串视为 falsy
        if matches!(border_color, ColorSpec::Str(s) if s.is_empty()) {
            return Ok(());
        }
        let fill = normalize_color(border_color);
        let ink = ink_from_vec(&fill);
        let offsets = [-border_width, 0, border_width];
        for dx in offsets {
            for dy in offsets {
                if dx == 0 && dy == 0 {
                    continue;
                }
                pil_draw_text(
                    self.font_manager,
                    self.image,
                    x + dx as f64,
                    y + dy as f64,
                    text,
                    font_ref,
                    ink,
                )?;
            }
        }
        Ok(())
    }

    /// draw_line 对等：单行 HTML 文本，支持水平/垂直、对齐、描边、下划线、贪心缩放
    #[allow(clippy::too_many_arguments)]
    pub fn draw_line(
        &mut self,
        text: &str,
        position: (i64, i64),
        alignment: TextAlignment,
        options: &DrawOptions,
        vertical: bool,
        vertical_line_spacing: f64,
        max_length: Option<i64>,
    ) -> Result<Vec<LineRenderItem>> {
        let text = self.preprocess_text(text);
        // 旧实现 parse(text) 用默认 lang='zh'（与渲染语言无关，照抄）
        let parsed_items = self.parser.parse(&text, "zh");

        // 贪心缩放：超过最大长度时逐步减小字号
        let mut final_font_size = options.font_size;
        let min_font_size = 8;
        let max_steps = 8;
        let mut steps_used = 0;

        let mut measured = self.build_line_segments(
            &parsed_items,
            options,
            vertical,
            vertical_line_spacing,
            final_font_size,
        )?;

        let exceeds = |m: &MeasuredLine| -> bool {
            match max_length {
                None => false,
                Some(limit) => {
                    if vertical {
                        m.total_height > limit
                    } else {
                        m.total_width > limit
                    }
                }
            }
        };

        while exceeds(&measured) && steps_used < max_steps && final_font_size > min_font_size {
            final_font_size -= 2;
            steps_used += 1;
            measured = self.build_line_segments(
                &parsed_items,
                options,
                vertical,
                vertical_line_spacing,
                final_font_size,
            )?;
        }

        let MeasuredLine { segments, total_width, total_height, max_height, max_width } = measured;
        let final_options = DrawOptions { font_size: final_font_size, ..options.clone() };

        // 起始位置（水平居中模式 y 是浮点：y - (font_size*0.8)//2）
        let (x, y) = (position.0, position.1);
        let (start_x, start_y): (i64, f64) = if vertical {
            match alignment {
                TextAlignment::Center => {
                    (x - py_floordiv(max_width, 2), (y - py_floordiv(total_height, 2)) as f64)
                }
                TextAlignment::Left => (x - py_floordiv(max_width, 2), (y - total_height) as f64),
                TextAlignment::Right => (x - py_floordiv(max_width, 2), y as f64),
            }
        } else {
            match alignment {
                TextAlignment::Center => (
                    x - py_floordiv(total_width, 2),
                    y as f64 - ((final_options.font_size as f64 * 0.8) / 2.0).floor(),
                ),
                TextAlignment::Left => (x, y as f64),
                TextAlignment::Right => (x - total_width, y as f64),
            }
        };

        // 第二遍：实际绘制，同时构建渲染项
        let mut current_x = start_x;
        let mut current_y = start_y as i64;
        let mut render_items: Vec<LineRenderItem> = vec![];
        let border_width = if final_options.has_border { final_options.border_width } else { 0 };
        let border_color: Option<&ColorSpec> =
            if final_options.has_border { Some(&final_options.border_color) } else { None };
        let silence = self.font_manager.silence;
        let use_enhanced = !silence && use_enhanced_draw(&final_options);
        let text_opacity = sanitize_opacity(final_options.opacity);
        let composed_effects: Vec<Effect> = if use_enhanced {
            let base = prepare_effects(&final_options.effects);
            compose_effects(&base, border_width, border_color)
                .iter()
                .map(Effect::from_config)
                .collect::<Result<_>>()?
        } else {
            vec![]
        };

        let mut text_items: Vec<BatchTextItem> = vec![];
        let mut fast_text_items: Vec<(f64, f64, String, usize, [u8; 4])> = vec![];

        if !silence {
            for segment in &segments {
                let mut text_obj = TextObject::new(
                    segment.text.clone(),
                    segment.font_name.clone(),
                    segment.font_size as f64,
                    segment.height,
                    segment.width,
                    final_options.font_color.to_color_string(),
                );
                text_obj.border_width = border_width;
                text_obj.border_color = border_color
                    .map(|c| c.to_color_string())
                    .unwrap_or_else(|| "#000000".into());
                text_obj.opacity = final_options.opacity;
                text_obj.effects = final_options.effects.clone();
                text_obj.offset_y = segment.offset_y;
                text_obj.font_ref = segment.font_ref;

                if vertical {
                    let char_x = start_x + py_floordiv(max_width - segment.width, 2);
                    let char_y = current_y;
                    render_items.push(LineRenderItem {
                        obj: text_obj,
                        x: char_x as f64,
                        y: char_y as f64,
                    });
                    if use_enhanced {
                        text_items.push(BatchTextItem {
                            x: char_x as f64,
                            y: char_y as f64,
                            text: segment.text.clone(),
                            font_ref: segment.font_ref,
                            fill: normalize_color(&final_options.font_color),
                        });
                    } else {
                        fast_text_items.push((
                            char_x as f64,
                            char_y as f64,
                            segment.text.clone(),
                            segment.font_ref,
                            getink(&final_options.font_color),
                        ));
                    }
                    current_y += segment.spaced_height;
                } else {
                    let mut offset_y: f64 = 0.0;
                    if segment.font_name == "SourceHanSansSC-Regular" {
                        offset_y = -(segment.font_size as f64 * 0.4);
                    }
                    offset_y += segment.offset_y as f64;

                    let draw_y = start_y + offset_y;
                    render_items.push(LineRenderItem { obj: text_obj, x: current_x as f64, y: draw_y });
                    if use_enhanced {
                        text_items.push(BatchTextItem {
                            x: current_x as f64,
                            y: draw_y,
                            text: segment.text.clone(),
                            font_ref: segment.font_ref,
                            fill: normalize_color(&final_options.font_color),
                        });
                    } else {
                        fast_text_items.push((
                            current_x as f64,
                            draw_y,
                            segment.text.clone(),
                            segment.font_ref,
                            getink(&final_options.font_color),
                        ));
                    }
                    current_x += segment.width;
                }
            }

            // 批量渲染
            if use_enhanced && !text_items.is_empty() {
                render_text_batch(
                    self.font_manager,
                    self.image,
                    &text_items,
                    text_opacity,
                    &composed_effects,
                )?;
            } else {
                for (fx, fy, t, font_ref, ink) in &fast_text_items {
                    if border_width > 0 {
                        if let Some(bc) = border_color {
                            let bc = bc.clone();
                            self.draw_border_text(*fx, *fy, t, *font_ref, &bc, border_width)?;
                        }
                    }
                    pil_draw_text(self.font_manager, self.image, *fx, *fy, t, *font_ref, *ink)?;
                }
            }
        }

        // 下划线（旧实现不受 silence 限制）
        if final_options.has_underline {
            let ink = getink(&final_options.font_color);
            if vertical {
                // 垂直模式：侧边双线
                let underline_x = start_x + max_width + 2;
                let x_offset = 12;
                pil_draw_line(
                    self.image,
                    (
                        (underline_x + x_offset, start_y as i64),
                        (underline_x + x_offset, start_y as i64 + total_height),
                    ),
                    ink,
                    1,
                );
                let x_offset = x_offset + 6;
                pil_draw_line(
                    self.image,
                    (
                        (underline_x + x_offset, start_y as i64),
                        (underline_x + x_offset, start_y as i64 + total_height),
                    ),
                    ink,
                    2,
                );
            } else {
                // 水平模式：双下划线
                let underline_y = start_y + (max_height + 2) as f64;
                let y_offset: i64 = if self.lang_is_zh() { 12 } else { 0 };
                let uy = underline_y as i64 + y_offset;
                pil_draw_line(self.image, ((start_x, uy), (start_x + total_width, uy)), ink, 1);
                let uy = underline_y as i64 + y_offset + 6;
                pil_draw_line(self.image, ((start_x, uy), (start_x + total_width, uy)), ink, 2);
            }
        }

        Ok(render_items)
    }

    /// build_segments_and_measure 对等：按测试字号构建渲染片段并测量
    fn build_line_segments(
        &mut self,
        parsed_items: &[ParsedItem],
        options: &DrawOptions,
        vertical: bool,
        vertical_line_spacing: f64,
        base_font_size: i64,
    ) -> Result<MeasuredLine> {
        let Some(base_ref) = self.font_manager.get_font(&options.font_name, base_font_size)
        else {
            // 字体加载失败：返回空测量
            return Ok(MeasuredLine::default());
        };
        let mut font_stack = FontStack::new(FontHandle {
            font_ref: base_ref,
            name: options.font_name.clone(),
            size: base_font_size,
        });

        let mut measured = MeasuredLine::default();
        let mut font_offset_y: i64 = 0;

        for item in parsed_items {
            match item.tag.as_str() {
                "text" => {
                    let top = font_stack.top().clone();
                    let per_char = item.ttype == TextType::Other
                        || (vertical && item.ttype == TextType::English);
                    let pieces: Vec<String> = if per_char {
                        item.content.chars().map(|c| c.to_string()).collect()
                    } else {
                        vec![item.content.clone()]
                    };
                    for piece in pieces {
                        let (c_w, c_h) = self.get_text_box(&piece, Some(top.font_ref));
                        let spaced_h =
                            if vertical { (c_h as f64 * vertical_line_spacing) as i64 } else { c_h };
                        measured.segments.push(LineSegment {
                            text: piece,
                            font_ref: top.font_ref,
                            font_name: top.name.clone(),
                            font_size: top.size,
                            width: c_w,
                            height: c_h,
                            spaced_height: spaced_h,
                            offset_y: font_offset_y,
                        });
                        if vertical {
                            measured.total_height += spaced_h;
                            measured.max_width = measured.max_width.max(c_w);
                        } else {
                            measured.total_width += c_w;
                            measured.max_height = measured.max_height.max(c_h);
                        }
                    }
                }
                "font" => {
                    let raw_name = item
                        .attributes
                        .get("name")
                        .cloned()
                        .unwrap_or_else(|| options.font_name.clone());
                    let f_name = self.font_manager.get_lang_font(&raw_name).name;
                    let f_add: i64 =
                        item.attributes.get("addsize").and_then(|s| s.parse().ok()).unwrap_or(0);
                    font_offset_y =
                        item.attributes.get("offset").and_then(|s| s.parse().ok()).unwrap_or(0);
                    // 字体切换失败仅打印不中断（照抄 try/except）
                    if let Some(font_ref) =
                        self.font_manager.get_font(&f_name, base_font_size + f_add)
                    {
                        font_stack.push(FontHandle {
                            font_ref,
                            name: f_name,
                            size: base_font_size + f_add,
                        });
                    }
                }
                "b" => {
                    let name = self.default_fonts.bold.clone();
                    if let Some(font_ref) = self.font_manager.get_font(&name, base_font_size) {
                        font_stack.push(FontHandle { font_ref, name, size: base_font_size });
                    }
                }
                "i" => {
                    let name = self.default_fonts.italic.clone();
                    if let Some(font_ref) = self.font_manager.get_font(&name, base_font_size) {
                        font_stack.push(FontHandle { font_ref, name, size: base_font_size });
                    }
                }
                "trait" => {
                    let name = self.default_fonts.trait_.clone();
                    if let Some(font_ref) = self.font_manager.get_font(&name, base_font_size) {
                        font_stack.push(FontHandle { font_ref, name, size: base_font_size });
                    }
                }
                t if t == "/font" || t == "/b" || t == "/i" || t == "/trait" => {
                    font_offset_y = 0;
                    font_stack.pop();
                }
                _ => {}
            }
        }
        Ok(measured)
    }
}

/// Python 整数地板除（操作数可能为负）
fn py_floordiv(a: i64, b: i64) -> i64 {
    a.div_euclid(b)
}

/// draw_line 的单段渲染片段
struct LineSegment {
    text: String,
    font_ref: usize,
    font_name: String,
    /// 字体创建字号（PIL font.size）
    font_size: i64,
    width: i64,
    height: i64,
    spaced_height: i64,
    offset_y: i64,
}

/// draw_line 的测量结果
#[derive(Default)]
struct MeasuredLine {
    segments: Vec<LineSegment>,
    total_width: i64,
    total_height: i64,
    max_height: i64,
    max_width: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::RgbaImage;
    use std::path::{Path, PathBuf};

    fn assets_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    fn fixtures_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rich_text")
    }

    /// 夹具 JSON 颜色 → ColorSpec（字符串或 3/4 分量数组）
    fn color_from_json(v: &Value) -> ColorSpec {
        match v {
            Value::String(s) => ColorSpec::Str(s.clone()),
            Value::Array(arr) if arr.len() == 4 => {
                let c = |i: usize| arr[i].as_i64().unwrap() as u8;
                ColorSpec::Rgba([c(0), c(1), c(2), c(3)])
            }
            Value::Array(arr) => {
                let c = |i: usize| arr[i].as_i64().unwrap() as u8;
                ColorSpec::Rgb([c(0), c(1), c(2)])
            }
            _ => ColorSpec::Str("#000000".into()),
        }
    }

    fn options_from_json(v: &Value) -> DrawOptions {
        let mut o = DrawOptions {
            font_name: v["font_name"].as_str().unwrap().to_string(),
            font_size: v["font_size"].as_i64().unwrap(),
            ..DrawOptions::default()
        };
        if let Some(c) = v.get("font_color") {
            o.font_color = color_from_json(c);
        }
        if let Some(b) = v.get("has_border") {
            o.has_border = b.as_bool().unwrap();
        }
        if let Some(c) = v.get("border_color") {
            o.border_color = color_from_json(c);
        }
        if let Some(w) = v.get("border_width") {
            o.border_width = w.as_i64().unwrap();
        }
        if let Some(u) = v.get("has_underline") {
            o.has_underline = u.as_bool().unwrap();
        }
        if let Some(op) = v.get("opacity") {
            o.opacity = op.as_i64().unwrap();
        }
        if let Some(e) = v.get("effects") {
            o.effects = Some(e.as_array().unwrap().clone());
        }
        o
    }

    fn canvas_from_json(v: &Value) -> PilImage {
        let w = v["width"].as_i64().unwrap() as u32;
        let h = v["height"].as_i64().unwrap() as u32;
        let color = v["color"].as_array().unwrap();
        let c = |i: usize| color.get(i).and_then(|x| x.as_i64()).unwrap_or(255) as u8;
        if v["mode"].as_str().unwrap() == "RGB" {
            PilImage::new_rgb(w, h, [c(0), c(1), c(2)])
        } else {
            PilImage {
                mode: ImageMode::Rgba,
                pixels: RgbaImage::from_pixel(w, h, image::Rgba([c(0), c(1), c(2), c(3)])),
            }
        }
    }

    /// 逐像素比对，差异时输出统计便于定位
    fn assert_image_eq(actual: &RgbaImage, expected: &RgbaImage, name: &str) {
        assert_eq!(actual.dimensions(), expected.dimensions(), "{name} 尺寸不一致");
        let mut diff = 0usize;
        let mut max_delta = 0i32;
        let mut first: Option<(u32, u32, [u8; 4], [u8; 4])> = None;
        for (x, y, pa) in actual.enumerate_pixels() {
            let pe = expected.get_pixel(x, y);
            if pa != pe {
                diff += 1;
                for c in 0..4 {
                    max_delta = max_delta.max((pa[c] as i32 - pe[c] as i32).abs());
                }
                if first.is_none() {
                    first = Some((x, y, pa.0, pe.0));
                }
            }
        }
        if diff != 0 {
            // 保存实际输出便于差异定位
            let _ = actual.save(format!("/tmp/rust_{name}.png"));
        }
        assert_eq!(
            diff, 0,
            "{name} 有 {diff} 个像素不一致，最大差 {max_delta}，首个差异 {first:?}"
        );
    }

    #[test]
    fn 富文本渲染夹具全部一致() {
        let cases_path = fixtures_dir().join("cases.json");
        let cases: Vec<Value> =
            serde_json::from_str(&std::fs::read_to_string(&cases_path).unwrap()).unwrap();
        assert!(!cases.is_empty());

        for case in &cases {
            let name = case["name"].as_str().unwrap();
            let lang = case["lang"].as_str().unwrap();
            let mut font_manager = FontManager::new(&assets_root(), lang);
            let image_manager = ImageManager::new(&assets_root());
            let mut image = canvas_from_json(&case["canvas"]);
            let options = options_from_json(&case["options"]);

            {
                let mut renderer =
                    RichTextRenderer::new(&mut font_manager, &image_manager, &mut image, lang);
                match case["kind"].as_str().unwrap() {
                    "complex" => {
                        let polygon: Vec<(f64, f64)> = case["polygon"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap()))
                            .collect();
                        renderer
                            .draw_complex_text(
                                case["text"].as_str().unwrap(),
                                &polygon,
                                case["padding"].as_i64().unwrap(),
                                &options,
                                false,
                            )
                            .unwrap_or_else(|e| panic!("{name} 渲染失败: {e}"));
                    }
                    "line" => {
                        let pos = case["position"].as_array().unwrap();
                        let alignment = match case["alignment"].as_str().unwrap() {
                            "left" => TextAlignment::Left,
                            "right" => TextAlignment::Right,
                            _ => TextAlignment::Center,
                        };
                        renderer
                            .draw_line(
                                case["text"].as_str().unwrap(),
                                (pos[0].as_i64().unwrap(), pos[1].as_i64().unwrap()),
                                alignment,
                                &options,
                                case.get("vertical").and_then(|v| v.as_bool()).unwrap_or(false),
                                case.get("vertical_line_spacing")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.2),
                                case.get("max_length").and_then(|v| v.as_i64()),
                            )
                            .unwrap_or_else(|e| panic!("{name} 渲染失败: {e}"));
                    }
                    other => panic!("未知夹具类型 {other}"),
                }
            }

            let expected = image::open(fixtures_dir().join(format!("{name}.png")))
                .unwrap()
                .to_rgba8();
            assert_image_eq(&image.pixels, &expected, name);
        }
    }
}
