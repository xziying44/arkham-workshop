// 基础过滤段：type/faction/slot/uses 多选 + trait 标签输入；任一为空则省略对应键
import { Card, Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import { typeOptions, factionOptions, slotOptions, usesOptions } from '../deckOptionsOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function BasicFilters({ value, onChange }: Props) {
  const { t } = useTranslation()
  const typeOpts = typeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const factionOpts = factionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const slotOpts = slotOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const usesOpts = usesOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.basicFilters')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.cardType')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectCardTypes')}
            options={typeOpts}
            value={value.type ?? []}
            onChange={(v: string[]) => onChange({ type: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.faction')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectFactions')}
            options={factionOpts}
            value={value.faction ?? []}
            onChange={(v: string[]) => onChange({ faction: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.traits')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addTrait')}
            value={value.trait ?? []}
            onChange={(v: string[]) => onChange({ trait: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.slots')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectSlots')}
            options={slotOpts}
            value={value.slot ?? []}
            onChange={(v: string[]) => onChange({ slot: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.uses')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectUses')}
            options={usesOpts}
            value={value.uses ?? []}
            onChange={(v: string[]) => onChange({ uses: v.length ? v : undefined })}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
