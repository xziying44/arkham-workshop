// 首访语言选择弹窗（localStorage 标记，对等旧 LanguageWelcomeModal.vue）
import { useState } from 'react'
import { Button, Modal, Space, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import { setLanguage } from '../../shared/i18n'

const STORAGE_KEY = 'arkham-language-selected'

export default function LanguageWelcomeModal() {
  const { t } = useTranslation()
  const [open, setOpen] = useState(() => !localStorage.getItem(STORAGE_KEY))

  const choose = (locale: string) => {
    setLanguage(locale)
    localStorage.setItem(STORAGE_KEY, locale)
    setOpen(false)
  }

  return (
    <Modal open={open} footer={null} closable={false} centered width={360}>
      <Space direction="vertical" align="center" style={{ width: '100%' }}>
        <Typography.Title level={4}>{t('languageWelcome.title')}</Typography.Title>
        <Button type="primary" block onClick={() => choose('zh')}>
          简体中文
        </Button>
        <Button block onClick={() => choose('en')}>
          English
        </Button>
      </Space>
    </Modal>
  )
}
