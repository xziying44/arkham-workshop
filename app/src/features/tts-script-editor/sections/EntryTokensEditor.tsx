// 入场标记配置：每行 令牌(token) + 子类型(type) + 数量(count)，可增删
import { Button, Card, Form, InputNumber, Select, Space } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { EntryToken } from '../ttsConfig'
import { tokenTypeOptions, typeOptionsForToken } from '../ttsOptions'

interface Props {
  value: EntryToken[]
  onChange: (value: EntryToken[]) => void
}

export default function EntryTokensEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const rows = value ?? []

  const tokenOpts = tokenTypeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const subTypeOpts = (token: string) =>
    typeOptionsForToken(token).map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  const updateRow = (idx: number, patch: Partial<EntryToken>) => {
    onChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  }
  const handleTokenChange = (idx: number, token: string) => {
    const first = typeOptionsForToken(token)[0]
    updateRow(idx, { token, type: first ? first.value : '' })
  }
  const addRow = () => {
    const first = typeOptionsForToken('resource')[0]
    onChange([...rows, { token: 'resource', type: first ? first.value : '', count: 1 }])
  }
  const removeRow = (idx: number) => onChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.entryTokens.label', '🎯 入场标记配置')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {rows.map((row, idx) => (
          <Space key={idx} align="end" wrap>
            <Form.Item label={t('ttsScriptEditor.entryTokens.token', '令牌')} style={{ marginBottom: 0 }}>
              <Select
                style={{ width: 120 }}
                value={row.token}
                options={tokenOpts}
                onChange={(v) => handleTokenChange(idx, v)}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.entryTokens.type', '类型')} style={{ marginBottom: 0 }}>
              <Select
                style={{ width: 120 }}
                value={row.type}
                options={subTypeOpts(row.token)}
                onChange={(v) => updateRow(idx, { type: v })}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.entryTokens.count', '数量')} style={{ marginBottom: 0 }}>
              <InputNumber
                min={0}
                style={{ width: 80 }}
                value={row.count ?? 0}
                onChange={(v) => updateRow(idx, { count: v ?? 0 })}
              />
            </Form.Item>
            <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
          </Space>
        ))}
        <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
          {t('ttsScriptEditor.entryTokens.addBtn', '➕ 添加标记配置')}
        </Button>
      </Space>
    </Card>
  )
}
