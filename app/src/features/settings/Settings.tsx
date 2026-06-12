// 设置页：语言 + 配置透传（基础版，配置结构随功能阶段扩展）
import { useEffect, useState } from 'react'
import { Card, Flex, Select, Typography, App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import { getConfig, setConfig } from '../../shared/api/config'
import { getCurrentLanguage, setLanguage } from '../../shared/i18n'

export default function Settings() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [config, setLocal] = useState<Record<string, unknown>>({})

  useEffect(() => {
    getConfig().then(setLocal).catch(() => setLocal({}))
  }, [])

  const updateLang = async (lang: string) => {
    setLanguage(lang)
    const next = { ...config, language: lang }
    setLocal(next)
    try {
      await setConfig(next)
    } catch (e) {
      message.error(String(e))
    }
  }

  return (
    <Flex vertical style={{ height: '100%', padding: 24, overflow: 'auto' }} gap={16}>
      <Typography.Title level={4}>{t('settings.title')}</Typography.Title>
      <Card title={t('settings.language.title')} style={{ maxWidth: 480 }}>
        <Select
          value={(config.language as string) || getCurrentLanguage()}
          style={{ width: 200 }}
          onChange={updateLang}
          options={[
            { value: 'zh', label: '简体中文' },
            { value: 'en', label: 'English' },
          ]}
        />
      </Card>
    </Flex>
  )
}
