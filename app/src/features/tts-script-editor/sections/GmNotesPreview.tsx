// GMNotes 实时预览 + 复制（只读展示后端生成结果）
import { App as AntApp, Button, Spin, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { CardData } from '../../../shared/store/workspace'
import { useTtsScripts } from '../useTtsScripts'

interface Props {
  card: CardData | null
}

export default function GmNotesPreview({ card }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const { gmnotes, loading, error } = useTtsScripts(card)

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(gmnotes)
      message.success(t('ttsScriptEditor.messages.copySuccess', 'GMNotes已复制到剪贴板'))
    } catch {
      message.error(t('ttsScriptEditor.messages.copyError', '复制失败，请手动复制'))
    }
  }

  return (
    <div style={{ marginTop: 12 }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 6 }}>
        <Typography.Text strong>{t('ttsScriptEditor.preview.label', '📋 GMNotes预览')}</Typography.Text>
        <Button size="small" onClick={handleCopy} disabled={!gmnotes}>
          {t('ttsScriptEditor.preview.copyBtn', '📋 复制')}
        </Button>
      </div>
      {error ? (
        <Typography.Text type="danger" style={{ fontSize: 12 }}>
          {error}
        </Typography.Text>
      ) : (
        <Spin spinning={loading} size="small">
          <pre
            style={{
              margin: 0,
              padding: 8,
              maxHeight: 240,
              overflow: 'auto',
              fontSize: 12,
              background: 'var(--ak-bg-subtle, rgba(0,0,0,0.03))',
              border: '1px solid var(--ak-border-subtle)',
              borderRadius: 4,
              whiteSpace: 'pre-wrap',
              wordBreak: 'break-all',
            }}
          >
            {gmnotes || ' '}
          </pre>
        </Spin>
      )}
    </div>
  )
}
