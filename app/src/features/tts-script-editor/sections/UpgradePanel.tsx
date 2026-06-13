// 升级表坐标：自动采集预览返回的复选框坐标，写入 upgrade.coordinates（只读展示）
import { useEffect } from 'react'
import { Alert, Card } from 'antd'
import { useTranslation } from 'react-i18next'

interface Props {
  coordinates: number[][]
  boxPosition: number[][]
  onChange: (coordinates: number[][]) => void
}

export default function UpgradePanel({ coordinates, boxPosition, onChange }: Props) {
  const { t } = useTranslation()

  // 预览坐标变化时同步进配置（避免无变化时的多余写入）
  useEffect(() => {
    if (JSON.stringify(coordinates ?? []) !== JSON.stringify(boxPosition ?? [])) {
      onChange(boxPosition ?? [])
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [boxPosition])

  const count = boxPosition?.length ?? 0
  return (
    <Card size="small" title={t('ttsScriptEditor.title', '📢 TTS脚本')} style={{ marginBottom: 12 }}>
      {count > 0 ? (
        <Alert type="success" showIcon message={`已采集 ${count} 个升级复选框坐标`} />
      ) : (
        <Alert type="warning" showIcon message="未采集到升级复选框，请先预览一次卡面" />
      )}
    </Card>
  )
}
