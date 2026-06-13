// 字段类型 → 控件映射（配置驱动表单的渲染单元）
import { Button, Input, InputNumber, Select, Upload } from 'antd'
import { UploadOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { FormField } from '../../config/cardTypeConfigs'
import { LayoutModalButton } from '../illustration-editor'
import { RichTextEditor } from '../rich-text-editor'
import { useWorkspaceStore } from '../../shared/store/workspace'
import ClassSelector from './controls/ClassSelector'
import EncounterGroupSelect from './controls/EncounterGroupSelect'
import RuneDial from './controls/RuneDial'
import SlotSelector from './controls/SlotSelector'

interface Props {
  field: FormField
  value: unknown
  onChange: (value: unknown) => void
}

export default function FieldControl({ field, value, onChange }: Props) {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const side = useWorkspaceStore((s) => s.currentSide)
  const updateSideField = useWorkspaceStore((s) => s.updateSideField)
  // 双面卡背面时从 back 字段读取（写入由 updateSideField 统一按面区分）
  const sideData =
    cardData?.version === '2.0' && side === 'back'
      ? ((cardData.back as Record<string, unknown> | undefined) ?? undefined)
      : cardData ?? undefined
  const cardLanguage = sideData?.language as string | undefined
  const subclasses = (sideData?.subclass as string[] | undefined) ?? []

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
    case 'class-selector':
      return (
        <ClassSelector
          value={(value as string) ?? ''}
          subclasses={subclasses}
          onChange={onChange}
          onSubclassesChange={(v) => updateSideField('subclass', v)}
        />
      )
    case 'slot-selector':
      return <SlotSelector value={(value as string) ?? ''} onChange={onChange} />
    case 'stat-badge':
      return (
        <RuneDial
          theme={field.statType === 'horror' ? 'sanity' : 'health'}
          value={(value as number) ?? -1}
          onChange={onChange}
        />
      )
    case 'cost-coin':
      return <RuneDial theme="cost" value={(value as number) ?? -1} onChange={onChange} />
    case 'level-ring':
      return <RuneDial theme="level" value={(value as number) ?? -1} onChange={onChange} />
    case 'encounter-group-select':
      return <EncounterGroupSelect value={(value as string) || null} onChange={onChange} />
    default:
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
