// 预览工具栏：放大/缩小/百分比(点击复位)/适应窗口/复制
import { useState } from 'react'
import { App as AntApp, Button, Space } from 'antd'
import { CopyOutlined, ExpandOutlined, MinusOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { copyImageToClipboard, type CopyResult } from './copyImage'

interface Props {
  scalePercent: number
  imageSrc: string | null
  onZoomIn: () => void
  onZoomOut: () => void
  onReset: () => void
  onFit: () => void
}

const REASON_KEY: Record<Exclude<CopyResult, { ok: true }>['reason'], string> = {
  unsupported: 'cardEditor.preview.copyUnsupported',
  permission: 'cardEditor.preview.copyPermission',
  fetch: 'cardEditor.preview.copyFetch',
  format: 'cardEditor.preview.copyFormat',
  unknown: 'cardEditor.preview.copyFailed',
}

export default function PreviewToolbar({
  scalePercent,
  imageSrc,
  onZoomIn,
  onZoomOut,
  onReset,
  onFit,
}: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [copying, setCopying] = useState(false)

  const handleCopy = async () => {
    if (!imageSrc || copying) return
    setCopying(true)
    const r = await copyImageToClipboard(imageSrc)
    if (r.ok) message.success(t('cardEditor.preview.copySuccess'))
    else message.error(t(REASON_KEY[r.reason]))
    setCopying(false)
  }

  return (
    <Space.Compact size="small">
      <Button icon={<MinusOutlined />} title={t('cardEditor.preview.zoomOut')} onClick={onZoomOut} />
      <Button onClick={onReset} title={t('cardEditor.preview.reset')} style={{ minWidth: 56 }}>
        {Math.round(scalePercent)}%
      </Button>
      <Button icon={<PlusOutlined />} title={t('cardEditor.preview.zoomIn')} onClick={onZoomIn} />
      <Button icon={<ExpandOutlined />} title={t('cardEditor.preview.fit')} onClick={onFit} />
      <Button
        icon={<CopyOutlined />}
        loading={copying}
        title={t('cardEditor.preview.copy')}
        onClick={handleCopy}
      />
    </Space.Compact>
  )
}
