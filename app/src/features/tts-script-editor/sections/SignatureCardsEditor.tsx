// 调查员签名卡：每行 绑定卡(path) + 数量，可增删
import { Button, Card, InputNumber, Space } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import BindCardField from '../../../shared/ui/BindCardField'
import type { SignatureEntry } from '../ttsConfig'

interface Props {
  value: SignatureEntry[]
  onChange: (value: SignatureEntry[]) => void
}

export default function SignatureCardsEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const rows = value ?? []

  const updateRow = (idx: number, patch: Partial<SignatureEntry>) =>
    onChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  const addRow = () => onChange([...rows, { path: '', count: 1 }])
  const removeRow = (idx: number) => onChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.investigator.signatureCardsLabel', '🃏 签名卡配置')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {rows.map((row, idx) => (
          <Space key={idx} align="end" style={{ width: '100%' }}>
            <div style={{ flex: 1, minWidth: 200 }}>
              <BindCardField
                path={row.path}
                placeholder={t('ttsScriptEditor.investigator.selectSignatureCards', '选择签名卡')}
                onChange={(p) => updateRow(idx, { path: p })}
              />
            </div>
            <InputNumber
              min={1}
              style={{ width: 80 }}
              value={row.count}
              onChange={(v) => updateRow(idx, { count: v ?? 1 })}
            />
            <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
          </Space>
        ))}
        <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
          {t('ttsScriptEditor.investigator.addSignatureCard', '➕ 添加签名卡')}
        </Button>
      </Space>
    </Card>
  )
}
