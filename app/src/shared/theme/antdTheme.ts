// antd 主题定制：把 design tokens 映射到 antd v5 token 系统
import type { ThemeConfig } from 'antd'
import { theme as antdTheme } from 'antd'
import { dark, light, fonts, shape, type ThemeColors } from './tokens'

function build(colors: ThemeColors, isDark: boolean): ThemeConfig {
  return {
    algorithm: isDark ? antdTheme.darkAlgorithm : antdTheme.defaultAlgorithm,
    token: {
      colorPrimary: colors.accent,
      colorSuccess: colors.success,
      colorWarning: colors.warning,
      colorError: colors.error,
      colorBgBase: colors.bgBase,
      colorBgContainer: colors.bgPanel,
      colorBgElevated: colors.bgElevated,
      colorText: colors.textPrimary,
      colorTextSecondary: colors.textSecondary,
      colorTextDisabled: colors.textDisabled,
      colorBorder: colors.border,
      colorBorderSecondary: colors.borderSubtle,
      borderRadius: shape.radius,
      borderRadiusSM: shape.radiusSm,
      controlHeight: shape.controlHeight,
      controlHeightSM: shape.controlHeightSm,
      fontFamily: fonts.body,
      // 克制的浮层阴影
      boxShadow: '0 2px 8px rgba(0,0,0,0.35)',
      motionDurationMid: '0.15s',
    },
    components: {
      Layout: {
        siderBg: colors.bgPanel,
        bodyBg: colors.bgBase,
        headerBg: colors.bgPanel,
      },
      Menu: {
        darkItemBg: 'transparent',
        itemBg: 'transparent',
        itemSelectedBg: isDark ? 'rgba(184,146,62,0.16)' : 'rgba(138,106,36,0.14)',
        itemSelectedColor: colors.accent,
      },
      Tree: {
        directoryNodeSelectedBg: isDark ? 'rgba(184,146,62,0.16)' : 'rgba(138,106,36,0.14)',
      },
      Typography: {
        fontFamilyCode: fonts.mono,
      },
    },
  }
}

export const darkTheme = build(dark, true)
export const lightTheme = build(light, false)
