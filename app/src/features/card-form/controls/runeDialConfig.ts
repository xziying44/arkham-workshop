// 符文转盘配置：主题色 / 环形按钮布局 / 取值显示与输入范围（对等旧 RuneDial.vue）

export type DialTheme = 'health' | 'sanity' | 'level' | 'cost'

/** 主题辨识色：引用主题 CSS 变量（禁止硬编码色值，见 tokens.ts 的 stat 色组） */
export const DIAL_COLOR_VARS: Record<DialTheme, string> = {
  health: 'var(--ak-stat-health)',
  sanity: 'var(--ak-stat-sanity)',
  level: 'var(--ak-stat-level)',
  cost: 'var(--ak-stat-cost)',
}

export interface DialButton {
  /** 数值；'edit' 表示进入自定义输入模式 */
  val: number | 'edit'
  txt: string
}

/** 各主题的转盘按钮（-1=无、-2=∞/X/定制；level 无自定义输入） */
export function dialButtons(theme: DialTheme): DialButton[] {
  const digits = (from: number, to: number): DialButton[] =>
    Array.from({ length: to - from + 1 }, (_, i) => ({ val: from + i, txt: String(from + i) }))
  switch (theme) {
    case 'health':
    case 'sanity':
      return [...digits(1, 9), { val: -1, txt: '无' }, { val: -2, txt: '∞' }, { val: 'edit', txt: '自定义' }]
    case 'cost':
      return [
        ...digits(1, 9),
        { val: 0, txt: '0' },
        { val: -1, txt: '无' },
        { val: -2, txt: 'X' },
        { val: 'edit', txt: '自定义' },
      ]
    case 'level':
      return [...digits(1, 5), { val: 0, txt: '0' }, { val: -1, txt: '无' }, { val: -2, txt: '定制' }]
  }
}

/** 核心区显示值（chip 紧凑显示，-1=破折号、-2 按主题区分） */
export function displayValue(theme: DialTheme, value: number): string {
  if (value === -1) return '–'
  if (value === -2) {
    if (theme === 'cost') return 'X'
    if (theme === 'level') return '定'
    return '∞'
  }
  return String(value)
}

/** 自定义输入范围限制：生命/理智 1-99，费用 0-99 */
export function clampInput(theme: DialTheme, raw: number): number {
  const min = theme === 'cost' ? 0 : 1
  return Math.min(99, Math.max(min, raw))
}
