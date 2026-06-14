// 牌库选项编辑器码表（纯数据）与选择机制工具（纯函数）。
// 取值均为小写 i18n 码，与 deckOptionEditor 命名空间一致，亦即 arkham.build 消费的 ArkhamDB 原生码。
import type { DeckOption } from './deckOptions'

/** {value, i18nKey} 选项：组件映射为 antd {value, label:t(i18nKey)} */
export interface I18nOption {
  value: string
  i18nKey: string
}

/** 卡牌类型 */
export const typeOptions: I18nOption[] = [
  { value: 'asset', i18nKey: 'deckOptionEditor.cardTypes.asset' },
  { value: 'event', i18nKey: 'deckOptionEditor.cardTypes.event' },
  { value: 'skill', i18nKey: 'deckOptionEditor.cardTypes.skill' },
]

/** 职阶 */
export const factionOptions: I18nOption[] = [
  { value: 'guardian', i18nKey: 'deckOptionEditor.factions.guardian' },
  { value: 'seeker', i18nKey: 'deckOptionEditor.factions.seeker' },
  { value: 'rogue', i18nKey: 'deckOptionEditor.factions.rogue' },
  { value: 'mystic', i18nKey: 'deckOptionEditor.factions.mystic' },
  { value: 'survivor', i18nKey: 'deckOptionEditor.factions.survivor' },
  { value: 'neutral', i18nKey: 'deckOptionEditor.factions.neutral' },
]

/** 槽位 */
export const slotOptions: I18nOption[] = [
  { value: 'hand', i18nKey: 'deckOptionEditor.slotOptions.hand' },
  { value: 'arcane', i18nKey: 'deckOptionEditor.slotOptions.arcane' },
  { value: 'accessory', i18nKey: 'deckOptionEditor.slotOptions.accessory' },
  { value: 'body', i18nKey: 'deckOptionEditor.slotOptions.body' },
  { value: 'ally', i18nKey: 'deckOptionEditor.slotOptions.ally' },
  { value: 'tarot', i18nKey: 'deckOptionEditor.slotOptions.tarot' },
  { value: 'sanity', i18nKey: 'deckOptionEditor.slotOptions.sanity' },
  { value: 'health', i18nKey: 'deckOptionEditor.slotOptions.health' },
]

/** 使用标记 */
export const usesOptions: I18nOption[] = [
  { value: 'charge', i18nKey: 'deckOptionEditor.usesOptions.charge' },
  { value: 'ammo', i18nKey: 'deckOptionEditor.usesOptions.ammo' },
  { value: 'supply', i18nKey: 'deckOptionEditor.usesOptions.supply' },
  { value: 'secret', i18nKey: 'deckOptionEditor.usesOptions.secret' },
  { value: 'resource', i18nKey: 'deckOptionEditor.usesOptions.resource' },
  { value: 'evidence', i18nKey: 'deckOptionEditor.usesOptions.evidence' },
  { value: 'offering', i18nKey: 'deckOptionEditor.usesOptions.offering' },
]

/** 牌库大小（值为字符串，对齐 arkham.build deck_size_select: string[]） */
export const deckSizeOptions: I18nOption[] = [
  { value: '20', i18nKey: 'deckOptionEditor.deckSizes.20' },
  { value: '25', i18nKey: 'deckOptionEditor.deckSizes.25' },
  { value: '30', i18nKey: 'deckOptionEditor.deckSizes.30' },
  { value: '35', i18nKey: 'deckOptionEditor.deckSizes.35' },
  { value: '40', i18nKey: 'deckOptionEditor.deckSizes.40' },
  { value: '50', i18nKey: 'deckOptionEditor.deckSizes.50' },
]

/** atleast 条件类型计数项 */
export const atLeastConditionOptions: I18nOption[] = [
  { value: 'factions', i18nKey: 'deckOptionEditor.factionCount' },
  { value: 'types', i18nKey: 'deckOptionEditor.typeCount' },
  { value: 'traits', i18nKey: 'deckOptionEditor.traitCount' },
]

/** 选择机制种类 */
export type SelectionKind = 'none' | 'faction' | 'deckSize' | 'option'

/** 从选项探测当前选择机制（faction_select/deck_size_select/option_select 互斥） */
export function detectSelection(opt: DeckOption): SelectionKind {
  if (opt.faction_select) return 'faction'
  if (opt.deck_size_select) return 'deckSize'
  if (opt.option_select) return 'option'
  return 'none'
}

/** 切换机制：目标键置空数组、其余两键置 undefined（序列化时省略） */
export function selectionPatch(kind: SelectionKind): Partial<DeckOption> {
  return {
    faction_select: kind === 'faction' ? [] : undefined,
    deck_size_select: kind === 'deckSize' ? [] : undefined,
    option_select: kind === 'option' ? [] : undefined,
  }
}
