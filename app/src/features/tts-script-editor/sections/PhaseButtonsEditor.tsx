// 调查员每阶段按钮：启用开关 + 按钮列表（ID/标签/颜色），增删
import { Button, Card, Form, Input, Select, Space, Switch } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { PhaseButton } from '../ttsConfig'
import { buttonLabelOptions, colorOptions, defaultPhaseButtons } from '../ttsOptions'

interface Props {
  enabled: boolean
  buttons: PhaseButton[]
  onEnabledChange: (enabled: boolean) => void
  onButtonsChange: (buttons: PhaseButton[]) => void
}

export default function PhaseButtonsEditor({ enabled, buttons, onEnabledChange, onButtonsChange }: Props) {
  const { t } = useTranslation()
  const rows = buttons.length ? buttons : defaultPhaseButtons

  const handleEnable = (v: boolean) => {
    onEnabledChange(v)
    if (v && buttons.length === 0) onButtonsChange(defaultPhaseButtons)
  }
  const updateRow = (idx: number, patch: Partial<PhaseButton>) =>
    onButtonsChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  const addRow = () => onButtonsChange([...rows, { id: `Button${rows.length + 1}`, label: 'u', color: '#ffffff' }])
  const removeRow = (idx: number) => onButtonsChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.investigator.phaseButtons.label', '🎮 每阶段按钮配置')} style={{ marginBottom: 12 }}>
      <Form layout="horizontal" size="small">
        <Form.Item label={t('ttsScriptEditor.investigator.phaseButtons.enable', '启用')} style={{ marginBottom: 8 }}>
          <Switch checked={enabled} onChange={handleEnable} />
        </Form.Item>
      </Form>
      {enabled && (
        <Space direction="vertical" size={8} style={{ width: '100%' }}>
          {rows.map((row, idx) => (
            <Space key={idx} align="end" wrap>
              <Input
                style={{ width: 120 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.idPlaceholder', '按钮ID')}
                value={row.id}
                onChange={(e) => updateRow(idx, { id: e.target.value })}
              />
              <Select
                style={{ width: 130 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.labelPlaceholder', '选择标签')}
                options={buttonLabelOptions}
                value={row.label}
                onChange={(v) => updateRow(idx, { label: v })}
              />
              <Select
                style={{ width: 110 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.colorPlaceholder', '选择颜色')}
                options={colorOptions}
                value={row.color}
                onChange={(v) => updateRow(idx, { color: v })}
              />
              <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
            </Space>
          ))}
          <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
            {t('ttsScriptEditor.investigator.phaseButtons.addBtn', '➕ 添加按钮')}
          </Button>
        </Space>
      )}
    </Card>
  )
}
