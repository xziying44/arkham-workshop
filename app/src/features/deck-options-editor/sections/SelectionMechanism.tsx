// 选择机制段：单选 none/faction/deckSize/option，切换即清空其余键；option 分支内嵌 OptionalAttributes
import { Card, Form, Radio, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import {
  factionOptions,
  deckSizeOptions,
  detectSelection,
  selectionPatch,
  type SelectionKind,
} from '../deckOptionsOptions'
import OptionalAttributes from './OptionalAttributes'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function SelectionMechanism({ value, onChange }: Props) {
  const { t } = useTranslation()
  const kind = detectSelection(value)
  const factionOpts = factionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const deckSizeOpts = deckSizeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.selectionMechanism')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item style={{ marginBottom: 8 }}>
          <Radio.Group
            value={kind}
            onChange={(e) => onChange(selectionPatch(e.target.value as SelectionKind))}
          >
            <Radio value="none">{t('deckOptionEditor.noneSelection')}</Radio>
            <Radio value="faction">{t('deckOptionEditor.factionSelect')}</Radio>
            <Radio value="deckSize">{t('deckOptionEditor.deckSizeSelect')}</Radio>
            <Radio value="option">{t('deckOptionEditor.advancedSelect')}</Radio>
          </Radio.Group>
        </Form.Item>
        {kind === 'faction' && (
          <Form.Item label={t('deckOptionEditor.factionSelect')} style={{ marginBottom: 8 }}>
            <Select
              mode="multiple"
              allowClear
              placeholder={t('deckOptionEditor.selectFactionForSelection')}
              options={factionOpts}
              value={value.faction_select ?? []}
              onChange={(v: string[]) => onChange({ faction_select: v })}
            />
          </Form.Item>
        )}
        {kind === 'deckSize' && (
          <Form.Item label={t('deckOptionEditor.deckSizeSelect')} style={{ marginBottom: 8 }}>
            <Select
              mode="multiple"
              allowClear
              placeholder={t('deckOptionEditor.selectDeckSizes')}
              options={deckSizeOpts}
              value={value.deck_size_select ?? []}
              onChange={(v: string[]) => onChange({ deck_size_select: v })}
            />
          </Form.Item>
        )}
        {kind === 'option' && (
          <OptionalAttributes
            value={value.option_select ?? []}
            onChange={(items) => onChange({ option_select: items })}
          />
        )}
      </Form>
    </Card>
  )
}
