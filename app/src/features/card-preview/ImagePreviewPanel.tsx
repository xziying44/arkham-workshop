// 图像预览面板（渲染逻辑在 usePreview）
import { useState } from 'react'
import { Alert, Empty, Flex, Segmented, Spin } from 'antd'
import { useTranslation } from 'react-i18next'
import PanelHeader from '../../shared/ui/PanelHeader'
import { usePreview } from './usePreview'

export default function ImagePreviewPanel() {
  const { t } = useTranslation()
  const { cardData, previewImage, previewBackImage, previewError, loading } = usePreview()
  const [side, setSide] = useState<'front' | 'back'>('front')

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.layout.imagePreview')} />
      </Flex>
    )
  }

  const img = side === 'back' && previewBackImage ? previewBackImage : previewImage

  return (
    <Flex vertical style={{ height: '100%', background: 'var(--ak-bg-panel)' }}>
      <PanelHeader
        title={t('workspaceMain.layout.imagePreview')}
        extra={
          previewBackImage && (
            <Segmented
              size="small"
              value={side}
              onChange={(v) => setSide(v as 'front' | 'back')}
              options={[
                { value: 'front', label: t('cardEditor.front', '正面') },
                { value: 'back', label: t('cardEditor.back', '背面') },
              ]}
            />
          )
        }
      />
      {previewError && (
        <Alert type="error" message={previewError} showIcon style={{ margin: 8 }} />
      )}
      <Flex align="center" justify="center" style={{ flex: 1, overflow: 'hidden', padding: 12 }}>
        <Spin spinning={loading}>
          {img ? (
            <img
              src={img}
              alt="card preview"
              style={{
                maxWidth: '100%',
                maxHeight: 'calc(100vh - 96px)',
                objectFit: 'contain',
                boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
                borderRadius: 6,
              }}
            />
          ) : (
            !previewError && <Empty />
          )}
        </Spin>
      </Flex>
    </Flex>
  )
}
