//! 资源管理：逐行移植 ResourceManager.py 的 ImageManager / FontManager。
//!
//! 与旧实现的对应关系：
//! - load_filename_mapping / create_reverse_mapping ← 同名函数
//! - ImageManager：懒加载缓存、中英文键、@ 前缀工作区路径、缺图灰色占位
//! - FontManager：字体路径映射、语言配置（fonts/language_config.json）、多语言文案
//!
//! 差异说明：
//! - get_resource_path 的平台分支（Android/PyInstaller）不适用，资产根目录由调用方传入；
//! - 语言配置直接读资产内置 fonts/language_config.json（golden 生成环境即默认配置，
//!   不复制到用户配置目录）；
//! - get_font / get_text_box 依赖字形栅格化，在 raster 模块就绪后由其提供。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use image::RgbaImage;
use serde_json::Value;

// ============================================
// PIL 图像模式语义
// ============================================

/// PIL 模式标记：旧管线在 RGB/RGBA 上行为不同（如 paste 是否带蒙版）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageMode {
    Rgb,
    Rgba,
}

/// 携带 PIL 模式语义的图像（RGB 模式下 alpha 恒为 255）
#[derive(Debug, Clone)]
pub struct PilImage {
    pub mode: ImageMode,
    pub pixels: RgbaImage,
}

impl PilImage {
    pub fn new_rgb(width: u32, height: u32, color: [u8; 3]) -> Self {
        let px = image::Rgba([color[0], color[1], color[2], 255]);
        Self { mode: ImageMode::Rgb, pixels: RgbaImage::from_pixel(width, height, px) }
    }
}

// ============================================
// 文件名映射
// ============================================

/// load_filename_mapping 对等：读 fonts/filename_translation_mapping.json，
/// 失败时返回空映射
fn load_filename_mapping(assets_root: &Path) -> (HashMap<String, String>, HashMap<String, String>) {
    let path = assets_root.join("fonts/filename_translation_mapping.json");
    let parse = || -> Option<Value> {
        serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()
    };
    let section = |v: &Value, key: &str| -> HashMap<String, String> {
        v.get(key)
            .and_then(|s| s.as_object())
            .map(|o| {
                o.iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    };
    match parse() {
        Some(v) => (section(&v, "images"), section(&v, "fonts")),
        None => (HashMap::new(), HashMap::new()),
    }
}

/// 去扩展名（os.path.splitext 语义：取最后一个点之后为扩展名，隐藏文件除外）
fn file_stem_py(filename: &str) -> &str {
    match filename.rfind('.') {
        // 开头的点（如 .hidden）不算扩展名分隔符
        Some(0) | None => filename,
        Some(i) => &filename[..i],
    }
}

/// create_reverse_mapping 对等：中文键（无扩展名小写）与英文键都映射到英文文件名
fn create_reverse_mapping(forward: &HashMap<String, String>) -> HashMap<String, String> {
    let mut reverse = HashMap::new();
    for (chinese_filename, english_filename) in forward {
        reverse.insert(file_stem_py(chinese_filename).to_lowercase(), english_filename.clone());
        reverse.insert(file_stem_py(english_filename).to_lowercase(), english_filename.clone());
    }
    reverse
}

// ============================================
// ImageManager
// ============================================

/// 图像资源管理器：懒加载 + 中英文键名
pub struct ImageManager {
    /// 懒加载缓存：键 -> 内存图像
    image_map: HashMap<String, PilImage>,
    /// 中文键 -> 英文文件名
    name_mapping: HashMap<String, String>,
    /// 可用图片：英文键 -> 完整路径
    available_images: HashMap<String, PathBuf>,
    image_folder_path: PathBuf,
    working_directory: PathBuf,
}

const SUPPORTED_IMAGE_EXT: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "webp"];

impl ImageManager {
    /// assets_root 为资产根目录（含 images/ 与 fonts/ 子目录）
    pub fn new(assets_root: &Path) -> Self {
        let image_folder_path = assets_root.join("images");
        let (images_fwd, _) = load_filename_mapping(assets_root);
        let mut mgr = Self {
            image_map: HashMap::new(),
            name_mapping: create_reverse_mapping(&images_fwd),
            available_images: HashMap::new(),
            working_directory: image_folder_path.clone(),
            image_folder_path,
        };
        mgr.scan_available_images();
        mgr
    }

    pub fn set_working_directory(&mut self, directory_path: &Path) {
        self.working_directory = if directory_path.is_absolute() {
            directory_path.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(directory_path)
        };
    }

    pub fn get_working_directory(&self) -> &Path {
        &self.working_directory
    }

    /// 扫描图片目录建立键 -> 路径映射（不打开文件）
    fn scan_available_images(&mut self) {
        let Ok(entries) = std::fs::read_dir(&self.image_folder_path) else {
            return;
        };
        for entry in entries.flatten() {
            let filename = entry.file_name().to_string_lossy().to_string();
            let ext = match filename.rfind('.') {
                Some(i) if i > 0 => filename[i + 1..].to_lowercase(),
                _ => continue,
            };
            if !SUPPORTED_IMAGE_EXT.contains(&ext.as_str()) {
                continue;
            }
            let key = file_stem_py(&filename).to_lowercase();
            self.available_images.insert(key, entry.path());
        }
    }

    /// ImageManager.open 对等：模式不在 (RGB, RGBA) 时转 RGB（丢弃 alpha）
    fn open(path: &Path) -> Option<PilImage> {
        let dynimg = image::open(path).ok()?;
        // 资产实测仅 RGB/RGBA；其余模式按 PIL convert("RGB") 丢 alpha
        let mode = match dynimg.color() {
            image::ColorType::Rgba8 | image::ColorType::Rgba16 | image::ColorType::Rgba32F => {
                ImageMode::Rgba
            }
            _ => ImageMode::Rgb,
        };
        let pixels = match mode {
            ImageMode::Rgba => dynimg.to_rgba8(),
            ImageMode::Rgb => {
                let rgb = dynimg.to_rgb8();
                let mut out = RgbaImage::new(rgb.width(), rgb.height());
                for (o, p) in out.pixels_mut().zip(rgb.pixels()) {
                    *o = image::Rgba([p[0], p[1], p[2], 255]);
                }
                out
            }
        };
        Some(PilImage { mode, pixels })
    }

    /// get_image 对等：支持中英文键，懒加载缓存；找不到返回 None
    pub fn get_image(&mut self, image_name: &str) -> Option<&PilImage> {
        let key = image_name.to_lowercase();
        if self.image_map.contains_key(&key) {
            return self.image_map.get(&key);
        }

        // 英文键直查，否则经中文映射取英文文件名再查
        let file_path = self.available_images.get(&key).cloned().or_else(|| {
            let english_filename = self.name_mapping.get(&key)?;
            let english_key = file_stem_py(english_filename).to_lowercase();
            self.available_images.get(&english_key).cloned()
        })?;

        let img = Self::open(&file_path)?;
        self.image_map.insert(key.clone(), img);
        self.image_map.get(&key)
    }

    /// get_image_by_src 对等：@ 前缀为工作区相对路径；
    /// 模式不在 (RGB, RGBA) 时转 RGBA（保留 alpha）；缺图返回 20×20 灰色 RGB
    pub fn get_image_by_src(&self, src_path: &str) -> PilImage {
        let actual_path = if let Some(relative) = src_path.strip_prefix('@') {
            let mut p = self.working_directory.clone();
            for part in relative.replace('\\', "/").split('/').filter(|s| !s.is_empty()) {
                p.push(part);
            }
            p
        } else {
            let normalized = src_path.replace('\\', "/");
            let parts: Vec<&str> = normalized.split('/').filter(|p| !p.is_empty()).collect();
            if parts.is_empty() {
                PathBuf::from(src_path)
            } else {
                let mut p =
                    if normalized.starts_with('/') { PathBuf::from("/") } else { PathBuf::new() };
                for part in &parts {
                    p.push(part);
                }
                p
            }
        };

        if actual_path.exists() {
            if let Ok(dynimg) = image::open(&actual_path) {
                // 与 open() 不同：此入口把非 RGB/RGBA 模式转成 RGBA（保留 alpha）
                let mode = match dynimg.color() {
                    image::ColorType::Rgb8 | image::ColorType::Rgb16 | image::ColorType::Rgb32F => {
                        ImageMode::Rgb
                    }
                    _ => ImageMode::Rgba,
                };
                let pixels = dynimg.to_rgba8();
                return PilImage { mode, pixels };
            }
        }
        // 文件不存在或打开失败：默认 20×20 灰色矩形
        PilImage::new_rgb(20, 20, [128, 128, 128])
    }
}

// ============================================
// FontManager（语言配置与字体路径；字形度量由 raster 模块提供）
// ============================================

/// 字体信息配置（FontInfo dataclass）
#[derive(Debug, Clone, PartialEq)]
pub struct FontInfo {
    pub name: String,
    pub size_percent: f64,
    pub vertical_offset: i64,
}

impl FontInfo {
    fn from_json(v: &Value) -> Option<Self> {
        // dataclass FontInfo(**data)：name 必填，多余字段会抛 TypeError（调用方跳过该语言）
        let obj = v.as_object()?;
        for k in obj.keys() {
            if !matches!(k.as_str(), "name" | "size_percent" | "vertical_offset") {
                return None;
            }
        }
        Some(Self {
            name: obj.get("name")?.as_str()?.to_string(),
            size_percent: obj.get("size_percent").and_then(|x| x.as_f64()).unwrap_or(1.0),
            vertical_offset: obj.get("vertical_offset").and_then(|x| x.as_i64()).unwrap_or(0),
        })
    }
}

/// 语言字体配置（LanguageFonts dataclass）
#[derive(Debug, Clone)]
pub struct LanguageFonts {
    pub title: FontInfo,
    pub subtitle: FontInfo,
    pub card_type: FontInfo,
    pub trait_: FontInfo,
    pub bold: FontInfo,
    pub body: FontInfo,
    pub flavor: FontInfo,
    pub collection_info: FontInfo,
}

/// LanguageTexts dataclass 的字段名与默认值
const TEXT_FIELDS: &[(&str, &str)] = &[
    ("skill", "技能"),
    ("location", "地点"),
    ("event", "事件"),
    ("asset", "支援"),
    ("story", "剧情"),
    ("treachery", "诡计"),
    ("enemy", "敌人"),
    ("weakness", "弱点"),
    ("basic_weakness", "基础弱点"),
    ("deck_size", "牌库卡牌张数"),
    ("deck_options", "牌库构筑选项"),
    ("deck_requirements", "牌库构筑需求"),
    ("not_count", "不计入卡牌张数"),
    ("agenda", "密谋"),
    ("act", "场景"),
    ("resolution", "结局"),
    ("upgrades", "升级项"),
    ("victory", "胜利<X>。"),
    ("Illus", "Illus."),
    ("prey", "猎物"),
    ("spawn", "生成"),
    ("forced", "强制"),
    ("haunted", "闹鬼"),
    ("objective", "目标"),
    ("patrol", "巡逻"),
    ("revelation", "显现"),
];

/// 单一语言配置
#[derive(Debug, Clone)]
pub struct LanguageConfig {
    pub name: String,
    pub fonts: LanguageFonts,
    /// 文案：字段名 -> 文本（含默认值，JSON 覆盖）
    pub texts: HashMap<String, String>,
}

/// 字体管理器：字体路径映射 + 语言配置 + 多语言文案 + 字体对象缓存
pub struct FontManager {
    /// 英文键 -> 字体文件路径
    font_map: HashMap<String, PathBuf>,
    /// 中文键 -> 英文文件名
    name_mapping: HashMap<String, String>,
    font_folder: PathBuf,
    additional_font_folders: Vec<PathBuf>,
    /// 语言键 -> 配置（保持插入顺序，set_lang 回退用第一个）
    language_configs: Vec<(String, LanguageConfig)>,
    pub lang: Option<String>,
    pub silence: bool,
    /// FreeType 库句柄（懒初始化，全程复用）
    ft_library: Option<crate::raster::FtLibrary>,
    /// 字体对象池：font_ref（句柄）-> PilFont。
    /// Python 版缓存有 top-N 淘汰策略，但淘汰只影响性能不影响数值，
    /// Rust 版用简单只增池（句柄被 TextObject.font_ref 引用，不可失效）。
    fonts: Vec<crate::raster::PilFont>,
    /// (字体名小写, 字号) -> font_ref
    font_index: HashMap<(String, i64), usize>,
    /// get_text_box 缓存：键为（字体族名, 字号, 文本）。
    /// 旧实现用 font.getname()[0]（族名）做键——同族不同样式（如
    /// ArnoPro-Regular 与 ArnoPro-Italic 同为 "Arno Pro"）且同字号时会
    /// 发生缓存碰撞、返回先到者的宽高。该碰撞参与了 golden 渲染，
    /// 必须逐位复刻，不能"修复"。
    text_box_cache: std::cell::RefCell<HashMap<(String, i64, String), (i64, i64)>>,
}

const SUPPORTED_FONT_EXT: &[&str] = &["ttf", "otf", "ttc"];

impl FontManager {
    pub fn new(assets_root: &Path, lang: &str) -> Self {
        let (_, fonts_fwd) = load_filename_mapping(assets_root);
        let mut mgr = Self {
            font_map: HashMap::new(),
            name_mapping: create_reverse_mapping(&fonts_fwd),
            font_folder: assets_root.join("fonts"),
            additional_font_folders: Vec::new(),
            language_configs: Vec::new(),
            lang: None,
            silence: false,
            ft_library: None,
            fonts: Vec::new(),
            font_index: HashMap::new(),
            text_box_cache: std::cell::RefCell::new(HashMap::new()),
        };
        mgr.load_fonts();
        mgr.load_language_configs(assets_root);
        mgr.set_lang(lang);
        mgr
    }

    /// add_font_folder 对等：附加目录并重扫（后扫目录覆盖同名键）
    pub fn add_font_folder(&mut self, folder: &Path) {
        let folder_path = if folder.is_absolute() {
            folder.to_path_buf()
        } else {
            std::env::current_dir().unwrap_or_default().join(folder)
        };
        if !self.additional_font_folders.contains(&folder_path) {
            self.additional_font_folders.push(folder_path);
        }
        self.load_fonts();
    }

    fn load_fonts(&mut self) {
        self.font_map.clear();
        let mut dirs = vec![self.font_folder.clone()];
        dirs.extend(self.additional_font_folders.iter().cloned());
        for folder in dirs {
            let Ok(entries) = std::fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries.flatten() {
                let filename = entry.file_name().to_string_lossy().to_string();
                let ext = match filename.rfind('.') {
                    Some(i) if i > 0 => filename[i + 1..].to_lowercase(),
                    _ => continue,
                };
                if !SUPPORTED_FONT_EXT.contains(&ext.as_str()) {
                    continue;
                }
                let key = file_stem_py(&filename).to_lowercase();
                self.font_map.insert(key, entry.path());
            }
        }
    }

    /// _load_language_configs 对等：直接读资产内置配置
    fn load_language_configs(&mut self, assets_root: &Path) {
        self.language_configs.clear();
        let path = assets_root.join("fonts/language_config.json");
        let Ok(data) = std::fs::read_to_string(&path) else {
            return;
        };
        let Ok(config_data) = serde_json::from_str::<Value>(&data) else {
            return;
        };
        let Some(arr) = config_data.as_array() else {
            return;
        };
        for lang_data in arr {
            // 任一字段解析失败 = Python 的 except 分支：跳过该语言
            let Some(config) = Self::parse_language_entry(lang_data) else {
                continue;
            };
            let lang_key = lang_data
                .get("code")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| config.name.to_lowercase());
            self.language_configs.push((lang_key, config));
        }
    }

    fn parse_language_entry(lang_data: &Value) -> Option<LanguageConfig> {
        let name = lang_data.get("name")?.as_str()?.to_string();
        let fonts_data = lang_data.get("fonts")?;
        let fonts = LanguageFonts {
            title: FontInfo::from_json(fonts_data.get("title")?)?,
            subtitle: FontInfo::from_json(fonts_data.get("subtitle")?)?,
            card_type: FontInfo::from_json(fonts_data.get("card_type")?)?,
            trait_: FontInfo::from_json(fonts_data.get("trait")?)?,
            bold: FontInfo::from_json(fonts_data.get("bold")?)?,
            body: FontInfo::from_json(fonts_data.get("body")?)?,
            flavor: FontInfo::from_json(fonts_data.get("flavor")?)?,
            collection_info: FontInfo::from_json(fonts_data.get("collection_info")?)?,
        };
        // LanguageTexts(**texts_data)：未知键会抛 TypeError → 整个语言条目跳过
        let mut texts: HashMap<String, String> =
            TEXT_FIELDS.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        if let Some(texts_data) = lang_data.get("texts").and_then(|v| v.as_object()) {
            for (k, v) in texts_data {
                if !texts.contains_key(k.as_str()) {
                    return None;
                }
                texts.insert(k.clone(), v.as_str()?.to_string());
            }
        }
        Some(LanguageConfig { name, fonts, texts })
    }

    /// set_lang 对等：未找到时回退第一个可用语言
    /// 清空文本盒缓存（每卡渲染前调用，避免族名碰撞跨卡传播）
    pub fn clear_text_box_cache(&self) {
        self.text_box_cache.borrow_mut().clear();
    }

    /// 预置文本盒缓存条目（复刻旧栈持久化缓存起点语义：
    /// 旧栈 FontManager 启动时从磁盘加载历史 get_text_box 条目，
    /// golden 生成环境因此带有渲染历史缓存；值必须来自真实字形测量）
    pub fn seed_text_box_cache(&self, family: &str, size: i64, text: &str, w: i64, h: i64) {
        self.text_box_cache
            .borrow_mut()
            .insert((family.to_string(), size, text.to_string()), (w, h));
    }

    pub fn set_lang(&mut self, lang: &str) {
        if self.lang.as_deref() == Some(lang) {
            return;
        }
        if self.language_configs.iter().any(|(k, _)| k == lang) {
            self.lang = Some(lang.to_string());
        } else if let Some((first, _)) = self.language_configs.first() {
            self.lang = Some(first.clone());
        } else {
            self.lang = None;
        }
    }

    pub fn get_current_config(&self) -> Option<&LanguageConfig> {
        let lang = self.lang.as_deref()?;
        self.language_configs.iter().find(|(k, _)| k == lang).map(|(_, c)| c)
    }

    /// get_lang_font 对等：按中文字体类型名取配置，未知类型返回 FontInfo(name=类型名)
    pub fn get_lang_font(&self, font_type: &str) -> FontInfo {
        if let Some(config) = self.get_current_config() {
            let info = match font_type {
                "标题字体" => Some(&config.fonts.title),
                "副标题字体" => Some(&config.fonts.subtitle),
                "卡牌类型字体" => Some(&config.fonts.card_type),
                "特性字体" => Some(&config.fonts.trait_),
                "加粗字体" => Some(&config.fonts.bold),
                "正文字体" => Some(&config.fonts.body),
                "风味文本字体" => Some(&config.fonts.flavor),
                "收藏信息字体" => Some(&config.fonts.collection_info),
                _ => None,
            };
            if let Some(info) = info {
                return info.clone();
            }
        }
        FontInfo { name: font_type.to_string(), size_percent: 1.0, vertical_offset: 0 }
    }

    /// get_font 对等：按（字体名小写, 字号）缓存的字体对象，返回句柄。
    /// 路径不存在或加载失败返回 None（与 Python 返回 None 一致）。
    pub fn get_font(&mut self, font_name: &str, size: i64) -> Option<usize> {
        let key = (font_name.to_lowercase(), size);
        if let Some(&font_ref) = self.font_index.get(&key) {
            return Some(font_ref);
        }
        let font_path = self.get_font_path(font_name)?.to_path_buf();
        if self.ft_library.is_none() {
            self.ft_library = crate::raster::FtLibrary::new().ok();
        }
        let library = self.ft_library.as_ref()?;
        let font = crate::raster::PilFont::new(library, &font_path, size as f64).ok()?;
        let font_ref = self.fonts.len();
        self.fonts.push(font);
        self.font_index.insert(key, font_ref);
        Some(font_ref)
    }

    /// 按句柄取字体对象（句柄由 get_font 签发，只增不灭）
    pub fn font(&self, font_ref: usize) -> &crate::raster::PilFont {
        &self.fonts[font_ref]
    }

    /// get_text_box 对等：font.getbbox(text) 的 (宽, 高)，带族名键缓存。
    /// font_name 显式给出时优先做键（Card 路径），否则取字体族名
    /// （RichTextRenderer 路径，存在同族碰撞语义，见字段注释）。
    pub fn get_text_box_named(
        &self,
        text: &str,
        font_ref: usize,
        font_name: Option<&str>,
    ) -> (i64, i64) {
        let font = &self.fonts[font_ref];
        let resolved_name = match font_name {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => font.family_name().unwrap_or_default(),
        };
        let key = (resolved_name, font.size as i64, text.to_string());
        if let Some(&v) = self.text_box_cache.borrow().get(&key) {
            return v;
        }
        let v = match font.getbbox(text) {
            Ok((x0, y0, x1, y1)) => (x1 - x0, y1 - y0),
            // 计算失败不缓存（旧实现 except 分支直接返回）
            Err(_) => return (0, 0),
        };
        self.text_box_cache.borrow_mut().insert(key, v);
        v
    }

    /// get_text_box（无显式字体名）：RichTextRenderer._get_text_box 路径
    pub fn get_text_box(&self, text: &str, font_ref: usize) -> (i64, i64) {
        self.get_text_box_named(text, font_ref, None)
    }

    /// get_font_path 对等：英文键直查，否则经中文映射
    pub fn get_font_path(&self, font_name: &str) -> Option<&Path> {
        let key = font_name.to_lowercase();
        if let Some(p) = self.font_map.get(&key) {
            return Some(p);
        }
        let english_filename = self.name_mapping.get(&key)?;
        let english_key = file_stem_py(english_filename).to_lowercase();
        self.font_map.get(&english_key).map(|p| p.as_path())
    }

    /// get_font_offset 对等：按英文字段名取垂直偏移
    pub fn get_font_offset(&self, font_type: &str) -> i64 {
        let Some(config) = self.get_current_config() else {
            return 0;
        };
        let info = match font_type {
            "title" => &config.fonts.title,
            "subtitle" => &config.fonts.subtitle,
            "card_type" => &config.fonts.card_type,
            "trait" => &config.fonts.trait_,
            "bold" => &config.fonts.bold,
            "body" => &config.fonts.body,
            "flavor" => &config.fonts.flavor,
            "collection_info" => &config.fonts.collection_info,
            _ => return 0,
        };
        info.vertical_offset
    }

    /// get_font_text 对等：多语言文案（含中文标点的非中文语言适配）
    pub fn get_font_text(&self, text_key: &str) -> String {
        if self.silence {
            return String::new();
        }
        let Some(config) = self.get_current_config() else {
            return text_key.to_string();
        };

        // 特殊标点：非中文语言换成西文标点
        if text_key == "：" || text_key == "。" {
            let lang = self.lang.as_deref().unwrap_or("");
            if lang != "zh" && lang != "zh-CHT" {
                return if text_key == "：" { ": ".to_string() } else { ".".to_string() };
            }
            return text_key.to_string();
        }

        let mapped_key = match text_key {
            "技能" => "skill",
            "地点" => "location",
            "事件" => "event",
            "支援" => "asset",
            "诡计" => "treachery",
            "敌人" => "enemy",
            "弱点" => "weakness",
            "基础弱点" => "basic_weakness",
            "牌库卡牌张数" => "deck_size",
            "牌库构筑选项" => "deck_options",
            "牌库构筑需求" => "deck_requirements",
            "不计入卡牌张数" => "not_count",
            "密谋" => "agenda",
            "场景" => "act",
            "胜利点" => "victory",
            "升级项" => "upgrades",
            "剧情" => "story",
            "插画" => "Illus",
            "结局" => "resolution",
            other => other,
        };
        config.texts.get(mapped_key).cloned().unwrap_or_else(|| text_key.to_string())
    }

    pub fn get_available_languages(&self) -> Vec<&str> {
        self.language_configs.iter().map(|(k, _)| k.as_str()).collect()
    }

    /// 已加载字体的显示名称列表（get_available_font_display_names 对等）：
    /// 优先用文件名映射中的中文逻辑名；未映射/自定义字体退回文件名（不含扩展名）。
    pub fn get_available_font_display_names(&self) -> Vec<String> {
        // assets_root = font_folder 的父目录（font_folder = assets_root/fonts）
        let assets_root = self
            .font_folder
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.font_folder.clone());
        let (_, fonts_fwd) = load_filename_mapping(&assets_root);

        // 英文基名（小写）→ 中文显示名
        let mut en_to_display: HashMap<String, String> = HashMap::new();
        for (cn_filename, en_filename) in &fonts_fwd {
            en_to_display.insert(
                file_stem_py(en_filename).to_lowercase(),
                file_stem_py(cn_filename).to_string(),
            );
        }

        let mut names: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for path in self.font_map.values() {
            let base = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            let display = en_to_display
                .get(&base.to_lowercase())
                .cloned()
                .unwrap_or(base);
            names.insert(display);
        }
        names.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
    }

    #[test]
    fn 文件名映射_中英文键都指向英文文件名() {
        let (images, fonts) = load_filename_mapping(&assets_root());
        assert!(!images.is_empty() && !fonts.is_empty());
        let rev = create_reverse_mapping(&images);
        assert_eq!(rev.get("ui-伤害").map(|s| s.as_str()), Some("UI-damage.png"));
        assert_eq!(rev.get("ui-damage").map(|s| s.as_str()), Some("UI-damage.png"));
    }

    #[test]
    fn 图片管理器_中英文键懒加载() {
        let mut mgr = ImageManager::new(&assets_root());
        let by_cn = mgr.get_image("UI-伤害").expect("中文键应命中").pixels.dimensions();
        let by_en = mgr.get_image("UI-damage").expect("英文键应命中").pixels.dimensions();
        assert_eq!(by_cn, by_en);
        assert!(mgr.get_image("不存在的图片xyz").is_none());
    }

    #[test]
    fn 图片管理器_src路径与缺图占位() {
        let mut mgr = ImageManager::new(&assets_root());
        // 缺图：20×20 灰色 RGB
        let missing = mgr.get_image_by_src("@不存在/的/路径.png");
        assert_eq!(missing.mode, ImageMode::Rgb);
        assert_eq!(missing.pixels.dimensions(), (20, 20));
        assert_eq!(missing.pixels.get_pixel(0, 0).0, [128, 128, 128, 255]);
        // @ 前缀相对工作目录（默认 images 目录）
        mgr.set_working_directory(&assets_root().join("images"));
        let hit = mgr.get_image_by_src("@UI-damage.png");
        assert!(hit.pixels.width() > 1);
    }

    #[test]
    fn 字体管理器_路径与语言配置() {
        let mgr = FontManager::new(&assets_root(), "zh");
        assert_eq!(mgr.lang.as_deref(), Some("zh"));
        assert!(mgr.get_available_languages().contains(&"en"));
        // 中文键映射到英文字体文件
        assert!(mgr.get_font_path("汉仪小隶书简").is_some());
        assert!(mgr.get_font_path("simfang").is_some());
        assert!(mgr.get_font_path("不存在的字体").is_none());
        // 语言字体类型派发
        assert_eq!(mgr.get_lang_font("正文字体").name, "simfang");
        assert_eq!(mgr.get_lang_font("未知类型").name, "未知类型");
    }

    #[test]
    fn 字体管理器_多语言文案() {
        let mut mgr = FontManager::new(&assets_root(), "zh");
        assert_eq!(mgr.get_font_text("："), "：");
        assert_eq!(mgr.get_font_text("技能"), "技能");
        mgr.set_lang("en");
        assert_eq!(mgr.get_font_text("："), ": ");
        assert_eq!(mgr.get_font_text("。"), ".");
        assert_eq!(mgr.get_font_text("技能"), "SKILL");
        // silence 返回空串
        mgr.silence = true;
        assert_eq!(mgr.get_font_text("技能"), "");
        // 未知键原样返回
        mgr.silence = false;
        assert_eq!(mgr.get_font_text("随便什么"), "随便什么");
    }

    #[test]
    fn 字体管理器_回退语言() {
        let mut mgr = FontManager::new(&assets_root(), "ja");
        // 未找到 ja：回退第一个配置（zh）
        assert_eq!(mgr.lang.as_deref(), Some("zh"));
        mgr.set_lang("zh-CHT");
        assert_eq!(mgr.lang.as_deref(), Some("zh-CHT"));
    }
}
