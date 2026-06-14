import { describe, it, expect } from 'vitest'
import zh from '../../shared/i18n/zh/deckOptionEditor'
import {
  typeOptions,
  factionOptions,
  slotOptions,
  usesOptions,
  deckSizeOptions,
  atLeastConditionOptions,
  detectSelection,
  selectionPatch,
  type I18nOption,
} from './deckOptionsOptions'

/** 按点路径解析 zh 文案；i18nKey 形如 'deckOptionEditor.xxx.yyy' */
function resolve(key: string): unknown {
  const path = key.replace(/^deckOptionEditor\./, '').split('.')
  return path.reduce<unknown>(
    (acc, k) => (acc && typeof acc === 'object' ? (acc as Record<string, unknown>)[k] : undefined),
    zh,
  )
}

const tables: [string, I18nOption[]][] = [
  ['typeOptions', typeOptions],
  ['factionOptions', factionOptions],
  ['slotOptions', slotOptions],
  ['usesOptions', usesOptions],
  ['deckSizeOptions', deckSizeOptions],
  ['atLeastConditionOptions', atLeastConditionOptions],
]

describe('码表', () => {
  it.each(tables)('%s 非空', (_name, table) => {
    expect(table.length).toBeGreaterThan(0)
  })
  it.each(tables)('%s 的 i18nKey 均能解析到 zh 文案', (_name, table) => {
    for (const o of table) {
      expect(resolve(o.i18nKey), o.i18nKey).toBeTruthy()
    }
  })
  it('deckSizeOptions 值为字符串', () => {
    for (const o of deckSizeOptions) expect(typeof o.value).toBe('string')
  })
})

describe('detectSelection', () => {
  it('按互斥键探测机制', () => {
    expect(detectSelection({})).toBe('none')
    expect(detectSelection({ faction_select: ['guardian'] })).toBe('faction')
    expect(detectSelection({ deck_size_select: ['30'] })).toBe('deckSize')
    expect(detectSelection({ option_select: [{ id: 'a', name: 'A' }] })).toBe('option')
  })
})

describe('selectionPatch', () => {
  it('切换机制：目标键置空数组、其余置 undefined', () => {
    expect(selectionPatch('faction')).toEqual({
      faction_select: [],
      deck_size_select: undefined,
      option_select: undefined,
    })
    expect(selectionPatch('none')).toEqual({
      faction_select: undefined,
      deck_size_select: undefined,
      option_select: undefined,
    })
  })
})
