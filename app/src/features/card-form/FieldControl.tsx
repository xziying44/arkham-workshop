// 字段类型 → 控件映射（配置驱动表单的渲染单元）
import { Button, Input, InputNumber, Select, Upload } from 'antd'
import { UploadOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { FormField } from '../../config/cardTypeConfigs'
import { LayoutModalButton } from '../illustration-editor'
import { RichTextEditor } from '../rich-text-editor'
import { useWorkspaceStore } from '../../shared/store/workspace'

interface Props {
  field: FormField
  value: unknown
  onChange: (value: unknown) => void
}

export default function FieldControl({ field, value, onChange }: Props) {
  const { t } = useTranslation()
  const cardLanguage = useWorkspaceStore((s) => s.cardData?.language as string | undefined)

  switch (field.type) {
    case 'text':
      return (
        <Input
          value={(value as string) ?? ''}
          maxLength={field.maxlength}
          onChange={(e) => onChange(e.target.value)}
        />
      )
    case 'textarea':
      return (
        <Input.TextArea
          value={(value as string) ?? ''}
          rows={field.rows ?? 4}
          onChange={(e) => onChange(e.target.value)}
        />
      )
    case 'body-editor':
      return (
        <RichTextEditor
          value={(value as string) ?? ''}
          rows={field.rows ?? 10}
          language={cardLanguage}
          onChange={onChange}
        />
      )
    case 'number':
      return (
        <InputNumber
          value={value as number}
          min={field.min}
          max={field.max}
          style={{ width: '100%' }}
          onChange={(v) => onChange(v)}
        />
      )
    case 'select':
      return (
        <Select
          value={value as string | number | null}
          options={field.options}
          allowClear
          style={{ width: '100%' }}
          onChange={(v) => onChange(v ?? null)}
        />
      )
    case 'multi-select':
      return (
        <Select
          mode="multiple"
          value={(value as string[]) ?? []}
          options={field.options}
          style={{ width: '100%' }}
          onChange={(v) => onChange(v)}
        />
      )
    case 'string-array':
      return (
        <Select
          mode="tags"
          value={(value as string[]) ?? []}
          style={{ width: '100%' }}
          onChange={(v) => onChange(v)}
        />
      )
    case 'image':
      return (
        <span>
          <Upload
            maxCount={1}
            showUploadList={false}
            beforeUpload={(file) => {
              const reader = new FileReader()
              reader.onload = () => onChange(reader.result)
              reader.readAsDataURL(file)
              return false
            }}
          >
            <Button icon={<UploadOutlined />}>
              {value
                ? t('cardEditor.imageSelected', '已选择图片')
                : t('cardEditor.selectImage', '选择图片')}
            </Button>
          </Upload>
          <LayoutModalButton />
        </span>
      )
    default:
      // 复杂控件（class-selector/slot-selector/stat-badge 等）暂以文本兜底，
      // 完整还原列入后续任务
      return (
        <Input
          value={value == null ? '' : String(value)}
          onChange={(e) => onChange(e.target.value)}
          placeholder={field.type}
        />
      )
  }
}

/** showCondition 判定（对等旧 FormEditPanel 显隐逻辑） */
export function isFieldVisible(field: FormField, data: Record<string, unknown>): boolean {
  const c = field.showCondition
  if (!c) return true
  const v = data[c.field]
  switch (c.operator ?? 'equals') {
    case 'equals':
      return v === c.value
    case 'not-equals':
      return v !== c.value
    case 'includes':
      return Array.isArray(v) && v.includes(c.value)
    case 'not-includes':
      return !Array.isArray(v) || !v.includes(c.value)
  }
}
