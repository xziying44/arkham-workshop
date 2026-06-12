//! create_card.py 派发表对应的卡型版式模块。
//!
//! CardCreator.create_card 对等：先过 CardAdapter/预处理，再按 type 分发到
//! 各 create_* 版式函数。各卡型按 Task 14-20 批次填充，未移植的如实报错
//! （绝不静默出错图）。

pub mod common;
mod scenario;

use anyhow::{bail, Result};
use serde_json::Value;

use crate::card::Card;
use crate::json::{self, CardAdapter};
use crate::resources::{FontManager, ImageManager, PilImage};

/// picture_path 的运行时形态（Python str | Image | None 的前两种）
#[derive(Debug, Clone)]
pub enum Picture {
    /// 已解码图片（来自 picture_base64）
    Image(PilImage),
    /// 文件路径（工作区相对路径已在上游转绝对）
    Path(String),
}

/// CardCreator 对等：渲染上下文（管理器 + 模式开关）
pub struct CreatorCtx<'a> {
    pub font_manager: &'a mut FontManager,
    pub image_manager: &'a mut ImageManager,
    pub image_mode: i64,
    pub transparent_encounter: bool,
    pub transparent_background: bool,
}

/// create_card 对等：入口分发
pub fn create_card(
    ctx: &mut CreatorCtx,
    card_json: Value,
    picture: Option<Picture>,
) -> Result<Card> {
    // 标签适配 + 预处理
    let other_side_name = json::get_other_side_name(&card_json);
    let adapter = CardAdapter::new(&card_json, ctx.font_manager, Some(&other_side_name));
    let card_json = adapter.convert(card_json);
    let card_json = json::preprocessing_json(card_json)?;

    // picture 缺省取 json 的 picture_path
    let picture = picture.or_else(|| {
        card_json
            .get("picture_path")
            .and_then(|v| v.as_str())
            .map(|s| Picture::Path(s.to_string()))
    });

    // image_mode 临时覆盖（Python finally 恢复；此处用局部 ctx 字段恢复）
    let saved_image_mode = ctx.image_mode;
    if let Some(mode) = card_json.get("image_mode").and_then(|v| v.as_i64()) {
        ctx.image_mode = mode;
    }
    let result = dispatch(ctx, &card_json, picture);
    ctx.image_mode = saved_image_mode;
    result
}

fn dispatch(ctx: &mut CreatorCtx, card_json: &Value, picture: Option<Picture>) -> Result<Card> {
    if let Some(msg) = card_json.get("msg").and_then(|v| v.as_str()) {
        if !msg.is_empty() {
            bail!("{msg}");
        }
    }
    let Some(card_type) = card_json.get("type").and_then(|v| v.as_str()) else {
        bail!("卡牌类型不能为空");
    };
    let card_class = card_json.get("class").and_then(|v| v.as_str()).unwrap_or("");

    match card_type {
        "调查员卡" => create_investigators_card(ctx, card_json, picture),
        "调查员卡背" => create_investigators_card_back(ctx, card_json, picture),
        "大画-技能卡" => create_skill_large_card(ctx, card_json, picture),
        "大画-事件卡" => create_event_large_card(ctx, card_json, picture),
        "大画-支援卡" => create_asset_large_card(ctx, card_json, picture),
        _ if card_class == "弱点" => create_weakness_back(ctx, card_json, picture),
        "升级卡" => create_upgrade_card(ctx, card_json, picture),
        "故事卡" => create_story_card(ctx, card_json, picture),
        "行动卡" => create_action_card(ctx, card_json, picture),
        "冒险参考卡" => scenario::create_scenario_card(ctx, card_json, picture),
        "规则小卡" => create_rule_mini_card(ctx, card_json),
        "敌人卡" => create_enemy_card(ctx, card_json, picture),
        "诡计卡" => create_treachery_card(ctx, card_json, picture),
        "地点卡" => create_location_card(ctx, card_json, picture),
        "场景卡-大画" | "密谋卡-大画" => create_large_picture(ctx, card_json, picture),
        "场景卡" | "密谋卡" => {
            if card_json.get("is_back").map(json::py_truthy).unwrap_or(false) {
                create_act_back_card(ctx, card_json, picture)
            } else {
                create_act_card(ctx, card_json, picture)
            }
        }
        "场景卡背" | "密谋卡背" => {
            let mut json = card_json.clone();
            json["is_back"] = Value::Bool(true);
            json["type"] = Value::String(
                if card_type == "场景卡背" { "场景卡" } else { "密谋卡" }.into(),
            );
            create_act_back_card(ctx, &json, picture)
        }
        "特殊图片" => create_special_pictures(ctx, card_json, picture),
        "调查员小卡" => create_investigator_mini_card(ctx, card_json, picture),
        _ => {
            // 玩家卡兜底（class/level 缺省已在预处理保证 class 存在）
            create_player_cards(ctx, card_json, picture)
        }
    }
}

// ---- 各卡型版式（按 Task 14-20 批次填充） ----

macro_rules! 未移植 {
    ($name:ident, $label:literal) => {
        fn $name(_ctx: &mut CreatorCtx, _card_json: &Value, _picture: Option<Picture>) -> Result<Card> {
            bail!(concat!("卡型「", $label, "」尚未移植"))
        }
    };
}

未移植!(create_investigators_card, "调查员卡");
未移植!(create_investigators_card_back, "调查员卡背");
未移植!(create_skill_large_card, "大画-技能卡");
未移植!(create_event_large_card, "大画-事件卡");
未移植!(create_asset_large_card, "大画-支援卡");
未移植!(create_weakness_back, "弱点");
未移植!(create_upgrade_card, "升级卡");
未移植!(create_story_card, "故事卡");
未移植!(create_action_card, "行动卡");
未移植!(create_enemy_card, "敌人卡");
未移植!(create_treachery_card, "诡计卡");
未移植!(create_location_card, "地点卡");
未移植!(create_large_picture, "场景/密谋卡-大画");
未移植!(create_act_card, "场景/密谋卡");
未移植!(create_act_back_card, "场景/密谋卡背");
未移植!(create_special_pictures, "特殊图片");
未移植!(create_investigator_mini_card, "调查员小卡");

fn create_rule_mini_card(_ctx: &mut CreatorCtx, _card_json: &Value) -> Result<Card> {
    bail!("卡型「规则小卡」尚未移植")
}

fn create_player_cards(_ctx: &mut CreatorCtx, _card_json: &Value, _picture: Option<Picture>) -> Result<Card> {
    bail!("卡型「玩家卡」尚未移植")
}
