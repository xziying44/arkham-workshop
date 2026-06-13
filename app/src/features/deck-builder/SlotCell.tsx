// 单个网格槽位：显示内容预览图 + 名称 + 删除按钮，空槽显示占位提示
import { Button, Flex } from 'antd'
import { CloseOutlined, PictureOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { usePreview } from './usePreview'
import type { DeckCard, DeckSide } from './types'

interface Props {
  /** 槽位序号（共享背面槽传 undefined） */
  index?: number
  side: DeckSide
  item?: DeckCard
  label: string
  onClick: () => void
  onRemove: () => void
  draggable?: boolean
  dragOver?: boolean
  onDragStart?: () => void
  onDragEnd?: () => void
  onDragOver?: (e: React.DragEvent) => void
  onDragLeave?: () => void
  onDrop?: () => void
}

export default function SlotCell(props: Props) {
  const { t } = useTranslation()
  const preview = usePreview(props.item)
  const filled = !!props.item

  return (
    <div
      onClick={props.onClick}
      draggable={props.draggable && filled}
      onDragStart={props.onDragStart}
      onDragEnd={props.onDragEnd}
      onDragOver={props.onDragOver}
      onDragLeave={props.onDragLeave}
      onDrop={props.onDrop}
      style={{
        position: 'relative',
        aspectRatio: '5 / 7',
        border: `1px ${props.dragOver ? 'dashed' : 'solid'} var(--ak-border-subtle)`,
        borderColor: props.dragOver
          ? 'var(--ak-accent)'
          : filled
            ? 'var(--ak-border)'
            : 'var(--ak-border-subtle)',
        borderRadius: 6,
        cursor: 'pointer',
        overflow: 'hidden',
        background: filled ? 'var(--ak-surface-2)' : 'transparent',
      }}
    >
      {filled ? (
        <Flex vertical style={{ height: '100%' }}>
          <div style={{ flex: 1, display: 'grid', placeItems: 'center', minHeight: 0 }}>
            {preview ? (
              <img
                src={preview}
                alt={props.label}
                style={{ maxWidth: '100%', maxHeight: '100%', objectFit: 'contain' }}
              />
            ) : (
              <PictureOutlined style={{ fontSize: 24, color: 'var(--ak-text-tertiary)' }} />
            )}
          </div>
          <div
            style={{
              fontSize: 11,
              padding: '2px 4px',
              textAlign: 'center',
              whiteSpace: 'nowrap',
              overflow: 'hidden',
              textOverflow: 'ellipsis',
              borderTop: '1px solid var(--ak-border-subtle)',
            }}
          >
            {props.label}
          </div>
          <Button
            size="small"
            type="text"
            danger
            shape="circle"
            icon={<CloseOutlined />}
            onClick={(e) => {
              e.stopPropagation()
              props.onRemove()
            }}
            style={{ position: 'absolute', top: 2, right: 2 }}
          />
        </Flex>
      ) : (
        <Flex
          vertical
          align="center"
          justify="center"
          gap={4}
          style={{ height: '100%', color: 'var(--ak-text-tertiary)', fontSize: 11 }}
        >
          <span style={{ fontSize: 16, fontWeight: 600 }}>
            {props.index ?? t('deckBuilder.editor.content.shared', '共享')}
          </span>
          <span>{t('deckBuilder.editor.content.clickToAdd', '点击添加')}</span>
        </Flex>
      )}
    </div>
  )
}
