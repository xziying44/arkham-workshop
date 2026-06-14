// 高级规则段：not 开关（true 才写）+ atleast（启用后选条件类型计数 + min）
import { Card, Form, InputNumber, Select, Space, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import { atLeastConditionOptions } from '../deckOptionsOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

type Atleast = NonNullable<DeckOption['atleast']>
type CountKey = 'factions' | 'types' | 'traits'

export default function AdvancedRules({ value, onChange }: Props) {
  const { t } = useTranslation()
  const atleast = value.atleast
  const activeTypes: CountKey[] = atleast
    ? (['factions', 'types', 'traits'] as CountKey[]).filter((k) => atleast[k] != null)
    : []

  const toggleAtleast = (on: boolean) =>
    onChange({ atleast: on ? { types: 1, min: 1 } : undefined })

  const setTypes = (keys: string[]) => {
    if (!atleast) return
    const next: Atleast = { min: atleast.min }
    if (keys.includes('factions')) next.factions = atleast.factions ?? 1
    if (keys.includes('types')) next.types = atleast.types ?? 1
    if (keys.includes('traits')) next.traits = atleast.traits ?? 1
    onChange({ atleast: next })
  }

  const setCount = (key: CountKey, v: number) => {
    if (!atleast) return
    const next: Atleast = { ...atleast }
    next[key] = v
    onChange({ atleast: next })
  }

  const setMin = (v: number) => {
    if (!atleast) return
    onChange({ atleast: { ...atleast, min: v } })
  }

  const condOpts = atLeastConditionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.advancedRules')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.not')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(value.not)} onChange={(on) => onChange({ not: on ? true : undefined })} />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.atLeast')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(atleast)} onChange={toggleAtleast} />
        </Form.Item>
        {atleast && (
          <>
            <Form.Item label={t('deckOptionEditor.conditionType')} style={{ marginBottom: 8 }}>
              <Select mode="multiple" value={activeTypes} onChange={setTypes} options={condOpts} />
            </Form.Item>
            <Space wrap>
              {atleast.factions != null && (
                <Form.Item label={t('deckOptionEditor.factionCount')} style={{ marginBottom: 0 }}>
                  <InputNumber
                    min={1}
                    style={{ width: 90 }}
                    value={atleast.factions}
                    onChange={(v) => setCount('factions', v ?? 1)}
                  />
                </Form.Item>
              )}
              {atleast.types != null && (
                <Form.Item label={t('deckOptionEditor.typeCount')} style={{ marginBottom: 0 }}>
                  <InputNumber
                    min={1}
                    style={{ width: 90 }}
                    value={atleast.types}
                    onChange={(v) => setCount('types', v ?? 1)}
                  />
                </Form.Item>
              )}
              {atleast.traits != null && (
                <Form.Item label={t('deckOptionEditor.traitCount')} style={{ marginBottom: 0 }}>
                  <InputNumber
                    min={1}
                    style={{ width: 90 }}
                    value={atleast.traits}
                    onChange={(v) => setCount('traits', v ?? 1)}
                  />
                </Form.Item>
              )}
              <Form.Item label={t('deckOptionEditor.minCount')} style={{ marginBottom: 0 }}>
                <InputNumber
                  min={1}
                  style={{ width: 90 }}
                  value={atleast.min}
                  onChange={(v) => setMin(v ?? 1)}
                />
              </Form.Item>
            </Space>
          </>
        )}
      </Form>
    </Card>
  )
}
