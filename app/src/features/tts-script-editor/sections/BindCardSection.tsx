// 定制卡/小卡绑定：选一张 .card，绑定后脚本ID软链接
import { Alert, Card, Space } from 'antd'
import { useTranslation } from 'react-i18next'
import BindCardField from '../../../shared/ui/BindCardField'

interface Props {
  /** 'custom' | 'mini'：决定 i18n 文案与提示 */
  kind: 'custom' | 'mini'
  path: string
  onChange: (path: string) => void
}

export default function BindCardSection({ kind, path, onChange }: Props) {
  const { t } = useTranslation()
  const base = kind === 'custom' ? 'ttsScriptEditor.custom.bind' : 'ttsScriptEditor.mini.bind'
  return (
    <Card size="small" title={t(`${base}.label`, '🔗 绑定卡牌')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        <BindCardField
          path={path}
          placeholder={t(`${base}.noneSelected`, '未选择')}
          clearText={t(`${base}.clear`, '清除')}
          onChange={onChange}
        />
        {path && <Alert type="info" showIcon message={t(`${base}.infoBound`, '')} />}
      </Space>
    </Card>
  )
}
