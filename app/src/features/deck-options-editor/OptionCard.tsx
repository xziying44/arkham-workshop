// 单条牌库选项：Collapse 折叠面板，头显示名/ID + 上移/下移/删除，体组合各段
import { Button, Collapse, Form, Input, Space } from 'antd'
import { ArrowDownOutlined, ArrowUpOutlined, DeleteOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from './deckOptions'
import BasicFilters from './sections/BasicFilters'
import TextMatch from './sections/TextMatch'
import LevelRange from './sections/LevelRange'
import QuantityLimit from './sections/QuantityLimit'
import SelectionMechanism from './sections/SelectionMechanism'
import AdvancedRules from './sections/AdvancedRules'

interface Props {
  option: DeckOption
  index: number
  total: number
  onPatch: (patch: Partial<DeckOption>) => void
  onRemove: () => void
  onMove: (dir: -1 | 1) => void
}

export default function OptionCard({ option, index, total, onPatch, onRemove, onMove }: Props) {
  const { t } = useTranslation()
  const header =
    (option.name && option.name.trim()) || t('deckOptionEditor.newOptionItem', { index: index + 1 })

  // 停止冒泡，避免点操作按钮时误触折叠
  const extra = (
    <Space onClick={(e) => e.stopPropagation()}>
      <Button
        size="small"
        type="text"
        icon={<ArrowUpOutlined />}
        disabled={index === 0}
        onClick={() => onMove(-1)}
      />
      <Button
        size="small"
        type="text"
        icon={<ArrowDownOutlined />}
        disabled={index === total - 1}
        onClick={() => onMove(1)}
      />
      <Button size="small" type="text" danger icon={<DeleteOutlined />} onClick={onRemove} />
    </Space>
  )

  const body = (
    <>
      <Form layout="vertical" size="small">
        <Space wrap>
          <Form.Item label={t('deckOptionEditor.optionId')} style={{ marginBottom: 8 }}>
            <Input
              style={{ width: 160 }}
              placeholder={t('deckOptionEditor.optionIdPlaceholder')}
              value={option.id ?? ''}
              onChange={(e) => onPatch({ id: e.target.value || undefined })}
            />
          </Form.Item>
          <Form.Item label={t('deckOptionEditor.optionName')} style={{ marginBottom: 8 }}>
            <Input
              style={{ width: 200 }}
              placeholder={t('deckOptionEditor.optionNamePlaceholder')}
              value={option.name ?? ''}
              onChange={(e) => onPatch({ name: e.target.value || undefined })}
            />
          </Form.Item>
        </Space>
      </Form>
      <BasicFilters value={option} onChange={onPatch} />
      <TextMatch value={option} onChange={onPatch} />
      <LevelRange value={option} onChange={onPatch} />
      <QuantityLimit value={option} onChange={onPatch} />
      <SelectionMechanism value={option} onChange={onPatch} />
      <AdvancedRules value={option} onChange={onPatch} />
    </>
  )

  return (
    <Collapse
      style={{ marginBottom: 8 }}
      items={[{ key: 'opt', label: header, extra, children: body }]}
    />
  )
}
