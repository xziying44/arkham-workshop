import { describe, it, expect } from 'vitest'
import { getTtsConfig, patchTtsConfig, randomScriptId } from './ttsConfig'

describe('getTtsConfig', () => {
  it('无 tts_config 时回默认 v2 配置', () => {
    expect(getTtsConfig(null)).toEqual({ version: 'v2' })
    expect(getTtsConfig({})).toEqual({ version: 'v2' })
  })

  it('读取已有配置并强制 version=v2', () => {
    const card = { tts_config: { version: 'v1', script_id: 'ABCD' } }
    expect(getTtsConfig(card)).toEqual({ version: 'v2', script_id: 'ABCD' })
  })
})

describe('patchTtsConfig', () => {
  it('浅合并并始终带 version=v2', () => {
    const cfg = { version: 'v2' as const, script_id: 'X' }
    const next = patchTtsConfig(cfg, { gameStart: { startsInPlay: true } })
    expect(next).toEqual({ version: 'v2', script_id: 'X', gameStart: { startsInPlay: true } })
  })

  it('不可变：不修改原对象', () => {
    const cfg = { version: 'v2' as const, script_id: 'X' }
    patchTtsConfig(cfg, { script_id: 'Y' })
    expect(cfg.script_id).toBe('X')
  })
})

describe('randomScriptId', () => {
  it('返回 8 位大写十六进制', () => {
    expect(randomScriptId()).toMatch(/^[0-9A-F]{8}$/)
  })
})
