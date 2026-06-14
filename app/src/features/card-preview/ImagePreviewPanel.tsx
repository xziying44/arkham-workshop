// 图像预览面板：正背切换 + 缩放/平移视图 + 工具栏（渲染逻辑在 usePreview）
import { Alert, Empty, Flex, Segmented, Spin } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore, type CardSide } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import PreviewToolbar from './PreviewToolbar'
import PreviewViewer from './PreviewViewer'
import { useImageViewer } from './useImageViewer'
import { usePreview } from './usePreview'

export default function ImagePreviewPanel() {
  const { t } = useTranslation()
  const { cardData, previewImage, previewBackImage, previewError, loading } = usePreview()
  const side = useWorkspaceStore((s) => s.currentSide)
  const setSide = useWorkspaceStore((s) => s.setSide)
  const currentPath = useWorkspaceStore((s) => s.currentPath)

  const img = side === 'back' && previewBackImage ? previewBackImage : previewImage
  // imageKey 同卡同面稳定，仅切卡/切面变化 → 仅此时自动适应（编辑重渲不弹回视图）
  const viewer = useImageViewer(`${currentPath ?? ''}:${side}`)

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.layout.imagePreview')} />
      </Flex>
    )
  }

  return (
    <Flex vertical style={{ height: '100%', background: 'var(--ak-bg-panel)' }}>
      <PanelHeader
        title={t('workspaceMain.layout.imagePreview')}
        extra={
          <Flex gap={8} align="center">
            {img && (
              <PreviewToolbar
                scalePercent={viewer.state.scale * 100}
                imageSrc={img}
                onZoomIn={viewer.zoomIn}
                onZoomOut={viewer.zoomOut}
                onReset={viewer.reset}
                onFit={viewer.fit}
              />
            )}
            {previewBackImage && (
              <Segmented
                size="small"
                value={side}
                onChange={(v) => setSide(v as CardSide)}
                options={[
                  { value: 'front', label: t('cardEditor.panel.frontSide', '正面') },
                  { value: 'back', label: t('cardEditor.panel.backSide', '反面') },
                ]}
              />
            )}
          </Flex>
        }
      />
      {previewError && <Alert type="error" message={previewError} showIcon style={{ margin: 8 }} />}
      <div style={{ flex: 1, position: 'relative', overflow: 'hidden', minHeight: 0 }}>
        {img ? (
          <PreviewViewer
            src={img}
            state={viewer.state}
            setContainer={viewer.setContainer}
            onImageLoad={viewer.onImageLoad}
            onWheel={viewer.onWheel}
            onMouseDown={viewer.onMouseDown}
          />
        ) : (
          !previewError && (
            <Flex align="center" justify="center" style={{ height: '100%' }}>
              <Empty />
            </Flex>
          )
        )}
        {loading && (
          <Flex
            align="center"
            justify="center"
            style={{ position: 'absolute', inset: 0, background: 'rgba(0,0,0,0.15)' }}
          >
            <Spin />
          </Flex>
        )}
      </div>
    </Flex>
  )
}
