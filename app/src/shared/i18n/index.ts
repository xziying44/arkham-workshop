// i18n 初始化（react-i18next）：语言包数据从旧前端原样迁移
import i18n from 'i18next'
import { initReactI18next } from 'react-i18next'
import zh from './zh'
import en from './en'

i18n.use(initReactI18next).init({
  resources: {
    zh: { translation: zh },
    en: { translation: en },
  },
  lng: 'zh',
  fallbackLng: 'zh',
  interpolation: { escapeValue: false },
})

export default i18n

// 运行时切换语言（持久化由配置服务负责）
export const setLanguage = (locale: string) => {
  i18n.changeLanguage(locale)
}

export const getCurrentLanguage = () => i18n.language
