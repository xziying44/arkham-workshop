// 验证 vitest 运行器接通的占位测试
import { describe, it, expect } from 'vitest'

describe('vitest runner', () => {
  it('能做基本断言', () => {
    expect(1 + 1).toBe(2)
  })
})
