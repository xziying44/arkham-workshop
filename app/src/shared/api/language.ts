// 多语言卡牌配置命令封装
import { invoke } from '@tauri-apps/api/core'

/** 单类字体设置 */
export interface FontSetting {
  name: string
  size_percent: number
  vertical_offset: number
}

/** 字体类别键（与渲染引擎一致） */
export type FontCategory =
  | 'title'
  | 'subtitle'
  | 'card_type'
  | 'trait'
  | 'bold'
  | 'body'
  | 'flavor'
  | 'collection_info'

/** 单语言配置项 */
export interface LanguageEntry {
  name: string
  code: string
  fonts: Record<FontCategory, FontSetting>
  texts: Record<string, string>
  [key: string]: unknown
}

/** GET 返回结构 */
export interface LanguageConfigResult {
  config: LanguageEntry[]
  fonts: string[]
  fontsDir: string
  fontsDirIsWorkspace: boolean
}

/** 读取多语言配置（含可用字体显示名） */
export const getLanguageConfig = () =>
  invoke<LanguageConfigResult>('get_language_config')

/** 保存多语言配置 */
export const saveLanguageConfig = (config: LanguageEntry[]) =>
  invoke<void>('save_language_config', { config })
