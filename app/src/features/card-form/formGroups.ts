import type { FormField } from '../../config/cardTypeConfigs'
import { cardFieldGroups } from '../../config/cardFieldGroups'

export interface RenderedGroup {
  /** i18n: cardEditor.groups.<key> */
  key: string
  fields: FormField[]
}

/**
 * 把已过滤可见性的字段按 cardFieldGroups 归组：
 * - 组顺序依 cardFieldGroups.default；组内顺序依各组 fields 定义；
 * - 未归入任何组的字段兜底追加到 basic 组末尾（绝不丢字段）；
 * - 丢弃归组后为空的组。
 */
export function groupFields(visibleFields: FormField[]): RenderedGroup[] {
  const byKey = new Map(visibleFields.map((field) => [field.key, field]))
  const used = new Set<string>()
  const groups: RenderedGroup[] = cardFieldGroups.default.map((g) => {
    const fields: FormField[] = []
    for (const key of g.fields) {
      const field = byKey.get(key)
      if (field && !used.has(key)) {
        fields.push(field)
        used.add(key)
      }
    }
    return { key: g.key, fields }
  })
  // 未归组字段兜底进 basic 末尾（保持输入出现顺序）
  const leftover = visibleFields.filter((field) => !used.has(field.key))
  if (leftover.length) {
    const basic = groups.find((g) => g.key === 'basic')
    if (basic) basic.fields.push(...leftover)
    else groups.unshift({ key: 'basic', fields: leftover })
  }
  return groups.filter((g) => g.fields.length > 0)
}
