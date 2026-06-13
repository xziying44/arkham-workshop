// 地点图标：默认/高级模式 + 从卡面同步 + 应用到另一侧
import { Button, Card, Form, Select, Switch, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { LocationCfg } from '../ttsConfig'
import { locationIconOptions } from '../ttsOptions'

interface Props {
  /** 当前面的高级配置；undefined 表示默认模式（用卡面图标） */
  cfg: LocationCfg | undefined
  /** 卡面 location_icon（默认模式只读展示 / 同步来源） */
  sideIcon: string
  /** 卡面 location_link（默认模式只读展示 / 同步来源） */
  sideLinks: string[]
  isDoubleSided: boolean
  onChange: (cfg: LocationCfg | undefined) => void
  onApplyOtherSide: () => void
}

const labelOf = (value: string) =>
  locationIconOptions.find((o) => o.value === value)?.label ?? value

export default function LocationIconsEditor({
  cfg, sideIcon, sideLinks, isDoubleSided, onChange, onApplyOtherSide,
}: Props) {
  const { t } = useTranslation()
  const advanced = cfg !== undefined

  const handleModeToggle = (enabled: boolean) => {
    if (enabled) {
      // 进入高级：空配置则从卡面同步一次
      const icon = sideIcon ? [sideIcon] : []
      onChange({ icons: icon, connections: [...sideLinks] })
    } else {
      onChange(undefined)
    }
  }
  const syncFromCard = () => onChange({ icons: sideIcon ? [sideIcon] : [], connections: [...sideLinks] })

  return (
    <Card size="small" title={t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.location.modeLabel', '🎛️ 图标模式')} extra={t('ttsScriptEditor.location.modeHelp', '')} style={{ marginBottom: 8 }}>
          <Switch
            checked={advanced}
            checkedChildren={t('ttsScriptEditor.location.mode.advanced', '高级配置')}
            unCheckedChildren={t('ttsScriptEditor.location.mode.default', '默认模式')}
            onChange={handleModeToggle}
          />
        </Form.Item>

        {!advanced && (
          <Typography.Paragraph type="secondary" style={{ fontSize: 12, marginBottom: 0 }}>
            {t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')}：{sideIcon ? labelOf(sideIcon) : t('ttsScriptEditor.location.notSet', '未设置')}
            <br />
            {t('ttsScriptEditor.location.connectionIconLabel', '🔗 连接地点图标')}：
            {sideLinks.length ? sideLinks.map(labelOf).join('、') : t('ttsScriptEditor.location.notSet', '未设置')}
          </Typography.Paragraph>
        )}

        {advanced && (
          <>
            <Form.Item label={t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')} style={{ marginBottom: 8 }}>
              <Select
                allowClear
                placeholder={t('ttsScriptEditor.location.addPlaceholder', '输入或选择图标')}
                options={locationIconOptions}
                value={cfg.icons[0]}
                onChange={(v) => onChange({ ...cfg, icons: v ? [v] : [] })}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.location.connectionIconLabel', '🔗 连接地点图标')} style={{ marginBottom: 8 }}>
              <Select
                mode="multiple"
                allowClear
                placeholder={t('ttsScriptEditor.location.addPlaceholder', '输入或选择图标')}
                options={locationIconOptions}
                value={cfg.connections}
                onChange={(v: string[]) => onChange({ ...cfg, connections: v })}
              />
            </Form.Item>
            <div style={{ display: 'flex', gap: 8 }}>
              <Button size="small" onClick={syncFromCard}>
                {t('ttsScriptEditor.location.syncFromCardOnce', '从卡面同步一次')}
              </Button>
              {isDoubleSided && (
                <Button size="small" type="dashed" onClick={onApplyOtherSide}>
                  {t('ttsScriptEditor.preview.applyToOtherSide', '应用到另一侧')}
                </Button>
              )}
            </div>
          </>
        )}
      </Form>
    </Card>
  )
}
