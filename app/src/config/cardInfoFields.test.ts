import { describe, it, expect } from 'vitest'
import { cardInfoFields } from './cardInfoFields'

describe('cardInfoFields（通用卡牌信息元数据）', () => {
  it('恰好 8 个字段且键序固定', () => {
    expect(cardInfoFields.map((f) => f.key)).toEqual([
      'illustrator',
      'footer_copyright',
      'card_number',
      'encounter_group_number',
      'footer_icon_path',
      'footer_icon_font',
      'investigator_footer_type',
      'quantity',
    ])
  })
  it('不含已在基础组的 page_number', () => {
    expect(cardInfoFields.some((f) => f.key === 'page_number')).toBe(false)
  })
  it('调查员页脚样式为 select、仅调查员卡可见、含 normal/bigart', () => {
    const f = cardInfoFields.find((x) => x.key === 'investigator_footer_type')!
    expect(f.type).toBe('select')
    expect(f.showCondition).toEqual({ field: 'type', value: '调查员', operator: 'equals' })
    expect(f.options?.map((o) => o.value)).toEqual(['normal', 'bigart'])
  })
  it('数量为 number 且最小 0', () => {
    const q = cardInfoFields.find((x) => x.key === 'quantity')!
    expect(q.type).toBe('number')
    expect(q.min).toBe(0)
  })
})
