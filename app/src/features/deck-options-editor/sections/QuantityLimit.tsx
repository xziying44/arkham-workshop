// 数量段：limit（空则省略）+ permanent 三态（不限⇒省略 / 必须永久⇒true / 禁止永久⇒false）
import { Card, Form, InputNumber, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

/** permanent 布尔三态 ↔ select 字符串值 */
function permToValue(p: boolean | undefined): string {
  if (p === true) return 'required'
  if (p === false) return 'forbidden'
  return 'any'
}

export default function QuantityLimit({ value, onChange }: Props) {
  const { t } = useTranslation()
  const onPerm = (v: string) =>
    onChange({ permanent: v === 'required' ? true : v === 'forbidden' ? false : undefined })

  return (
    <Card size="small" title={t('deckOptionEditor.quantityLimit')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.limit')} style={{ marginBottom: 8 }}>
          <InputNumber
            min={0}
            style={{ width: 180 }}
            placeholder={t('deckOptionEditor.limitPlaceholder')}
            value={value.limit ?? null}
            onChange={(v) => onChange({ limit: v == null ? undefined : v })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.permanent')} style={{ marginBottom: 8 }}>
          <Select
            style={{ width: 200 }}
            value={permToValue(value.permanent)}
            onChange={onPerm}
            options={[
              { value: 'any', label: t('deckOptionEditor.permanentAny') },
              { value: 'required', label: t('deckOptionEditor.permanentRequired') },
              { value: 'forbidden', label: t('deckOptionEditor.permanentForbidden') },
            ]}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
