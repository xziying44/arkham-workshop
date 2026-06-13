import { describe, it, expect } from 'vitest'
import { groupFields } from './formGroups'
import type { FormField } from '../../config/cardTypeConfigs'

const f = (key: string): FormField => ({ key, name: key, type: 'text' })

describe('groupFields', () => {
  it('按组归类并丢弃空组', () => {
    const groups = groupFields([f('name'), f('cost')])
    expect(groups.map((g) => g.key)).toEqual(['basic', 'stats'])
    expect(groups[0].fields.map((x) => x.key)).toEqual(['name'])
    expect(groups[1].fields.map((x) => x.key)).toEqual(['cost'])
  })

  it('未归组字段兜底进 basic 末尾', () => {
    const groups = groupFields([f('name'), f('mystery_field')])
    const basic = groups.find((g) => g.key === 'basic')!
    expect(basic.fields.map((x) => x.key)).toEqual(['name', 'mystery_field'])
  })

  it('组内顺序依 cardFieldGroups 定义而非输入顺序', () => {
    // cardFieldGroups.basic 中 name 在 class 之前
    const groups = groupFields([f('class'), f('name')])
    const basic = groups.find((g) => g.key === 'basic')!
    expect(basic.fields.map((x) => x.key)).toEqual(['name', 'class'])
  })

  it('全部未归组时仅返回 basic', () => {
    const groups = groupFields([f('foo'), f('bar')])
    expect(groups.map((g) => g.key)).toEqual(['basic'])
    expect(groups[0].fields.map((x) => x.key)).toEqual(['foo', 'bar'])
  })
})
