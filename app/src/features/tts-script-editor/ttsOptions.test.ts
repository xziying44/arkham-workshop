import { describe, it, expect } from 'vitest'
import {
  defaultPhaseButtons,
  chaosTokens,
  tokenTypeOptions,
  resourceTypeOptions,
  locationIconOptions,
} from './ttsOptions'

describe('ttsOptions', () => {
  it('defaultPhaseButtons 与后端 lua.rs 默认四阶段逐字一致', () => {
    expect(defaultPhaseButtons).toEqual([
      { id: 'Mythos', label: 'u', color: '#ffffff' },
      { id: 'Investigation', label: 'u', color: '#ff7800' },
      { id: 'Enemy', label: 'u', color: '#e011ff' },
      { id: 'Upkeep', label: 'u', color: '#ffe400' },
    ])
  })

  it('chaosTokens 含 19 个标记且包含 Frost', () => {
    expect(chaosTokens).toHaveLength(19)
    expect(chaosTokens).toContain('Frost')
    expect(chaosTokens[0]).toBe('Elder Sign')
  })

  it('tokenTypeOptions 值与后端一致（小写）', () => {
    expect(tokenTypeOptions.map((o) => o.value)).toEqual([
      'resource', 'damage', 'horror', 'doom', 'clue',
    ])
  })

  it('resourceTypeOptions 含 8 种资源子类型', () => {
    expect(resourceTypeOptions.map((o) => o.value)).toEqual([
      'Ammo', 'Resource', 'Bounty', 'Charge', 'Evidence', 'Secret', 'Supply', 'Offering',
    ])
  })

  it('locationIconOptions 值为中文（供后端 map_icon 映射）', () => {
    expect(locationIconOptions.map((o) => o.value)).toContain('绿菱')
    expect(locationIconOptions).toHaveLength(14)
  })
})
