// 静态顺序提示：调查员牌组构筑选项顺序影响卡池
import { Alert } from 'antd'
import { useTranslation } from 'react-i18next'

export default function OrderNote() {
  const { t } = useTranslation()
  return (
    <Alert
      type="warning"
      showIcon
      style={{ marginBottom: 12 }}
      message={t('deckOptionEditor.deckBuildingOrder.title')}
      description={t('deckOptionEditor.deckBuildingOrder.description')}
    />
  )
}
