// 文本边界编辑：正文四向边界 + 风味内边距滑块，写回 text_boundary（对等旧 TextBoundaryEditor.vue）
import { useState } from 'react'
import { Alert, Button, Divider, Drawer, Form, InputNumber, Slider } from 'antd'
import { ColumnWidthOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'

export interface TextBoundary {
  body: { top: number; bottom: number; left: number; right: number }
  flavor: { padding: number }
}

const DEFAULT_BOUNDARY: TextBoundary = {
  body: { top: 0, bottom: 0, left: 0, right: 0 },
  flavor: { padding: 20 },
}

interface Props {
  value?: Partial<TextBoundary>
  onChange: (value: TextBoundary) => void
}

/** 单行滑块 + 数字输入组合 */
function BoundarySlider({
  label,
  value,
  min,
  max,
  onChange,
}: {
  label: string
  value: number
  min: number
  max: number
  onChange: (v: number) => void
}) {
  return (
    <Form.Item label={label} style={{ marginBottom: 8 }}>
      <div style={{ display: 'flex', gap: 12, alignItems: 'center' }}>
        <Slider value={value} min={min} max={max} style={{ flex: 1 }} onChange={onChange} />
        <InputNumber
          value={value}
          min={min}
          max={max}
          size="small"
          style={{ width: 70 }}
          onChange={(v) => onChange(v ?? 0)}
        />
      </div>
    </Form.Item>
  )
}

export default function TextBoundaryEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  // 合并默认值（部分字段缺失的旧数据兼容）
  const boundary: TextBoundary = {
    body: { ...DEFAULT_BOUNDARY.body, ...value?.body },
    flavor: { ...DEFAULT_BOUNDARY.flavor, ...value?.flavor },
  }

  const setBody = (key: keyof TextBoundary['body'], v: number) =>
    onChange({ ...boundary, body: { ...boundary.body, [key]: v } })

  return (
    <>
      <Button size="small" icon={<ColumnWidthOutlined />} onClick={() => setOpen(true)}>
        {t('cardEditor.textBoundary.title', '文本边界调整')}
      </Button>
      <Drawer
        open={open}
        title={t('cardEditor.textBoundary.title', '文本边界调整')}
        placement="left"
        width={360}
        mask={false}
        onClose={() => setOpen(false)}
      >
        <Form layout="vertical" size="small">
          <Divider plain style={{ marginTop: 0 }}>
            {t('cardEditor.textBoundary.body.title', '正文边界')}
          </Divider>
          {(['top', 'bottom', 'left', 'right'] as const).map((key) => (
            <BoundarySlider
              key={key}
              label={t(`cardEditor.textBoundary.body.${key}`, key)}
              value={boundary.body[key]}
              min={-50}
              max={50}
              onChange={(v) => setBody(key, v)}
            />
          ))}
          <Divider plain>
            {t('cardEditor.textBoundary.flavor.title', '风味文本边距')}
          </Divider>
          <BoundarySlider
            label={t('cardEditor.textBoundary.flavor.padding', '内边距')}
            value={boundary.flavor.padding}
            min={0}
            max={100}
            onChange={(v) => onChange({ ...boundary, flavor: { padding: v } })}
          />
          <Alert
            type="info"
            showIcon
            message={t('cardEditor.textBoundary.helpTitle', '使用提示')}
            description={t('cardEditor.textBoundary.helpText', '')}
            style={{ marginTop: 12 }}
          />
        </Form>
      </Drawer>
    </>
  )
}
