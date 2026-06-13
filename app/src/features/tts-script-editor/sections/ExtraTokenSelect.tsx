// 调查员额外标记（每轮一次）多选 → investigator.extraToken
import { Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { InvestigatorCfg } from '../ttsConfig'
import { extraTokenOptions } from '../ttsOptions'

interface Props {
  value: InvestigatorCfg
  onChange: (value: InvestigatorCfg) => void
}

export default function ExtraTokenSelect({ value, onChange }: Props) {
  const { t } = useTranslation()
  const opts = extraTokenOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.investigator.extraTokenLabel', '🏷️ 额外标记（每轮一次）')} style={{ marginBottom: 8 }}>
        <Select
          mode="multiple"
          allowClear
          placeholder={t('ttsScriptEditor.investigator.extraTokenPlaceholder', '选择额外标记类型')}
          options={opts}
          value={value.extraToken ?? []}
          onChange={(v: string[]) => onChange({ ...value, extraToken: v })}
        />
      </Form.Item>
    </Form>
  )
}
