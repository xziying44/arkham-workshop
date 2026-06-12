// 关于页
import { Flex, Typography } from 'antd'
import { useTranslation } from 'react-i18next'

export default function About() {
  const { t } = useTranslation()
  return (
    <Flex vertical align="center" justify="center" style={{ height: '100%' }}>
      <Typography.Title level={3}>{t('home.title')}</Typography.Title>
      <Typography.Paragraph type="secondary">
        Tauri + Rust 重构版（arkham-workshop）
      </Typography.Paragraph>
    </Flex>
  )
}
