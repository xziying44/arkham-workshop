// 图像预览面板（渲染逻辑在 usePreview）
import { Alert, Empty, Flex, Segmented, Spin } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore, type CardSide } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import { usePreview } from './usePreview'

export default function ImagePreviewPanel() {
  const { t } = useTranslation()
  const { cardData, previewImage, previewBackImage, previewError, loading } = usePreview()
  // 预览面与编辑面共用 store 状态，双向联动（对等旧 update-preview-side 交互）
  const side = useWorkspaceStore((s) => s.currentSide)
  const setSide = useWorkspaceStore((s) => s.setSide)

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
              onChange={(v) => setSide(v as CardSide)}
              options={[
                { value: 'front', label: t('cardEditor.panel.frontSide', '正面') },
                { value: 'back', label: t('cardEditor.panel.backSide', '反面') },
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
