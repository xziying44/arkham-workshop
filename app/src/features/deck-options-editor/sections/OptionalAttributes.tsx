// 高级属性选择子项列表：每项编辑 id/name/type/trait/size/level；可增删
import { Button, Card, Form, Input, InputNumber, Select, Space, Switch } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { OptionSelectItem } from '../deckOptions'
import { typeOptions } from '../deckOptionsOptions'

interface Props {
  value: OptionSelectItem[]
  onChange: (items: OptionSelectItem[]) => void
}

export default function OptionalAttributes({ value, onChange }: Props) {
  const { t } = useTranslation()
  const items = value ?? []
  const typeOpts = typeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  const update = (idx: number, patch: Partial<OptionSelectItem>) =>
    onChange(items.map((it, i) => (i === idx ? { ...it, ...patch } : it)))
  const add = () => onChange([...items, { id: '', name: '' }])
  const remove = (idx: number) => onChange(items.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('deckOptionEditor.optionalAttributes')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {items.length === 0 && <span>{t('deckOptionEditor.noOptionalAttributes')}</span>}
        {items.map((it, idx) => {
          const lvl = it.level
          return (
          <Card
            key={idx}
            size="small"
            type="inner"
            extra={<Button danger size="small" icon={<DeleteOutlined />} onClick={() => remove(idx)} />}
          >
            <Form layout="vertical" size="small">
              <Space wrap align="end">
                <Form.Item label={t('deckOptionEditor.itemId')} style={{ marginBottom: 8 }}>
                  <Input style={{ width: 120 }} value={it.id} onChange={(e) => update(idx, { id: e.target.value })} />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.itemNameRequired')} style={{ marginBottom: 8 }}>
                  <Input style={{ width: 160 }} value={it.name} onChange={(e) => update(idx, { name: e.target.value })} />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.cardType')} style={{ marginBottom: 8 }}>
                  <Select
                    mode="multiple"
                    allowClear
                    style={{ minWidth: 160 }}
                    options={typeOpts}
                    value={it.type ?? []}
                    onChange={(v: string[]) => update(idx, { type: v.length ? v : undefined })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.traits')} style={{ marginBottom: 8 }}>
                  <Select
                    mode="tags"
                    allowClear
                    style={{ minWidth: 160 }}
                    value={it.trait ?? []}
                    onChange={(v: string[]) => update(idx, { trait: v.length ? v : undefined })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.deckSizeSelect')} style={{ marginBottom: 8 }}>
                  <InputNumber
                    min={0}
                    style={{ width: 100 }}
                    value={it.size ?? null}
                    onChange={(v) => update(idx, { size: v == null ? undefined : v })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.levelRange')} style={{ marginBottom: 8 }}>
                  <Space>
                    <Switch
                      checked={Boolean(lvl)}
                      onChange={(on) => update(idx, { level: on ? { min: 0, max: 5 } : undefined })}
                    />
                    {lvl && (
                      <>
                        <InputNumber
                          min={0}
                          max={10}
                          style={{ width: 70 }}
                          value={lvl.min}
                          onChange={(v) => update(idx, { level: { min: v ?? 0, max: lvl.max } })}
                        />
                        <InputNumber
                          min={0}
                          max={10}
                          style={{ width: 70 }}
                          value={lvl.max}
                          onChange={(v) => update(idx, { level: { min: lvl.min, max: v ?? 0 } })}
                        />
                      </>
                    )}
                  </Space>
                </Form.Item>
              </Space>
            </Form>
          </Card>
          )
        })}
        <Button type="dashed" icon={<PlusOutlined />} onClick={add} block>
          {t('deckOptionEditor.addItemOption')}
        </Button>
      </Space>
    </Card>
  )
}
