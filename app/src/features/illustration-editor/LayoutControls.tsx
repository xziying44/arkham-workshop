// 布局数值控制面板：偏移/裁剪/缩放/旋转/翻转
import { Button, Col, Form, InputNumber, Row, Slider, Space, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { PictureLayout } from './types'

interface Props {
  layout: PictureLayout
  imageSize: { width: number; height: number }
  onChange: (layout: PictureLayout) => void
}

export default function LayoutControls({ layout, imageSize, onChange }: Props) {
  const { t } = useTranslation()
  const set = (patch: Partial<PictureLayout>) => onChange({ ...layout, ...patch })
  const loaded = imageSize.width > 0

  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('cardEditor.illustrationLayout.offset', '偏移')}>
        <Space>
          <InputNumber
            prefix="X"
            value={layout.offset.x}
            step={10}
            disabled={!loaded}
            onChange={(v) => set({ offset: { ...layout.offset, x: v ?? 0 } })}
          />
          <InputNumber
            prefix="Y"
            value={layout.offset.y}
            step={10}
            disabled={!loaded}
            onChange={(v) => set({ offset: { ...layout.offset, y: v ?? 0 } })}
          />
        </Space>
      </Form.Item>

      <Form.Item label={t('cardEditor.illustrationLayout.cropLabel', '裁剪（像素）')}>
        <Row gutter={8}>
          {(['top', 'bottom', 'left', 'right'] as const).map((k) => (
            <Col span={12} key={k}>
              <InputNumber
                prefix={t(`cardEditor.illustrationLayout.${k}`, k)}
                value={Math.round(layout.crop[k])}
                min={0}
                disabled={!loaded}
                style={{ width: '100%', marginBottom: 8 }}
                onChange={(v) => set({ crop: { ...layout.crop, [k]: v ?? 0 } })}
              />
            </Col>
          ))}
        </Row>
      </Form.Item>

      <Form.Item label={t('cardEditor.illustrationLayout.scale', '缩放')}>
        <Space.Compact block>
          <Slider
            min={0.1}
            max={5}
            step={0.01}
            value={layout.scale}
            disabled={!loaded}
            style={{ flex: 1, marginRight: 12 }}
            onChange={(v) => set({ scale: v })}
          />
          <InputNumber
            min={0.1}
            max={5}
            step={0.01}
            value={layout.scale}
            disabled={!loaded}
            onChange={(v) => set({ scale: v ?? 1 })}
          />
        </Space.Compact>
      </Form.Item>

      <Form.Item label={t('cardEditor.illustrationLayout.rotation', '旋转')}>
        <Space.Compact block>
          <Slider
            min={-180}
            max={180}
            step={1}
            value={layout.rotation}
            disabled={!loaded}
            style={{ flex: 1, marginRight: 12 }}
            onChange={(v) => set({ rotation: v })}
          />
          <InputNumber
            min={-180}
            max={180}
            value={layout.rotation}
            disabled={!loaded}
            onChange={(v) => set({ rotation: v ?? 0 })}
          />
        </Space.Compact>
        <Space style={{ marginTop: 8 }}>
          {[0, 90, 180, -90].map((deg) => (
            <Button key={deg} size="small" disabled={!loaded} onClick={() => set({ rotation: deg })}>
              {deg}°
            </Button>
          ))}
        </Space>
      </Form.Item>

      <Form.Item label={t('cardEditor.illustrationLayout.flip', '镜像翻转')}>
        <Space size="large">
          <Switch
            checked={layout.flip_horizontal}
            disabled={!loaded}
            checkedChildren={t('cardEditor.illustrationLayout.flipH', '水平')}
            unCheckedChildren={t('cardEditor.illustrationLayout.flipH', '水平')}
            onChange={(v) => set({ flip_horizontal: v })}
          />
          <Switch
            checked={layout.flip_vertical}
            disabled={!loaded}
            checkedChildren={t('cardEditor.illustrationLayout.flipV', '垂直')}
            unCheckedChildren={t('cardEditor.illustrationLayout.flipV', '垂直')}
            onChange={(v) => set({ flip_vertical: v })}
          />
        </Space>
      </Form.Item>
    </Form>
  )
}
