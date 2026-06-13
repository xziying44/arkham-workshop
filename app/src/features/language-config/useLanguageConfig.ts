// 多语言配置加载/编辑/保存
import { useCallback, useEffect, useState } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import {
  getLanguageConfig,
  saveLanguageConfig,
  type LanguageEntry,
} from '../../shared/api/language'

const FONT_CATEGORIES = [
  'title',
  'subtitle',
  'card_type',
  'trait',
  'bold',
  'body',
  'flavor',
  'collection_info',
] as const

/** 新建空语言项（各字体类别给定默认结构） */
function emptyEntry(): LanguageEntry {
  const fonts = Object.fromEntries(
    FONT_CATEGORIES.map((c) => [c, { name: '', size_percent: 1.0, vertical_offset: 0 }]),
  ) as LanguageEntry['fonts']
  return { name: '新语言', code: 'xx', fonts, texts: {} }
}

export interface UseLanguageConfig {
  config: LanguageEntry[]
  fonts: string[]
  fontsDir: string
  fontsDirIsWorkspace: boolean
  loading: boolean
  saving: boolean
  reload: () => Promise<void>
  save: () => Promise<void>
  addLanguage: () => void
  removeLanguage: (index: number) => void
  updateLanguage: (index: number, patch: Partial<LanguageEntry>) => void
}

export function useLanguageConfig(): UseLanguageConfig {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [config, setConfig] = useState<LanguageEntry[]>([])
  const [fonts, setFonts] = useState<string[]>([])
  const [fontsDir, setFontsDir] = useState('')
  const [fontsDirIsWorkspace, setFontsDirIsWorkspace] = useState(false)
  const [loading, setLoading] = useState(false)
  const [saving, setSaving] = useState(false)

  const reload = useCallback(async () => {
    setLoading(true)
    try {
      const res = await getLanguageConfig()
      setConfig(res.config ?? [])
      setFonts(res.fonts ?? [])
      setFontsDir(res.fontsDir ?? '')
      setFontsDirIsWorkspace(res.fontsDirIsWorkspace ?? false)
    } catch (e) {
      message.error(`${t('languageConfig.messages.loadFailed')}: ${String(e)}`)
    } finally {
      setLoading(false)
    }
  }, [message, t])

  useEffect(() => {
    void reload()
  }, [reload])

  const save = useCallback(async () => {
    setSaving(true)
    try {
      await saveLanguageConfig(config)
      message.success(t('languageConfig.messages.saveSuccess'))
    } catch (e) {
      message.error(`${t('languageConfig.messages.saveFailed')}: ${String(e)}`)
    } finally {
      setSaving(false)
    }
  }, [config, message, t])

  const addLanguage = useCallback(() => {
    setConfig((prev) => [...prev, emptyEntry()])
  }, [])

  const removeLanguage = useCallback((index: number) => {
    setConfig((prev) => prev.filter((_, i) => i !== index))
  }, [])

  const updateLanguage = useCallback((index: number, patch: Partial<LanguageEntry>) => {
    setConfig((prev) => prev.map((e, i) => (i === index ? { ...e, ...patch } : e)))
  }, [])

  return {
    config,
    fonts,
    fontsDir,
    fontsDirIsWorkspace,
    loading,
    saving,
    reload,
    save,
    addLanguage,
    removeLanguage,
    updateLanguage,
  }
}

export { FONT_CATEGORIES }
