// 卡牌表单分组 Tab：类型字段按 cardFieldGroups 归组渲染 + 固定「信息」组（通用元数据 + 标签）
import { useMemo, useState } from 'react'
import { Form, Tabs } from 'antd'
import { useTranslation } from 'react-i18next'
import type { FormField } from '../../config/cardTypeConfigs'
import { cardInfoFields } from '../../config/cardInfoFields'
import type { CardData } from '../../shared/store/workspace'
import FieldHelp from '../../shared/ui/FieldHelp'
import FieldControl, { isFieldVisible } from './FieldControl'
import TextBoundaryEditor, { type TextBoundary } from './TextBoundaryEditor'
import CardTagsEditor from './controls/CardTagsEditor'
import { groupFields } from './formGroups'
import { TtsScriptTab } from '../tts-script-editor'
import { DeckOptionsTab } from '../deck-options-editor'

interface Props {
  /** 当前卡型的全部字段（未过滤可见性） */
  fields: FormField[]
  sideData: CardData
  onFieldChange: (key: string, value: unknown) => void
}

export default function GroupedFieldTabs({ fields, sideData, onFieldChange }: Props) {
  const { t } = useTranslation()
  const [active, setActive] = useState('basic')

  const groups = useMemo(
    () => groupFields(fields.filter((field) => isFieldVisible(field, sideData))),
    [fields, sideData],
  )
  const visibleInfo = useMemo(
    () => cardInfoFields.filter((field) => isFieldVisible(field, sideData)),
    [sideData],
  )

  const renderField = (field: FormField) => (
    <Form.Item
      key={field.key}
      label={<FieldHelp label={field.name} help={field.helpText} />}
      style={{ marginBottom: 12 }}
    >
      <FieldControl
        field={field}
        value={sideData[field.key]}
        onChange={(v) => onFieldChange(field.key, v)}
      />
    </Form.Item>
  )

  const items = groups.map((g) => ({
    key: g.key,
    label: t(`cardEditor.groups.${g.key}`, g.key),
    children: (
      // 文本边界编辑器自带表单/抽屉，须置于本组 Form 之外，避免 <form> 嵌套
      <>
        <Form layout="vertical" size="small">{g.fields.map(renderField)}</Form>
        {g.key === 'text' && (
          <TextBoundaryEditor
            value={sideData.text_boundary as Partial<TextBoundary> | undefined}
            onChange={(v) => onFieldChange('text_boundary', v)}
          />
        )}
      </>
    ),
  }))

  // 「信息」组恒置末尾：通用元数据字段 + 卡牌标签
  items.push({
    key: 'info',
    label: t('cardEditor.groups.info', '卡牌信息'),
    children: (
      // CardTagsEditor 自带 Card+Form，须置于本组 Form 之外，避免 <form> 嵌套
      <>
        <Form layout="vertical" size="small">{visibleInfo.map(renderField)}</Form>
        <CardTagsEditor
          data={sideData}
          onChange={(tags) => Object.entries(tags).forEach(([k, v]) => onFieldChange(k, v))}
        />
      </>
    ),
  })

  // 「TTS脚本」组恒置末尾（信息组之后）：所有卡型可见
  items.push({
    key: 'tts',
    label: t('cardEditor.groups.tts', '📢 TTS脚本'),
    children: <TtsScriptTab />,
  })

  // 「牌组选项」组：仅调查员卡可见（deck_options 为调查员专属构筑限制）
  if (String(sideData.type) === '调查员') {
    items.push({
      key: 'deckOptions',
      label: t('cardEditor.groups.deckOptions', '🎯 牌组选项'),
      children: <DeckOptionsTab />,
    })
  }

  // active 不在当前可用集合时回落到第一个 Tab
  const keys = items.map((i) => i.key)
  const activeKey = keys.includes(active) ? active : keys[0]

  return <Tabs size="small" activeKey={activeKey} onChange={setActive} items={items} />
}
