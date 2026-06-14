// 文本匹配段：text[]（包含）与 text_exact[]（精确）两个独立数组，原样存储，不做编码
import { Card, Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function TextMatch({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Card size="small" title={t('deckOptionEditor.textMatch')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.textContains')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addText')}
            value={value.text ?? []}
            onChange={(v: string[]) => onChange({ text: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.textExact')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addExactText')}
            value={value.text_exact ?? []}
            onChange={(v: string[]) => onChange({ text_exact: v.length ? v : undefined })}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
