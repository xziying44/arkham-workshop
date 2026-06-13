// 调查员能力值图标数（默认 3/3/2/2，与后端默认一致）
import { Form, InputNumber } from 'antd'
import { useTranslation } from 'react-i18next'
import type { InvestigatorCfg } from '../ttsConfig'

interface Props {
  value: InvestigatorCfg
  onChange: (value: InvestigatorCfg) => void
}

const FIELDS: { key: keyof InvestigatorCfg; i18nKey: string; def: number }[] = [
  { key: 'willpowerIcons', i18nKey: 'ttsScriptEditor.investigator.willpower', def: 3 },
  { key: 'intellectIcons', i18nKey: 'ttsScriptEditor.investigator.intellect', def: 3 },
  { key: 'combatIcons', i18nKey: 'ttsScriptEditor.investigator.combat', def: 2 },
  { key: 'agilityIcons', i18nKey: 'ttsScriptEditor.investigator.agility', def: 2 },
]

export default function InvestigatorAttributes({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.investigator.attributesLabel', '🎯 能力值')} style={{ marginBottom: 8 }}>
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          {FIELDS.map((f) => (
            <InputNumber
              key={f.key}
              min={0}
              addonBefore={t(f.i18nKey)}
              style={{ width: 130 }}
              value={(value[f.key] as number | undefined) ?? f.def}
              onChange={(v) => onChange({ ...value, [f.key]: v ?? f.def })}
            />
          ))}
        </div>
      </Form.Item>
    </Form>
  )
}
