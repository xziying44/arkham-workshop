// 牌库选项读写：deck_options 为调查员卡根级数组，统一经此处不可变 helper 修改。
// 硬不变量：增删改一律 { ...existing, ...patch }，永不从零重建选项，
// 故 tag/buildql_query/virtual/error 等无 UI 的冷门字段编辑时天然原样往返、不丢失。
import type { CardData } from '../../shared/store/workspace'

/** option_select 子项（高级属性选择，对齐 arkham.build OptionSelectSchema） */
export interface OptionSelectItem {
  id: string
  name: string
  type?: string[]
  trait?: string[]
  level?: { min: number; max: number }
  size?: number
  buildql_query?: string
}

/** 单条牌库构筑选项，对齐 arkham.build DeckOptionSchema */
export interface DeckOption {
  id?: string
  name?: string
  // 基础过滤
  type?: string[]
  faction?: string[]
  trait?: string[]
  slot?: string[]
  uses?: string[]
  // 文本匹配（两个独立数组）
  text?: string[]
  text_exact?: string[]
  // 等级
  level?: { min: number; max: number }
  base_level?: { min: number; max: number }
  // 数量 / 永久性
  limit?: number
  not?: boolean
  permanent?: boolean
  // 高级规则
  atleast?: { factions?: number; types?: number; traits?: number; min: number }
  // 选择机制（互斥三选一）
  faction_select?: string[]
  deck_size_select?: string[]
  option_select?: OptionSelectItem[]
  // 冷门字段：无 UI，patch 时原样保留
  tag?: string[]
  buildql_query?: string
  virtual?: boolean
  error?: string
}

/** 读卡牌根级 deck_options；非数组（含缺省）返回空数组；已有数组原样返回 */
export function getDeckOptions(card: CardData | null): DeckOption[] {
  const raw = card?.deck_options
  return Array.isArray(raw) ? (raw as DeckOption[]) : []
}

/** 追加一个空白选项；返回新数组 */
export function addOption(list: DeckOption[]): DeckOption[] {
  return [...list, {}]
}

/** 删除 idx 处选项；返回新数组 */
export function removeOption(list: DeckOption[], idx: number): DeckOption[] {
  return list.filter((_, i) => i !== idx)
}

/** 移动 idx 处选项（dir=-1 上移 / dir=1 下移）；越界为 no-op，返回原引用 */
export function moveOption(list: DeckOption[], idx: number, dir: -1 | 1): DeckOption[] {
  const target = idx + dir
  if (target < 0 || target >= list.length) return list
  const next = [...list]
  const tmp = next[idx]
  next[idx] = next[target]
  next[target] = tmp
  return next
}

/** 浅合并补丁到 idx 处选项；永不从零重建，保留未知字段；返回新数组 */
export function patchOption(
  list: DeckOption[],
  idx: number,
  patch: Partial<DeckOption>,
): DeckOption[] {
  return list.map((opt, i) => (i === idx ? { ...opt, ...patch } : opt))
}
