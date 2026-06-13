// 符文转盘配置：主题色 / 环形按钮布局 / 取值显示与输入范围（对等旧 RuneDial.vue）

export type DialTheme = 'health' | 'sanity' | 'level' | 'cost'

/** 主题辨识色（生命红/理智蓝/等级金/费用绿，领域常量非主题 token） */
export const DIAL_COLORS: Record<DialTheme, string> = {
  health: '#c0392b',
  sanity: '#3b6ea5',
  level: '#c9a227',
  cost: '#5d8a3a',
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
      return [...digits(1, 9), { val: -1, txt: '➖' }, { val: -2, txt: '♾️' }, { val: 'edit', txt: '✎' }]
    case 'cost':
      return [
        ...digits(1, 9),
        { val: 0, txt: '0' },
        { val: -1, txt: '➖' },
        { val: -2, txt: 'X' },
        { val: 'edit', txt: '✎' },
      ]
    case 'level':
      return [...digits(1, 5), { val: 0, txt: '0' }, { val: -1, txt: '➖' }, { val: -2, txt: '🧩' }]
  }
}

/** 核心区显示值（-1=无、-2 按主题区分） */
export function displayValue(theme: DialTheme, value: number): string {
  if (value === -1) return '➖'
  if (value === -2) {
    if (theme === 'cost') return 'X'
    if (theme === 'level') return '🧩'
    return '♾️'
  }
  return String(value)
}

/** 自定义输入范围限制：生命/理智 1-99，费用 0-99 */
export function clampInput(theme: DialTheme, raw: number): number {
  const min = theme === 'cost' ? 0 : 1
  return Math.min(99, Math.max(min, raw))
}

/** 环形按钮坐标（半径 75，起始角 -60°，均匀分布） */
export function buttonPosition(index: number, total: number): { left: string; top: string } {
  const rad = ((index * (360 / total) - 60) * Math.PI) / 180
  const x = Math.cos(rad) * 75
  const y = Math.sin(rad) * 75
  return { left: `calc(50% + ${x}px - 18px)`, top: `calc(50% + ${y}px - 18px)` }
}
