// 插画布局编辑器：auto/custom 模式切换 + 画布与控制面板组合（对等旧 IllustrationLayoutEditor.vue）
import { useState } from 'react'
import { Col, Radio, Row } from 'antd'
import { useTranslation } from 'react-i18next'
import LayoutCanvas from './LayoutCanvas'
import LayoutControls from './LayoutControls'
import { clampCrop, mergeLayout, previewScaleRatio, type PictureLayout } from './types'

interface Props {
  imageSrc: string
  layout?: Partial<PictureLayout> | null
  cardType?: string
  onChange: (layout: PictureLayout) => void
}

export default function IllustrationLayoutEditor({ imageSrc, layout, cardType, onChange }: Props) {
  const { t } = useTranslation()
  // 编辑中间态本地持有，commit（鼠标释放/数值修改）时归一并上抛
  const [draft, setDraft] = useState<PictureLayout>(() => mergeLayout(layout))
  const [imageSize, setImageSize] = useState({ width: 0, height: 0 })
  const scaleRatio = previewScaleRatio(cardType)

  const commit = (next: PictureLayout = draft) => {
    const clamped =
      imageSize.width > 0 ? clampCrop(next, imageSize.width, imageSize.height) : next
    setDraft(clamped)
    onChange(clamped)
  }

  return (
    <div>
      <Radio.Group
        value={draft.mode}
        onChange={(e) => commit({ ...draft, mode: e.target.value })}
        style={{ marginBottom: 12 }}
        options={[
          { value: 'auto', label: t('cardEditor.illustrationLayout.modeAuto', '自动') },
          { value: 'custom', label: t('cardEditor.illustrationLayout.modeCustom', '自定义') },
        ]}
        optionType="button"
      />
      {draft.mode === 'custom' && (
        <Row gutter={16}>
          <Col span={14}>
            <LayoutCanvas
              imageSrc={imageSrc}
              layout={draft}
              scaleRatio={scaleRatio}
              onChange={setDraft}
              onCommit={() => commit()}
              onImageLoad={(width, height) => setImageSize({ width, height })}
            />
            <div style={{ marginTop: 8, fontSize: 12, color: 'var(--ak-text-secondary)' }}>
              {t(
                'cardEditor.illustrationLayout.canvasHint',
                '拖拽移动图片；拖动金色手柄裁剪；Alt+滚轮缩放',
              )}
            </div>
          </Col>
          <Col span={10}>
            <LayoutControls layout={draft} imageSize={imageSize} onChange={commit} />
          </Col>
        </Row>
      )}
    </div>
  )
}
