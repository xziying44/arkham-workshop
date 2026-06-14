// 牌组选项 Tab：读卡牌根级 deck_options，组合提示/列表/JSON 预览，整列表写回
import { Empty } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'
import { getDeckOptions } from './deckOptions'
import OrderNote from './sections/OrderNote'
import JsonPreview from './sections/JsonPreview'
import OptionList from './OptionList'

export default function DeckOptionsTab() {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const updateCard = useWorkspaceStore((s) => s.updateCard)

  if (!cardData) return <Empty description={t('deckOptionEditor.title', '🎯 牌库选项编辑器')} />

  const options = getDeckOptions(cardData)
  return (
    <div>
      <OrderNote />
      <OptionList options={options} onChange={(next) => updateCard({ deck_options: next })} />
      <JsonPreview options={options} />
    </div>
  )
}
