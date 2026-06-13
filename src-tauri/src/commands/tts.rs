//! TTS 命令（对等旧 /api/tts/generate）：为卡牌生成 GMNotes 与 LuaScript。
//! 工作区用于解析签名卡/绑定卡相对路径；模板取自 assets/templates。

use crate::state::AppState;
use arkham_core::tts::object::{build_card_object, build_image_object, TtsObjectParams};
use arkham_core::tts::{TtsGenerator, TtsScripts};
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::State;

/// 生成卡牌 TTS 脚本（v2 走 tts_config 生成，否则回传旧 tts_script 字段）
#[tauri::command]
pub fn generate_tts_scripts(
    state: State<'_, AppState>,
    card_data: Value,
) -> Result<TtsScripts, String> {
    let inner = state.inner.lock().unwrap();
    let templates_dir = inner.pipeline.assets_root.join("templates");
    let gen = TtsGenerator::new(templates_dir, inner.workspace.as_ref());
    Ok(gen.generate(&card_data))
}

/// TTS 物品导出参数（图集定位 + 图片 URL；URL 由前端图床给出，后端不上传）
#[derive(serde::Deserialize)]
pub struct TtsObjectInput {
    pub card_id: i64,
    pub custom_deck_id: String,
    pub face_url: String,
    pub back_url: String,
    pub num_width: i64,
    pub num_height: i64,
    #[serde(default)]
    pub unique_back: bool,
}

/// 将单张卡组装为 Tabletop Simulator 卡牌对象。
/// is_image 为真时按图片对象组装（无脚本）。GUID 与 Transform 抖动后端随机生成。
#[tauri::command]
pub fn export_tts_object(
    state: State<'_, AppState>,
    card_data: Value,
    params: TtsObjectInput,
    is_image: Option<bool>,
    image_name: Option<String>,
) -> Result<Value, String> {
    let inner = state.inner.lock().unwrap();
    let templates_dir = inner.pipeline.assets_root.join("templates");
    let gen = TtsGenerator::new(templates_dir, inner.workspace.as_ref());

    let p = TtsObjectParams {
        card_id: params.card_id,
        custom_deck_id: &params.custom_deck_id,
        face_url: &params.face_url,
        back_url: &params.back_url,
        num_width: params.num_width,
        num_height: params.num_height,
        unique_back: params.unique_back,
    };
    let mut rng = Rng::seeded();
    let guid = rng.guid();
    let transform = rng.transform();

    let obj = if is_image.unwrap_or(false) {
        let name = image_name.unwrap_or_default();
        build_image_object(&name, &p, &guid, transform)
    } else {
        build_card_object(&gen, &card_data, None, &p, &guid, transform)
    };
    Ok(obj)
}

/// 轻量 xorshift 随机数（仅用于 GUID 与 Transform 抖动，无需密码学强度）
struct Rng(u64);

impl Rng {
    fn seeded() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E3779B97F4A7C15);
        Rng(nanos | 1)
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// 6 位十六进制 GUID（对等 generate_guid）
    fn guid(&mut self) -> String {
        const HEX: &[u8] = b"0123456789abcdef";
        (0..6)
            .map(|_| HEX[(self.next_u64() & 0xF) as usize] as char)
            .collect()
    }

    /// [0,1) 浮点
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// 区间均匀抖动
    fn jitter(&mut self, span: f64) -> f64 {
        (self.unit() * 2.0 - 1.0) * span
    }

    /// 生成 Transform（对等 create_card_object_from_data 的随机位姿）
    fn transform(&mut self) -> Value {
        json!({
            "posX": 37.0 + self.jitter(0.5),
            "posY": 1.495 + self.jitter(0.005),
            "posZ": 37.0 + self.jitter(0.5),
            "rotX": self.jitter(0.001),
            "rotY": 270.0 + self.jitter(0.1),
            "rotZ": self.jitter(0.004),
            "scaleX": 1.15,
            "scaleY": 1.0,
            "scaleZ": 1.15,
        })
    }
}
