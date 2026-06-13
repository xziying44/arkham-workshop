import { describe, it, expect } from 'vitest'
import { computeFitScale, clampScale, ZOOM_MIN, ZOOM_MAX } from './imageViewerMath'

describe('computeFitScale', () => {
  it('图大于容器时取较小比例缩到完整可见', () => {
    // 容器 200x200（减边距后 168x136），图 400x400 → 取 min 比例
    const s = computeFitScale({ w: 200, h: 200 }, { w: 400, h: 400 })
    expect(s).toBeCloseTo(136 / 400, 5)
  })
  it('图小于容器时不放大，封顶 1', () => {
    expect(computeFitScale({ w: 800, h: 800 }, { w: 100, h: 100 })).toBe(1)
  })
  it('非法尺寸返回 1 兜底', () => {
    expect(computeFitScale({ w: 0, h: 0 }, { w: 100, h: 100 })).toBe(1)
    expect(computeFitScale({ w: 200, h: 200 }, { w: 0, h: 0 })).toBe(1)
  })
})

describe('clampScale', () => {
  it('钳制到 [ZOOM_MIN, ZOOM_MAX]', () => {
    expect(clampScale(99)).toBe(ZOOM_MAX)
    expect(clampScale(0)).toBe(ZOOM_MIN)
    expect(clampScale(1.5)).toBe(1.5)
  })
})
