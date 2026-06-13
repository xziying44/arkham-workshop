// 设计 tokens：阿卡姆神秘学主题（1920 年代调查档案质感）。
// 全应用视觉的唯一来源——组件内禁止硬编码色值/间距/字号。

/** 暗色（默认）：炭墨档案室 */
export const dark = {
  // 底色层次：背景 → 面板 → 浮起
  bgBase: '#16140f',
  bgPanel: '#1e1b15',
  bgElevated: '#262219',
  // 墨色文字（暖灰，避免纯白刺眼）
  textPrimary: '#e8e0cf',
  textSecondary: '#a89e88',
  textDisabled: '#6b6354',
  // 古金强调（按钮/选中/链接）
  accent: '#b8923e',
  accentHover: '#cda758',
  accentActive: '#9c7a30',
  // 功能色（压暗以贴主题）
  success: '#7a9461',
  warning: '#c0863c',
  error: '#a85245',
  // 线条
  border: '#3a342a',
  borderSubtle: '#2b2720',
  // 数值控件身份色（低饱和，生命红/理智蓝/等级金/费用绿）
  statHealth: '#a85a4e',
  statSanity: '#5a7a9c',
  statLevel: '#b8923e',
  statCost: '#6e8a52',
} as const

/** 亮色：羊皮纸 */
export const light = {
  bgBase: '#efe7d6',
  bgPanel: '#f5efe2',
  bgElevated: '#faf6ec',
  textPrimary: '#2b2418',
  textSecondary: '#6e614f',
  textDisabled: '#a59b85',
  accent: '#8a6a24',
  accentHover: '#a3802f',
  accentActive: '#6f551c',
  success: '#5d7a45',
  warning: '#a06f28',
  error: '#94392e',
  border: '#d4c8ab',
  borderSubtle: '#e2d8bf',
  // 数值控件身份色（亮色压暗版）
  statHealth: '#8f4439',
  statSanity: '#456284',
  statLevel: '#8a6a24',
  statCost: '#56723c',
} as const

/** 字体栈 */
export const fonts = {
  /** 标题/卡名：衬线 */
  display: "'Noto Serif SC', 'Source Han Serif SC', 'Songti SC', serif",
  /** 正文/控件：无衬线 */
  body: "-apple-system, BlinkMacSystemFont, 'Segoe UI', 'PingFang SC', 'Microsoft YaHei', sans-serif",
  /** 等宽（路径/JSON） */
  mono: "'JetBrains Mono', 'SF Mono', Consolas, monospace",
} as const

/** 形状与间距 */
export const shape = {
  radius: 3,
  radiusSm: 2,
  /** 编辑器区域行高紧凑 */
  controlHeight: 30,
  controlHeightSm: 24,
} as const

export type ThemeColors = Record<keyof typeof dark, string>
