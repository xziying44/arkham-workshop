// 等级段：level 与 base_level 各由启用开关控制；关闭则省略键，开启默认 0-5
import { Card, Form, InputNumber, Space, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

type Range = { min: number; max: number }

export default function LevelRange({ value, onChange }: Props) {
  const { t } = useTranslation()

  const row = (label: string, range: Range | undefined, onSet: (r: Range | undefined) => void) => (
    <div style={{ marginBottom: 8 }}>
      <Form.Item label={label} style={{ marginBottom: 4 }}>
        <Switch checked={Boolean(range)} onChange={(on) => onSet(on ? { min: 0, max: 5 } : undefined)} />
      </Form.Item>
      {range && (
        <Space>
          <Form.Item label={t('deckOptionEditor.minLevel')} style={{ marginBottom: 0 }}>
            <InputNumber
              min={0}
              max={10}
              style={{ width: 90 }}
              value={range.min}
              onChange={(v) => onSet({ min: v ?? 0, max: range.max })}
            />
          </Form.Item>
          <Form.Item label={t('deckOptionEditor.maxLevel')} style={{ marginBottom: 0 }}>
            <InputNumber
              min={0}
              max={10}
              style={{ width: 90 }}
              value={range.max}
              onChange={(v) => onSet({ min: range.min, max: v ?? 0 })}
            />
          </Form.Item>
        </Space>
      )}
    </div>
  )

  return (
    <Card size="small" title={t('deckOptionEditor.levelSystem')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        {row(t('deckOptionEditor.enableLevel'), value.level, (r) => onChange({ level: r }))}
        {row(t('deckOptionEditor.enableBaseLevel'), value.base_level, (r) => onChange({ base_level: r }))}
      </Form>
    </Card>
  )
}
