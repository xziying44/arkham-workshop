// 封印脚本：启用 + 可封印所有 + 可封印标记多选 + 最大数量
import { Card, Form, InputNumber, Select, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { SealCfg } from '../ttsConfig'
import { chaosTokens } from '../ttsOptions'

interface Props {
  value: SealCfg
  onChange: (value: SealCfg) => void
}

export default function SealEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const tokenOpts = chaosTokens.map((name) => ({
    value: name,
    label: t(`ttsScriptEditor.seal.tokenNames.${name}`, name),
  }))

  return (
    <Card size="small" title={t('ttsScriptEditor.seal.label', '🔒 封印脚本')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.seal.enable', '启用封印脚本')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(value.enabled)} onChange={(v) => onChange({ ...value, enabled: v })} />
        </Form.Item>
        {value.enabled && (
          <>
            <Form.Item label={t('ttsScriptEditor.seal.all', '可封印所有 Token')} style={{ marginBottom: 8 }}>
              <Switch checked={Boolean(value.allTokens)} onChange={(v) => onChange({ ...value, allTokens: v })} />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.seal.tokens', '可封印的混沌标记')} style={{ marginBottom: 8 }}>
              <Select
                mode="multiple"
                allowClear
                disabled={Boolean(value.allTokens)}
                placeholder={t('ttsScriptEditor.seal.tokensPlaceholder', '选择可封印的标记')}
                options={tokenOpts}
                value={value.tokens ?? []}
                onChange={(v: string[]) => onChange({ ...value, tokens: v })}
              />
            </Form.Item>
            <Form.Item
              label={t('ttsScriptEditor.seal.max', '最大可封印数量')}
              extra={t('ttsScriptEditor.seal.maxHint', '0 或留空表示不限制（≈99）')}
              style={{ marginBottom: 8 }}
            >
              <InputNumber
                min={0}
                style={{ width: 120 }}
                value={value.max ?? 0}
                onChange={(v) => onChange({ ...value, max: v ?? 0 })}
              />
            </Form.Item>
          </>
        )}
      </Form>
    </Card>
  )
}
