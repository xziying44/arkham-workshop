import { describe, it, expect } from 'vitest'
import zh from '../../shared/i18n/zh/workspace'
import { MOBILE_VIEWS } from './mobileViews'

/** 按点路径解析 zh 文案；key 形如 'workspace.mobileTab.file' */
function resolve(key: string): unknown {
  const path = key.replace(/^workspace\./, '').split('.')
  return path.reduce<unknown>(
    (acc, k) => (acc && typeof acc === 'object' ? (acc as Record<string, unknown>)[k] : undefined),
    zh,
  )
}

describe('MOBILE_VIEWS', () => {
  it('按 文件→编辑→预览 顺序定义三视图', () => {
    expect(MOBILE_VIEWS.map((v) => v.id)).toEqual(['file', 'edit', 'preview'])
  })

  it('每个视图的 labelKey 在 zh 文案中可解析为字符串', () => {
    for (const v of MOBILE_VIEWS) {
      expect(typeof resolve(v.labelKey)).toBe('string')
    }
  })

  it('每个视图的 icon 在允许集合内', () => {
    const allowed = ['folder', 'edit', 'picture']
    for (const v of MOBILE_VIEWS) {
      expect(allowed).toContain(v.icon)
    }
  })
})
