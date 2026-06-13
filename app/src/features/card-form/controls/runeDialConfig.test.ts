import { describe, it, expect } from 'vitest'
import { clampInput, displayValue } from './runeDialConfig'

describe('clampInput', () => {
  it('生命/理智自定义值钳制在 1-99', () => {
    expect(clampInput('health', 0)).toBe(1)
    expect(clampInput('health', 150)).toBe(99)
    expect(clampInput('sanity', 7)).toBe(7)
  })
  it('费用自定义值钳制在 0-99', () => {
    expect(clampInput('cost', -5)).toBe(0)
    expect(clampInput('cost', 200)).toBe(99)
  })
})

describe('displayValue（去 emoji 后的克制符号）', () => {
  it('-1 显示破折号', () => {
    expect(displayValue('health', -1)).toBe('–')
  })
  it('-2 按主题区分：费用 X / 等级 定 / 其余 ∞', () => {
    expect(displayValue('cost', -2)).toBe('X')
    expect(displayValue('level', -2)).toBe('定')
    expect(displayValue('sanity', -2)).toBe('∞')
  })
  it('普通数值原样', () => {
    expect(displayValue('health', 4)).toBe('4')
  })
})
