// 富文本标签常量（与旧 BodyRichTextEditor 一致；渲染端正则同时支持 emoji 与中文标签）

export interface IconItem {
  key: string
  emoji: string
}

/** 图标网格（插入 emoji，labelKey 经 i18n bodyRichTextEditor.iconLabels.*） */
export const ICON_LIST: IconItem[] = [
  { key: 'unique', emoji: '🏅' },
  { key: 'reaction', emoji: '⭕' },
  { key: 'action', emoji: '➡️' },
  { key: 'free', emoji: '⚡' },
  { key: 'skull', emoji: '💀' },
  { key: 'cultist', emoji: '👤' },
  { key: 'tablet', emoji: '📜' },
  { key: 'elderThing', emoji: '👹' },
  { key: 'tentacle', emoji: '🐙' },
  { key: 'elderSign', emoji: '⭐' },
  { key: 'fist', emoji: '👊' },
  { key: 'book', emoji: '📚' },
  { key: 'foot', emoji: '🦶' },
  { key: 'brain', emoji: '🧠' },
  { key: 'wild', emoji: '❓' },
  { key: 'dot', emoji: '🔵' },
  { key: 'curse', emoji: '🌑' },
  { key: 'bless', emoji: '🌟' },
  { key: 'frost', emoji: '❄️' },
  { key: 'investigator', emoji: '🕵️' },
  { key: 'rogue', emoji: '🚶' },
  { key: 'survivor', emoji: '🏕️' },
  { key: 'guardian', emoji: '🛡️' },
  { key: 'mystic', emoji: '🧘' },
  { key: 'seeker', emoji: '🔍' },
]

/** 包裹型格式标签 */
export const WRAP_TAGS = {
  bold: { before: '【', after: '】' },
  trait: { before: '{', after: '}' },
  italic: { before: '<i>', after: '</i>' },
  center: { before: '<center>', after: '</center>' },
  right: { before: '<right>', after: '</right>' },
} as const

export type WrapTagType = keyof typeof WRAP_TAGS

/** 关键词标签（labelKey 经 i18n bodyRichTextEditor.keywordLabels.*） */
export const KEYWORDS_ZH = [
  { value: '<猎物>', labelKey: 'pre' },
  { value: '<生成>', labelKey: 'spa' },
  { value: '<强制>', labelKey: 'forced' },
  { value: '<闹鬼>', labelKey: 'haunted' },
  { value: '<目标>', labelKey: 'objective' },
  { value: '<巡逻>', labelKey: 'patrol' },
  { value: '<显现>', labelKey: 'revelation' },
]

export const KEYWORDS_EN = [
  { value: '<pre>', labelKey: 'pre' },
  { value: '<spa>', labelKey: 'spa' },
  { value: '<for>', labelKey: 'forced' },
  { value: '<hau>', labelKey: 'haunted' },
  { value: '<obj>', labelKey: 'objective' },
  { value: '<pat>', labelKey: 'patrol' },
  { value: '<rev>', labelKey: 'revelation' },
]

/** iblock 图标值（labelKey 复用 iconLabels） */
export const IBLOCK_ICONS_ZH = [
  { value: '守护者', labelKey: 'guardian' },
  { value: '探求者', labelKey: 'seeker' },
  { value: '流浪者', labelKey: 'rogue' },
  { value: '潜修者', labelKey: 'mystic' },
  { value: '生存者', labelKey: 'survivor' },
  { value: '调查员', labelKey: 'investigator' },
  { value: '反应', labelKey: 'reaction' },
  { value: '启动', labelKey: 'action' },
  { value: '免费', labelKey: 'free' },
  { value: '骷髅', labelKey: 'skull' },
  { value: '异教徒', labelKey: 'cultist' },
  { value: '石板', labelKey: 'tablet' },
  { value: '古神', labelKey: 'elderThing' },
  { value: '触手', labelKey: 'tentacle' },
  { value: '旧印', labelKey: 'elderSign' },
  { value: '脑', labelKey: 'brain' },
  { value: '书', labelKey: 'book' },
  { value: '拳', labelKey: 'fist' },
  { value: '脚', labelKey: 'foot' },
  { value: '?', labelKey: 'wild' },
  { value: '独特', labelKey: 'unique' },
  { value: 'bul', labelKey: 'dot' },
  { value: '祝福', labelKey: 'bless' },
  { value: '诅咒', labelKey: 'curse' },
  { value: '雪花', labelKey: 'frost' },
]

export const IBLOCK_ICONS_EN = [
  { value: 'gua', labelKey: 'guardian' },
  { value: 'see', labelKey: 'seeker' },
  { value: 'rog', labelKey: 'rogue' },
  { value: 'mys', labelKey: 'mystic' },
  { value: 'sur', labelKey: 'survivor' },
  { value: 'per', labelKey: 'investigator' },
  { value: 'rea', labelKey: 'reaction' },
  { value: 'act', labelKey: 'action' },
  { value: 'fre', labelKey: 'free' },
  { value: 'sku', labelKey: 'skull' },
  { value: 'cul', labelKey: 'cultist' },
  { value: 'tab', labelKey: 'tablet' },
  { value: 'mon', labelKey: 'elderThing' },
  { value: 'ten', labelKey: 'tentacle' },
  { value: 'eld', labelKey: 'elderSign' },
  { value: 'wil', labelKey: 'brain' },
  { value: 'int', labelKey: 'book' },
  { value: 'com', labelKey: 'fist' },
  { value: 'agi', labelKey: 'foot' },
  { value: 'wild', labelKey: 'wild' },
  { value: 'uni', labelKey: 'unique' },
  { value: 'bul', labelKey: 'dot' },
  { value: 'ble', labelKey: 'bless' },
  { value: 'cur', labelKey: 'curse' },
  { value: 'frost', labelKey: 'frost' },
]

export const DEFAULT_FLAVOR = { align: 'center', flex: false, padding: 0, quote: true }
export const DEFAULT_IBLOCK = { icon: '', gap: 0 }
