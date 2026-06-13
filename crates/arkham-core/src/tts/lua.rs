//! LuaScript 构建（对等 tts_script_generator.generate_lua）：
//! 优先升级表自定义脚本 → 封印脚本 → 调查员阶段按钮脚本，均为模板占位符替换。

use super::{map_type, str_field, value_to_py_str, TtsGenerator};
use serde_json::Value;

/// 允许的混乱标记（封印脚本过滤用）
const ALLOWED_CHAOS_TOKENS: &[&str] = &[
    "Elder Sign", "+1", "0", "-1", "-2", "-3", "-4", "-5", "-6", "-7", "-8", "Skull", "Cultist",
    "Tablet", "Elder Thing", "Auto-fail", "Bless", "Curse", "Frost",
];

/// Python "{:.4f}" 对等格式化（f64 四位小数，round-half-to-even 与 Rust 默认一致）
fn fmt4(v: f64) -> String {
    format!("{v:.4}")
}

impl TtsGenerator<'_> {
    pub(crate) fn generate_lua(&self, card: &Value) -> String {
        let card_type = str_field(card, "type");
        let card_type = card_type.trim();
        let tts_config = card.get("tts_config").cloned().unwrap_or(Value::Null);

        // 1) 升级表自定义脚本（坐标存在即走）
        if let Some(coords) =
            tts_config.get("upgrade").and_then(|u| u.get("coordinates")).and_then(|v| v.as_array())
        {
            if !coords.is_empty() {
                return self.generate_upgrade_lua(coords);
            }
        }

        // 2) 封印脚本（调查员/定制卡除外）
        let seal_cfg = tts_config.get("seal").cloned().unwrap_or(Value::Null);
        if seal_cfg.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false)
            && !matches!(map_type(card_type), "Investigator" | "UpgradeSheet")
        {
            return self.generate_seal_lua(&seal_cfg, card.get("language").and_then(|v| v.as_str()));
        }

        // 3) 调查员阶段按钮脚本
        if map_type(card_type) != "Investigator" {
            return String::new();
        }
        if !tts_config.get("enablePhaseButtons").and_then(|v| v.as_bool()).unwrap_or(false) {
            return String::new();
        }
        let config = tts_config.get("phaseButtonConfig").cloned().unwrap_or(Value::Null);
        let mut buttons = config.get("buttons").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        if buttons.is_empty() {
            // 默认四阶段按钮
            buttons = vec![
                serde_json::json!({"id": "Mythos", "label": "u", "color": "#ffffff"}),
                serde_json::json!({"id": "Investigation", "label": "u", "color": "#ff7800"}),
                serde_json::json!({"id": "Enemy", "label": "u", "color": "#e011ff"}),
                serde_json::json!({"id": "Upkeep", "label": "u", "color": "#ffe400"}),
            ];
        }

        let base = self.read_template("phase_buttons.lua");
        let button_params = generate_button_params(&buttons);
        let index_map: Vec<String> = buttons
            .iter()
            .enumerate()
            .map(|(i, btn)| format!("  {} = {}", value_to_py_str(btn.get("id").unwrap_or(&Value::Null)), i + 1))
            .collect();
        base.replace("-- BUTTON_PARAMS_PLACEHOLDER --", &button_params)
            .replace("<!-- BUTTON_ID_INDEX_PLACEHOLDER -->", &index_map.join(",\n"))
            .replace("<!-- BUTTON_COUNT -->", &buttons.len().to_string())
    }

    fn read_template(&self, name: &str) -> String {
        std::fs::read_to_string(self.templates_dir().join(name)).unwrap_or_default()
    }

    /// 封印脚本（对等 _generate_seal_lua）：标记过滤 + i18n 菜单文案 + 占位符替换
    fn generate_seal_lua(&self, seal_cfg: &Value, language: Option<&str>) -> String {
        if !seal_cfg.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false) {
            return String::new();
        }
        let base = self.read_template("seal.lua");
        let all_tokens = seal_cfg.get("allTokens").and_then(|v| v.as_bool()).unwrap_or(false);
        let tokens = seal_cfg.get("tokens").and_then(|v| v.as_array()).cloned().unwrap_or_default();
        let filtered: Vec<&str> = tokens
            .iter()
            .filter_map(|t| t.as_str())
            .filter(|t| ALLOWED_CHAOS_TOKENS.contains(t))
            .collect();

        let (valid_tokens, invalid_tokens, update_on_hover) = if all_tokens || filtered.is_empty() {
            ("VALID_TOKENS = {}".to_string(), "INVALID_TOKENS = {}".to_string(), "UPDATE_ON_HOVER = true")
        } else {
            let entries: Vec<String> = filtered.iter().map(|n| format!("[\"{n}\"] = true")).collect();
            (
                format!("VALID_TOKENS = {{\n  {}\n}}", entries.join(",\n  ")),
                "INVALID_TOKENS = nil".to_string(),
                "UPDATE_ON_HOVER = true",
            )
        };

        // MAX_SEALED
        let max_lua = match seal_cfg.get("max") {
            Some(v) => {
                let m = v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)).unwrap_or(0);
                if m > 0 {
                    format!("MAX_SEALED = {m}")
                } else {
                    String::new()
                }
            }
            None => String::new(),
        };

        let lang = language.unwrap_or("").to_lowercase();
        let is_zh = lang == "zh" || lang == "zh-cht";
        let m = seal_menu_strings(is_zh);

        base.replace("-- VALID_TOKENS_PLACEHOLDER --", &valid_tokens)
            .replace("-- INVALID_TOKENS_PLACEHOLDER --", &invalid_tokens)
            .replace("-- UPDATE_ON_HOVER_PLACEHOLDER --", update_on_hover)
            .replace("-- MAX_SEALED_PLACEHOLDER --", &max_lua)
            .replace("-- TOKEN_DISPLAY_FUNC_PLACEHOLDER --", m.token_display)
            .replace("-- TOKEN_DISPLAY_OR_DEFAULT_FUNC_PLACEHOLDER --", "")
            .replace("-- GENERIC_TOKEN_LABEL_PLACEHOLDER --", m.generic_token_label)
            .replace("-- MENU_RELEASE_ONE_PREFIX_PLACEHOLDER --", m.release_one_prefix)
            .replace("-- MENU_RESOLVE_ONE_PREFIX_PLACEHOLDER --", m.resolve_one_prefix)
            .replace("-- MENU_RELEASE_ONE_PLACEHOLDER --", m.release_one)
            .replace("-- MENU_RESOLVE_ONE_PLACEHOLDER --", m.resolve_one)
            .replace("-- MENU_RELEASE_ALL_PLACEHOLDER --", m.release_all)
            .replace("-- MENU_RELEASE_MULTI_PREFIX_PLACEHOLDER --", m.release_multi_prefix)
            .replace("-- MENU_RETURN_MULTI_PREFIX_PLACEHOLDER --", m.return_multi_prefix)
            .replace("-- MENU_TOKEN_SUFFIX_PLACEHOLDER --", m.token_suffix)
            .replace("-- MENU_RETURN_ALL_PLACEHOLDER --", m.return_all)
            .replace("-- MENU_RESOLVE_PREFIX_PLACEHOLDER --", m.resolve_prefix)
            .replace("-- MENU_SEAL_PREFIX_PLACEHOLDER --", m.seal_prefix)
            .replace("-- MENU_SEAL_MULTI_PREFIX_PLACEHOLDER --", m.seal_multi_prefix)
            .replace("-- MENU_SEAL_MULTI_INFIX_PLACEHOLDER --", m.seal_multi_infix)
            .replace("-- RESOLVE_TOKEN_PLACEHOLDER --", "RESOLVE_TOKEN = true")
    }

    /// 升级表脚本（对等 _generate_upgrade_lua）：坐标按行分组 → 像素↔逻辑变换 → customizations 表
    fn generate_upgrade_lua(&self, coordinates: &[Value]) -> String {
        // 1) 按 y 分组，组内 x 升序，按 y 升序
        let mut rows: Vec<(f64, Vec<f64>)> = vec![];
        for pt in coordinates {
            let Some(arr) = pt.as_array() else { continue };
            if arr.len() < 2 {
                continue;
            }
            let (Some(x), Some(y)) = (arr[0].as_f64(), arr[1].as_f64()) else { continue };
            match rows.iter_mut().find(|(ry, _)| *ry == y) {
                Some((_, xs)) => xs.push(x),
                None => rows.push((y, vec![x])),
            }
        }
        for (_, xs) in &mut rows {
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        }
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        if rows.is_empty() {
            return String::new();
        }

        // 2) 变换参数（参考前端 CALIBRATION_DATA）
        let (ref_px1, ref_px2) = ((68.0f64, 206.0f64), (89.0f64, 580.0f64));
        let (ref_lx1, ref_lz1) = (-0.933 + 1.0 * 0.069, -0.905);
        let (ref_lx2, ref_lz2) = (-0.933 + 2.0 * 0.069, 0.18);
        let scale_x = (ref_px2.0 - ref_px1.0) / (ref_lx2 - ref_lx1);
        let scale_y = (ref_px2.1 - ref_px1.1) / (ref_lz2 - ref_lz1);
        let offset_x = ref_px1.0 - scale_x * ref_lx1;
        let offset_y = ref_px1.1 - scale_y * ref_lz1;

        // 3) xOffset（首个多列行的列距）
        let mut pixel_x_offset = 40.0;
        for (_, xs) in &rows {
            if xs.len() > 1 {
                pixel_x_offset = xs[1] - xs[0];
                break;
            }
        }
        let logic_x_offset = pixel_x_offset / 350.287211740;

        // 4) xInitial
        let first_pixel_x = rows[0].1[0];
        let first_logic_x = (first_pixel_x - offset_x) / scale_x;
        let x_initial = first_logic_x - logic_x_offset;

        // 5) customizations 表
        let pos_z = |y: f64| (y - offset_y) / scale_y;
        let custom_rows: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(i, (y, xs))| {
                format!(
                    "  [{}] = {{\n    checkboxes = {{\n      posZ = {},\n      count = {},\n    }}\n  }}",
                    i + 1,
                    fmt4(pos_z(*y)),
                    xs.len(),
                )
            })
            .collect();
        let customizations = format!("customizations = {{\n{}\n}}", custom_rows.join(",\n"));

        // 6) 替换模板（TS 风格占位符优先，内部占位符兜底）
        let base = self.read_template("upgrade_sheet.lua");
        base.replace("${xInitial.toFixed(4)}", &fmt4(x_initial))
            .replace("${xOffset.toFixed(4)}", &fmt4(logic_x_offset))
            .replace("${customizations}", &customizations)
            .replace("<!-- X_INITIAL -->", &fmt4(x_initial))
            .replace("<!-- X_OFFSET -->", &fmt4(logic_x_offset))
            .replace("-- CUSTOMIZATIONS_PLACEHOLDER --", &customizations)
    }
}

/// 阶段按钮参数表（对等 _generate_button_params）
fn generate_button_params(buttons: &[Value]) -> String {
    let labels: Vec<String> = buttons
        .iter()
        .map(|b| format!("\"{}\"", b.get("label").and_then(|v| v.as_str()).unwrap_or("w")))
        .collect();
    let ids: Vec<String> = buttons
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let id = b.get("id").and_then(|v| v.as_str()).map(String::from).unwrap_or_else(|| format!("Button{}", i + 1));
            format!("\"{id}\"")
        })
        .collect();
    let colors: Vec<String> = buttons
        .iter()
        .map(|b| format!("\"{}\"", b.get("color").and_then(|v| v.as_str()).unwrap_or("#ffffff")))
        .collect();
    format!(
        "local buttonParams      = {{\n  buttonLabels = {{ {} }}, -- reaction symbols\n  buttonIds    = {{ {} }},\n  buttonColors = {{\n    {}\n  }}\n}}",
        labels.join(", "),
        ids.join(", "),
        colors.join(",\n    "),
    )
}

/// 封印脚本菜单文案（中/英）
struct SealMenu {
    release_one: &'static str,
    release_one_prefix: &'static str,
    release_all: &'static str,
    release_multi_prefix: &'static str,
    return_multi_prefix: &'static str,
    token_suffix: &'static str,
    return_all: &'static str,
    resolve_prefix: &'static str,
    resolve_one: &'static str,
    resolve_one_prefix: &'static str,
    seal_prefix: &'static str,
    seal_multi_prefix: &'static str,
    seal_multi_infix: &'static str,
    token_display: &'static str,
    generic_token_label: &'static str,
}

fn seal_menu_strings(is_zh: bool) -> SealMenu {
    if is_zh {
        SealMenu {
            release_one: "local MENU_RELEASE_ONE = \"释放一个标记\"",
            release_one_prefix: "local MENU_RELEASE_ONE_PREFIX = \"释放 \"",
            release_all: "local MENU_RELEASE_ALL = \"释放所有标记\"",
            release_multi_prefix: "local MENU_RELEASE_MULTI_PREFIX = \"释放 \"",
            return_multi_prefix: "local MENU_RETURN_MULTI_PREFIX = \"归还 \"",
            token_suffix: "local MENU_TOKEN_SUFFIX = \" 个标记\"",
            return_all: "local MENU_RETURN_ALL = \"归还所有标记\"",
            resolve_prefix: "local MENU_RESOLVE_PREFIX = \"结算 \"",
            resolve_one: "local MENU_RESOLVE_ONE = \"结算一个标记\"",
            resolve_one_prefix: "local MENU_RESOLVE_ONE_PREFIX = \"结算 \"",
            seal_prefix: "local MENU_SEAL_PREFIX = \"封印 \"",
            seal_multi_prefix: "local MENU_SEAL_MULTI_PREFIX = \"封印 \"",
            seal_multi_infix: "local MENU_SEAL_MULTI_INFIX = \" 个 \"",
            token_display: "local TOKEN_NAME_MAP = {\n  [\"Elder Sign\"] = \"旧印\",\n  [\"Auto-fail\"] = \"自动失败\",\n  [\"Skull\"] = \"骷髅\",\n  [\"Cultist\"] = \"异教徒\",\n  [\"Tablet\"] = \"石板\",\n  [\"Elder Thing\"] = \"古神\",\n  [\"Bless\"] = \"祝福\",\n  [\"Curse\"] = \"诅咒\",\n  [\"Frost\"] = \"寒霜\",\n}\nlocal function TOKEN_DISPLAY(name) return TOKEN_NAME_MAP[name] or name end\nlocal function TOKEN_DISPLAY_OR_DEFAULT(name, default) return (name and TOKEN_DISPLAY(name)) or default end",
            generic_token_label: "local GENERIC_TOKEN_LABEL = \"标记\"",
        }
    } else {
        SealMenu {
            release_one: "local MENU_RELEASE_ONE = \"Release one token\"",
            release_one_prefix: "local MENU_RELEASE_ONE_PREFIX = \"Release \"",
            release_all: "local MENU_RELEASE_ALL = \"Release all tokens\"",
            release_multi_prefix: "local MENU_RELEASE_MULTI_PREFIX = \"Release \"",
            return_multi_prefix: "local MENU_RETURN_MULTI_PREFIX = \"Return \"",
            token_suffix: "local MENU_TOKEN_SUFFIX = \" token(s)\"",
            return_all: "local MENU_RETURN_ALL = \"Return all tokens\"",
            resolve_prefix: "local MENU_RESOLVE_PREFIX = \"Resolve \"",
            resolve_one: "local MENU_RESOLVE_ONE = \"Resolve one token\"",
            resolve_one_prefix: "local MENU_RESOLVE_ONE_PREFIX = \"Resolve \"",
            seal_prefix: "local MENU_SEAL_PREFIX = \"Seal \"",
            seal_multi_prefix: "local MENU_SEAL_MULTI_PREFIX = \"Seal \"",
            seal_multi_infix: "local MENU_SEAL_MULTI_INFIX = \" \"",
            token_display: "local function TOKEN_DISPLAY(name) return name end\nlocal function TOKEN_DISPLAY_OR_DEFAULT(name, default) return (name and TOKEN_DISPLAY(name)) or default end",
            generic_token_label: "local GENERIC_TOKEN_LABEL = \"token\"",
        }
    }
}
