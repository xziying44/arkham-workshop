//! 内容包文件编排（对等旧 content_package_manager 的编号部分，文件 IO 在工作区内）：
//! 读 .pack 取收录卡与遭遇组集 → 逐卡读 JSON 附 filename → 生成编号方案 → 应用写回卡文件。
//! 纯算法在 numbering 模块，本模块只负责工作区文件读写编排，便于命令层薄封装与集成测试。

use crate::numbering::generate_numbering_plan;
use crate::workspace::Workspace;
use anyhow::{Context, Result};
use serde_json::{json, Value};

/// 读内容包，逐卡读取 JSON 并附 filename，返回 (卡数据, 遭遇组集, 日志)
pub fn read_package_cards(
    ws: &Workspace,
    package_path: &str,
) -> Result<(Vec<Value>, Vec<Value>, Vec<String>)> {
    let abs = ws.resolve(package_path)?;
    let package: Value = serde_json::from_str(
        &std::fs::read_to_string(&abs).with_context(|| format!("读取内容包失败: {package_path}"))?,
    )
    .with_context(|| "内容包 JSON 解析失败")?;

    let cards_meta = package.get("cards").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let encounter_sets =
        package.get("encounter_sets").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut logs = vec![format!("找到 {} 张卡牌", cards_meta.len())];

    let mut cards_data = vec![];
    for meta in &cards_meta {
        let filename = meta.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        if filename.is_empty() {
            continue;
        }
        let Ok(card_abs) = ws.resolve(filename) else { continue };
        let Ok(text) = std::fs::read_to_string(&card_abs) else { continue };
        let Ok(mut card) = serde_json::from_str::<Value>(&text) else { continue };
        // 合并 filename 字段（对等旧 card_data['filename'] = filename）
        if let Some(obj) = card.as_object_mut() {
            obj.insert("filename".into(), json!(filename));
        }
        cards_data.push(card);
    }
    logs.push(format!("成功读取 {} 张卡牌数据", cards_data.len()));
    logs.push(format!("找到 {} 个遭遇组", encounter_sets.len()));
    Ok((cards_data, encounter_sets, logs))
}

/// 生成内容包编号方案，返回 (方案, 日志)
pub fn generate_plan(
    ws: &Workspace,
    package_path: &str,
    no_encounter_position: &str,
    start_number: i64,
    footer_copyright: &str,
    footer_icon_path: &str,
) -> Result<(Vec<Value>, Vec<String>)> {
    let mut logs = vec!["开始生成卡牌编号方案...".to_string()];
    let (cards_data, encounter_sets, read_logs) = read_package_cards(ws, package_path)?;
    logs.extend(read_logs);
    if cards_data.is_empty() {
        anyhow::bail!("内容包中没有卡牌");
    }
    let plan = generate_numbering_plan(
        &cards_data,
        &encounter_sets,
        no_encounter_position,
        start_number,
        footer_copyright,
        footer_icon_path,
    );
    logs.push(format!("成功生成编号方案，共 {} 张卡牌", plan.len()));
    Ok((plan, logs))
}

/// 应用编号方案写回卡文件（对等旧 apply_card_numbering：
/// 编号字段仅方案值非空时写入，footer 字段方案含键即写入；有改动才落盘，保留键序）。
/// 返回 (更新数, 日志)
pub fn apply_plan(ws: &Workspace, numbering_plan: &[Value]) -> Result<(usize, Vec<String>)> {
    let mut logs = vec!["开始应用卡牌编号方案...".to_string()];
    let mut updated = 0;
    for plan in numbering_plan {
        let filename = plan.get("filename").and_then(|v| v.as_str()).unwrap_or("");
        if filename.is_empty() {
            continue;
        }
        let Ok(abs) = ws.resolve(filename) else {
            logs.push(format!("跳过: 路径非法 {filename}"));
            continue;
        };
        let Ok(text) = std::fs::read_to_string(&abs) else {
            logs.push(format!("跳过: 无法读取卡牌 {filename}"));
            continue;
        };
        let Ok(mut card) = serde_json::from_str::<Value>(&text) else {
            logs.push(format!("跳过: 卡牌 JSON 解析失败 {filename}"));
            continue;
        };
        let Some(obj) = card.as_object_mut() else { continue };

        let mut changed = false;
        for key in ["encounter_group_number", "card_number"] {
            if let Some(v) = plan.get(key).and_then(|v| v.as_str()).filter(|v| !v.is_empty()) {
                obj.insert(key.into(), json!(v));
                changed = true;
            }
        }
        for key in ["footer_copyright", "footer_icon_path"] {
            if let Some(v) = plan.get(key) {
                obj.insert(key.into(), v.clone());
                changed = true;
            }
        }

        if changed {
            let serialized = serde_json::to_string_pretty(&card)?;
            std::fs::write(&abs, serialized)
                .with_context(|| format!("保存卡牌失败: {filename}"))?;
            updated += 1;
            logs.push(format!(
                "更新成功: {filename} (编号: {}, 遭遇组编号: {})",
                plan.get("card_number").and_then(|v| v.as_str()).unwrap_or(""),
                plan.get("encounter_group_number").and_then(|v| v.as_str()).unwrap_or(""),
            ));
        }
    }
    logs.push(format!("编号应用完成，共更新 {updated} 张卡牌"));
    Ok((updated, logs))
}
