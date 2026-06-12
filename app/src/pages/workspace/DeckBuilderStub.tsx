// 牌库制作占位页（功能随导出链阶段实现，见阶段二 spec 不做清单）
import { Empty, Flex } from 'antd'
import { useTranslation } from 'react-i18next'

export default function DeckBuilderStub() {
  const { t } = useTranslation()
  return (
    <Flex align="center" justify="center" style={{ height: '100%' }}>
      <Empty description={t('workspace.sidebar.navItems.deckBuilder') + '（开发中）'} />
    </Flex>
  )
}
