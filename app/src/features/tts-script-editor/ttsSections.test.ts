import { describe, it, expect } from 'vitest'
import { visibleSections } from './ttsSections'

describe('visibleSections', () => {
  it('调查员：含 investigator，不含 seal', () => {
    expect(visibleSections('调查员')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'investigator', 'preview',
    ])
  })

  it('支援卡/事件卡：含 seal，不含 basicNotice', () => {
    const want = ['scriptId', 'entryTokens', 'gameStart', 'seal', 'preview']
    expect(visibleSections('支援卡')).toEqual(want)
    expect(visibleSections('事件卡')).toEqual(want)
  })

  it('地点卡：含 location 与 seal', () => {
    expect(visibleSections('地点卡')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'location', 'seal', 'preview',
    ])
  })

  it('定制卡：仅绑定 + 升级坐标 + 预览，无 seal/entryTokens', () => {
    expect(visibleSections('定制卡')).toEqual(['scriptId', 'customBind', 'upgradeAuto', 'preview'])
  })

  it('调查员小卡：仅绑定 + 预览', () => {
    expect(visibleSections('调查员小卡')).toEqual(['scriptId', 'miniBind', 'preview'])
  })

  it('其他类型：含 basicNotice 与 seal', () => {
    expect(visibleSections('技能卡')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'seal', 'basicNotice', 'preview',
    ])
    expect(visibleSections('玩家卡背')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'seal', 'basicNotice', 'preview',
    ])
  })

  it('seal 排除调查员/定制卡/调查员小卡', () => {
    for (const tp of ['调查员', '定制卡', '调查员小卡']) {
      expect(visibleSections(tp)).not.toContain('seal')
    }
  })
})
