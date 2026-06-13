// TTS 编辑器选项常量。
// - buttonLabelOptions/colorOptions/defaultPhaseButtons 源自旧 config/ttsScriptGenerator.ts（标签为含 emoji 的原文，属数据）。
// - i18n 驱动的选项导出 {value, i18nKey}，组件用 t(i18nKey) 渲染标签。
import type { PhaseButton } from './ttsConfig'

/** {value, i18nKey} 选项：组件映射为 antd {value, label:t(i18nKey)} */
export interface I18nOption {
  value: string
  i18nKey: string
}

/** 阶段按钮标签（单字符代号对应 Arkham 图标字体）；标签为原文数据 */
export const buttonLabelOptions: { value: string; label: string }[] = [
  { value: 'b', label: '🔍 探求者' },
  { value: 'c', label: '🧘 潜修者' },
  { value: 'd', label: '🚶 流浪者' },
  { value: 'e', label: '🏕️ 生存者' },
  { value: 'f', label: '🧠 脑' },
  { value: 'g', label: '📚 书' },
  { value: 'h', label: '👊 拳' },
  { value: 'i', label: '🦶 脚' },
  { value: 'j', label: '❓ ?' },
  { value: 'k', label: '⭐ 旧印' },
  { value: 'l', label: '⚖️ 中立' },
  { value: 'm', label: '💀 骷髅' },
  { value: 'n', label: '👤 异教徒' },
  { value: 'o', label: '📜 石板' },
  { value: 'p', label: '👹 古神' },
  { value: 'q', label: '🐙 触手' },
  { value: 'r', label: '🕵️ 调查员' },
  { value: 's', label: '🎯 弱点' },
  { value: 't', label: '➡️ 启动' },
  { value: 'u', label: '⭕ 反应' },
  { value: 'v', label: '⚡ 免费' },
  { value: 'w', label: '🔵 点' },
  { value: 'y', label: '🌑 诅咒' },
  { value: 'z', label: '🌟 祝福' },
]

/** 阶段按钮预定义颜色 */
export const colorOptions: { value: string; label: string }[] = [
  { value: '#ffffff', label: '⚪ 白色' },
  { value: '#ff7800', label: '🟠 橙色' },
  { value: '#e011ff', label: '🟣 紫色' },
  { value: '#ffe400', label: '🟡 黄色' },
  { value: '#ff0000', label: '🔴 红色' },
  { value: '#00ff00', label: '🟢 绿色' },
  { value: '#0066ff', label: '🔵 蓝色' },
  { value: '#333333', label: '⚫ 黑色' },
  { value: '#888888', label: '🩶 灰色' },
  { value: '#8B4513', label: '🟤 棕色' },
]

/** 默认四阶段按钮（与后端 lua.rs 默认逐字一致） */
export const defaultPhaseButtons: PhaseButton[] = [
  { id: 'Mythos', label: 'u', color: '#ffffff' },
  { id: 'Investigation', label: 'u', color: '#ff7800' },
  { id: 'Enemy', label: 'u', color: '#e011ff' },
  { id: 'Upkeep', label: 'u', color: '#ffe400' },
]

/** 调查员额外标记（每轮一次）选项 */
export const extraTokenOptions: I18nOption[] = [
  { value: 'Activate', i18nKey: 'ttsScriptEditor.options.extraToken.activate' },
  { value: 'Engage', i18nKey: 'ttsScriptEditor.options.extraToken.engage' },
  { value: 'Evade', i18nKey: 'ttsScriptEditor.options.extraToken.evade' },
  { value: 'Explore', i18nKey: 'ttsScriptEditor.options.extraToken.explore' },
  { value: 'Fight', i18nKey: 'ttsScriptEditor.options.extraToken.fight' },
  { value: 'FreeTrigger', i18nKey: 'ttsScriptEditor.options.extraToken.freeTrigger' },
  { value: 'Investigate', i18nKey: 'ttsScriptEditor.options.extraToken.investigate' },
  { value: 'Move', i18nKey: 'ttsScriptEditor.options.extraToken.move' },
  { value: 'Parley', i18nKey: 'ttsScriptEditor.options.extraToken.parley' },
  { value: 'PlayItem', i18nKey: 'ttsScriptEditor.options.extraToken.playItem' },
  { value: 'Reaction', i18nKey: 'ttsScriptEditor.options.extraToken.reaction' },
  { value: 'Resource', i18nKey: 'ttsScriptEditor.options.extraToken.resource' },
  { value: 'Scan', i18nKey: 'ttsScriptEditor.options.extraToken.scan' },
  { value: 'Spell', i18nKey: 'ttsScriptEditor.options.extraToken.spell' },
  { value: 'Tome', i18nKey: 'ttsScriptEditor.options.extraToken.tome' },
  { value: 'Guardian', i18nKey: 'ttsScriptEditor.options.extraToken.guardian' },
  { value: 'Mystic', i18nKey: 'ttsScriptEditor.options.extraToken.mystic' },
  { value: 'Neutral', i18nKey: 'ttsScriptEditor.options.extraToken.neutral' },
  { value: 'Rogue', i18nKey: 'ttsScriptEditor.options.extraToken.rogue' },
  { value: 'Seeker', i18nKey: 'ttsScriptEditor.options.extraToken.seeker' },
  { value: 'Survivor', i18nKey: 'ttsScriptEditor.options.extraToken.survivor' },
]

/** 入场标记「令牌」类型（决定下方可选的子类型）；值小写，与后端一致 */
export const tokenTypeOptions: I18nOption[] = [
  { value: 'resource', i18nKey: 'ttsScriptEditor.options.tokenTypes.resource' },
  { value: 'damage', i18nKey: 'ttsScriptEditor.options.tokenTypes.damage' },
  { value: 'horror', i18nKey: 'ttsScriptEditor.options.tokenTypes.horror' },
  { value: 'doom', i18nKey: 'ttsScriptEditor.options.tokenTypes.doom' },
  { value: 'clue', i18nKey: 'ttsScriptEditor.options.tokenTypes.clue' },
]

/** token=resource 时的子类型选项 */
export const resourceTypeOptions: I18nOption[] = [
  { value: 'Ammo', i18nKey: 'ttsScriptEditor.options.resourceTypes.ammo' },
  { value: 'Resource', i18nKey: 'ttsScriptEditor.options.resourceTypes.resource' },
  { value: 'Bounty', i18nKey: 'ttsScriptEditor.options.resourceTypes.bounty' },
  { value: 'Charge', i18nKey: 'ttsScriptEditor.options.resourceTypes.charge' },
  { value: 'Evidence', i18nKey: 'ttsScriptEditor.options.resourceTypes.evidence' },
  { value: 'Secret', i18nKey: 'ttsScriptEditor.options.resourceTypes.secret' },
  { value: 'Supply', i18nKey: 'ttsScriptEditor.options.resourceTypes.supply' },
  { value: 'Offering', i18nKey: 'ttsScriptEditor.options.resourceTypes.offering' },
]

/** token 非 resource 时的固定子类型（首字母大写，与后端一致） */
export const fixedTokenTypeMap: Record<string, I18nOption> = {
  damage: { value: 'Damage', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.damage' },
  horror: { value: 'Horror', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.horror' },
  doom: { value: 'Doom', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.doom' },
  clue: { value: 'Clue', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.clue' },
}

/** 给定 token 类型，返回可选的子类型选项 */
export function typeOptionsForToken(token: string): I18nOption[] {
  if (token === 'resource') return resourceTypeOptions
  const fixed = fixedTokenTypeMap[token]
  return fixed ? [fixed] : []
}

/** 封印可选混沌标记（与后端 lua.rs ALLOWED_CHAOS_TOKENS 一致） */
export const chaosTokens: string[] = [
  'Elder Sign', '+1', '0', '-1', '-2', '-3', '-4', '-5', '-6', '-7', '-8',
  'Skull', 'Cultist', 'Tablet', 'Elder Thing', 'Auto-fail', 'Bless', 'Curse', 'Frost',
]

/** 地点图标选项（值为中文，后端 map_icon 转 TTS 名）；标签含 emoji 为原文数据 */
export const locationIconOptions: { value: string; label: string }[] = [
  { value: '绿菱', label: '🔶 绿菱' },
  { value: '暗红漏斗', label: '🔴 暗红漏斗' },
  { value: '橙心', label: '🧡 橙心' },
  { value: '浅褐水滴', label: '🟤 浅褐水滴' },
  { value: '深紫星', label: '🟣 深紫星' },
  { value: '深绿斜二', label: '🟢 深绿斜二' },
  { value: '深蓝T', label: '🔷 深蓝T' },
  { value: '紫月', label: '🌙 紫月' },
  { value: '红十', label: '➕ 红十' },
  { value: '红方', label: '🟥 红方' },
  { value: '蓝三角', label: '🔺 蓝三角' },
  { value: '褐扭', label: '🌀 褐扭' },
  { value: '青花', label: '🌸 青花' },
  { value: '黄圆', label: '🟡 黄圆' },
]
