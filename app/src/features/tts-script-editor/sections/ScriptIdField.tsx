// 脚本 ID：文本框 + 随机生成；绑定卡（定制卡/小卡）时只读并提示派生
import { Alert, Button, Form, Input, Space } from 'antd'
import { useTranslation } from 'react-i18next'
import { randomScriptId } from '../ttsConfig'

interface Props {
  value: string
  /** 绑定后只读，并显示派生提示文案 */
  lockedHint?: string
  onChange: (value: string) => void
}

export default function ScriptIdField({ value, lockedHint, onChange }: Props) {
  const { t } = useTranslation()
  if (lockedHint) {
    return (
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.scriptId.label', '🔖 脚本ID')} style={{ marginBottom: 12 }}>
          <Input value={value} disabled />
        </Form.Item>
        <Alert type="info" showIcon message={lockedHint} style={{ marginBottom: 12 }} />
      </Form>
    )
  }
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.scriptId.label', '🔖 脚本ID')} style={{ marginBottom: 12 }}>
        <Space.Compact style={{ width: '100%' }}>
          <Input
            value={value}
            placeholder={t('ttsScriptEditor.scriptId.placeholder', '输入自定义ID或使用随机生成')}
            onChange={(e) => onChange(e.target.value)}
          />
          <Button onClick={() => onChange(randomScriptId())}>
            {t('ttsScriptEditor.scriptId.button', '🎲 随机')}
          </Button>
        </Space.Compact>
      </Form.Item>
    </Form>
  )
}
