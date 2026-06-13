//! ArkhamDB 卡牌 JSON 导入转换（bin/arkhamdb2card.py ArkhamDBConverter 对等）。
//!
//! 覆盖玩家卡路径：调查员（正/背面）、支援卡、事件卡、技能卡、诡计卡。
//! 流程：构造时剔除顶层 null 字段并做全局图标/标点预处理（_format_global），
//! 再按 type_code 分发到各 _convert_*_front 生成有序 JSON，最后注册底标信息
//! 与特殊卡处理。遭遇组编号需外部统计索引（calculate_encounter_group_statistics）。

mod player;
mod special;
mod tables;
mod text;

use serde_json::{Map, Value};

type Obj = Map<String, Value>;

/// ArkhamDB 单卡转换器
pub struct ArkhamDbConverter {
    data: Obj,
    /// 遭遇组编号索引：card code → "x/总" 或 "起-止/总"
    encounter_index: Obj,
}

impl ArkhamDbConverter {
    /// 用 ArkhamDB 单卡 JSON 构造（剔除顶层 null 字段 + 全局预处理）
    pub fn new(card: Value) -> Self {
        Self::with_index(card, Map::new())
    }

    /// 带遭遇组编号索引构造
    pub fn with_index(card: Value, encounter_index: Obj) -> Self {
        let stripped = match card {
            Value::Object(map) => {
                let mut m = Map::new();
                for (k, v) in map {
                    if !v.is_null() {
                        m.insert(k, v);
                    }
                }
                Value::Object(m)
            }
            other => other,
        };
        let formatted = text::format_global(&stripped);
        let data = match formatted {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        Self {
            data,
            encounter_index,
        }
    }

    /// 转换正面（对等 convert_front）；不支持的类型返回 None
    pub fn convert_front(&self) -> Option<Value> {
        self.convert_front_inner(false)
    }

    fn convert_front_inner(&self, is_back: bool) -> Option<Value> {
        let type_code = self.data.get("type_code").and_then(Value::as_str)?;
        let type_name = tables::type_name_front(type_code)?;
        let mut card = match type_code {
            "investigator" => player::investigator_front(&self.data),
            "asset" => player::asset_front(&self.data),
            "event" => player::event_front(&self.data),
            "skill" => player::skill_front(&self.data),
            "treachery" => player::treachery_front(&self.data),
            // 其余类型（敌人/地点/场景/密谋/冒险参考/故事）暂未移植
            _ => return None,
        };
        card.insert("type".into(), Value::String(type_name.to_string()));
        special::register_base_mark(&mut card, &self.data, &self.encounter_index);
        special::apply_special(&mut card, &self.data, is_back);
        Some(Value::Object(card))
    }

    /// 转换背面（对等 convert_back）；目前支持双面调查员与内嵌 linked_card
    pub fn convert_back(&self) -> Option<Value> {
        let type_code = self.data.get("type_code").and_then(Value::as_str)?;

        // 双面对象
        if truthy(&self.data, "double_sided") {
            let (mut card, type_name) = match type_code {
                "investigator" => (player::investigator_back(&self.data), "调查员背面"),
                // 地点/场景/密谋/冒险参考背面暂未移植
                _ => return None,
            };
            card.insert("type".into(), Value::String(type_name.to_string()));
            special::register_base_mark(&mut card, &self.data, &self.encounter_index);
            // 地点/场景/密谋/冒险参考会清空编号；调查员不在此列
            special::apply_special(&mut card, &self.data, true);
            return Some(Value::Object(card));
        }

        // 内嵌 linked_card 作为背面
        if let Some(linked) = self.data.get("linked_card") {
            let back = ArkhamDbConverter::with_index(linked.clone(), self.encounter_index.clone());
            return back.convert_front_inner(true);
        }

        // back_link / linked_to_code 需完整数据库，暂不在导入器内解析
        None
    }
}

/// data.get(key) 是否真值
fn truthy(d: &Obj, key: &str) -> bool {
    match d.get(key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => !s.is_empty(),
        Some(Value::Number(n)) => n.as_f64() != Some(0.0),
        Some(Value::Null) | None => false,
        Some(_) => true,
    }
}
