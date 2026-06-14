// JSON 预览段：实时序列化 deck_options，提供复制（undefined 键序列化时自动省略）
import { App as AntApp, Button, Card } from 'antd'
import { CopyOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  options: DeckOption[]
}

export default function JsonPreview({ options }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const json = JSON.stringify(options, null, 2)

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(json)
      message.success(t('deckOptionEditor.messages.copySuccess'))
    } catch {
      message.error(t('deckOptionEditor.messages.copyError'))
    }
  }

  return (
    <Card
      size="small"
      title={t('deckOptionEditor.finalPreview')}
      style={{ marginBottom: 12 }}
      extra={
        <Button size="small" icon={<CopyOutlined />} onClick={copy}>
          {t('deckOptionEditor.copyJson')}
        </Button>
      }
    >
      <pre style={{ margin: 0, maxHeight: 240, overflow: 'auto', fontSize: 12 }}>{json}</pre>
    </Card>
  )
}
