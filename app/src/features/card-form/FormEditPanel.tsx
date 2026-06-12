// 表单编辑面板：cardTypeConfigs 驱动动态表单（基础控件集，复杂控件随功能阶段补全）
import { useCallback } from 'react'
import {
  Button,
  Empty,
  Flex,
  Form,
  Input,
  InputNumber,
  Select,
  Typography,
  Upload,
  App as AntApp,
} from 'antd'
import { SaveOutlined, UploadOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { cardTypeConfigs, cardTypeOptions } from '../../config/cardTypeConfigs'
import type { FormField } from '../../config/cardTypeConfigs'
import { saveFileContent } from '../../shared/api/workspace'
import { useWorkspaceStore } from '../../shared/store/workspace'

/** showCondition 判定（对等旧 FormEditPanel 显隐逻辑） */
function isVisible(field: FormField, data: Record<string, unknown>): boolean {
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

export default function FormEditPanel() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const dirty = useWorkspaceStore((s) => s.dirty)
  const updateCard = useWorkspaceStore((s) => s.updateCard)
  const markSaved = useWorkspaceStore((s) => s.markSaved)

  const save = useCallback(async () => {
    if (!currentPath || !cardData) return
    try {
      await saveFileContent(currentPath, JSON.stringify(cardData, null, 2))
      markSaved()
      message.success(t('common.saveSuccess', '保存成功'))
    } catch (e) {
      message.error(String(e))
    }
  }, [currentPath, cardData, markSaved, message, t])

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.fileTree.emptyText')} />
      </Flex>
    )
  }

  const cardType = String(cardData.type ?? '')
  const config = cardTypeConfigs[cardType]

  const renderField = (field: FormField) => {
    const value = cardData[field.key]
    const set = (v: unknown) => updateCard({ [field.key]: v })
    switch (field.type) {
      case 'text':
        return (
          <Input
            value={(value as string) ?? ''}
            maxLength={field.maxlength}
            onChange={(e) => set(e.target.value)}
          />
        )
      case 'textarea':
      // body-editor 的富文本工具栏列入后续任务，先以多行文本承载（标签语法可直接手写）
      case 'body-editor':
        return (
          <Input.TextArea
            value={(value as string) ?? ''}
            rows={field.rows ?? (field.type === 'body-editor' ? 8 : 4)}
            onChange={(e) => set(e.target.value)}
          />
        )
      case 'number':
        return (
          <InputNumber
            value={value as number}
            min={field.min}
            max={field.max}
            style={{ width: '100%' }}
            onChange={(v) => set(v)}
          />
        )
      case 'select':
        return (
          <Select
            value={value as string | number | null}
            options={field.options}
            allowClear
            style={{ width: '100%' }}
            onChange={(v) => set(v ?? null)}
          />
        )
      case 'multi-select':
        return (
          <Select
            mode="multiple"
            value={(value as string[]) ?? []}
            options={field.options}
            style={{ width: '100%' }}
            onChange={(v) => set(v)}
          />
        )
      case 'string-array':
        return (
          <Select
            mode="tags"
            value={(value as string[]) ?? []}
            style={{ width: '100%' }}
            onChange={(v) => set(v)}
          />
        )
      case 'image':
        return (
          <Upload
            maxCount={1}
            showUploadList={false}
            beforeUpload={(file) => {
              const reader = new FileReader()
              reader.onload = () => set(reader.result)
              reader.readAsDataURL(file)
              return false
            }}
          >
            <Button icon={<UploadOutlined />}>
              {value ? t('cardEditor.imageSelected', '已选择图片') : t('cardEditor.selectImage', '选择图片')}
            </Button>
          </Upload>
        )
      default:
        // 复杂控件（class-selector/slot-selector/stat-badge 等）暂以文本兜底，
        // 完整还原列入后续任务
        return (
          <Input
            value={value == null ? '' : String(value)}
            onChange={(e) => set(e.target.value)}
            placeholder={field.type}
          />
        )
    }
  }

  return (
    <Flex vertical style={{ height: '100%', padding: 16, overflow: 'auto' }} gap={8}>
      <Flex justify="space-between" align="center">
        <Typography.Text strong>
          {currentPath}
          {dirty ? ' *' : ''}
        </Typography.Text>
        <Button type="primary" icon={<SaveOutlined />} disabled={!dirty} onClick={save}>
          {t('common.save', '保存')}
        </Button>
      </Flex>
      <Form layout="vertical" size="small">
        <Form.Item label={t('cardEditor.cardType', '卡牌类型')}>
          <Select
            value={cardType}
            options={cardTypeOptions}
            onChange={(v) => updateCard({ type: v })}
            showSearch
          />
        </Form.Item>
        {config ? (
          config.fields
            .filter((f) => isVisible(f, cardData))
            .map((f) => (
              <Form.Item key={f.key} label={f.name} help={f.helpText} style={{ marginBottom: 12 }}>
                {renderField(f)}
              </Form.Item>
            ))
        ) : (
          <Empty description={`未知卡型: ${cardType}`} />
        )}
      </Form>
    </Flex>
  )
}
