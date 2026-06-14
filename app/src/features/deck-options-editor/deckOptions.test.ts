import { describe, it, expect } from 'vitest'
import {
  getDeckOptions,
  addOption,
  removeOption,
  moveOption,
  patchOption,
  type DeckOption,
} from './deckOptions'

describe('getDeckOptions', () => {
  it('无 deck_options 返回空数组', () => {
    expect(getDeckOptions(null)).toEqual([])
    expect(getDeckOptions({})).toEqual([])
  })
  it('已有数组原样返回（同引用，不可变）', () => {
    const arr = [{ id: 'a' }]
    expect(getDeckOptions({ deck_options: arr })).toBe(arr)
  })
})

describe('addOption', () => {
  it('追加空白选项并返回新数组，不改原数组', () => {
    const list: DeckOption[] = [{ id: 'a' }]
    const next = addOption(list)
    expect(next).toHaveLength(2)
    expect(next[1]).toEqual({})
    expect(list).toHaveLength(1)
  })
})

describe('removeOption', () => {
  it('删除指定项，不改原数组', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(removeOption(list, 0)).toEqual([{ id: 'b' }])
    expect(list).toHaveLength(2)
  })
})

describe('moveOption', () => {
  it('下移交换相邻项', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 0, 1)).toEqual([{ id: 'b' }, { id: 'a' }])
  })
  it('首项上移为 no-op（返回原引用）', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 0, -1)).toBe(list)
  })
  it('末项下移为 no-op（返回原引用）', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 1, 1)).toBe(list)
  })
})

describe('patchOption', () => {
  it('仅目标项浅合并，其余引用不变，原对象不改', () => {
    const a = { id: 'a' }
    const b = { id: 'b' }
    const next = patchOption([a, b], 0, { name: 'A' })
    expect(next[0]).toEqual({ id: 'a', name: 'A' })
    expect(next[1]).toBe(b)
    expect(a).toEqual({ id: 'a' })
  })
  it('非破坏式往返：保留无 UI 的冷门字段', () => {
    const list: DeckOption[] = [{ id: 'a', tag: ['st'], buildql_query: 'x' }]
    const next = patchOption(list, 0, { name: 'A' })
    expect(next[0]).toEqual({ id: 'a', name: 'A', tag: ['st'], buildql_query: 'x' })
  })
})
