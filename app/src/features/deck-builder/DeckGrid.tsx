// 牌库网格编辑器：正背切换 + 共享背面开关 + 网格拖拽排布 + 槽位内容选择
import { useState } from 'react'
import { Alert, Badge, Flex, Switch, Tabs } from 'antd'
import { useTranslation } from 'react-i18next'
import SlotCell from './SlotCell'
import ContentSelectorDrawer from './ContentSelectorDrawer'
import { cardAtIndex, type ContentFile, type DeckCard, type DeckFile, type DeckSide } from './types'

interface Props {
  deck: DeckFile
  cards: ContentFile[]
  images: ContentFile[]
  onChange: (deck: DeckFile) => void
}

/** 内容项显示名 */
function itemLabel(item: DeckCard, cards: ContentFile[], t: (k: string, d: string) => string): string {
  if (item.type === 'cardback') {
    return item.path === 'player'
      ? t('deckBuilder.editor.cardbacks.player', '玩家卡背')
      : t('deckBuilder.editor.cardbacks.encounter', '遭遇卡背')
  }
  if (item.type === 'card') {
    return cards.find((c) => c.path === item.path)?.name ?? item.path.split('/').pop()?.replace(/\.card$/, '') ?? ''
  }
  return item.path.split('/').pop() ?? item.path
}

export default function DeckGrid(props: Props) {
  const { t } = useTranslation()
  const { deck } = props
  const [side, setSide] = useState<DeckSide>('front')
  const [drawerSlot, setDrawerSlot] = useState<number | 'shared' | null>(null)
  const [dragFrom, setDragFrom] = useState<number | null>(null)
  const [dragOver, setDragOver] = useState<number | null>(null)

  const sharedMode = side === 'back' && !!deck.isSharedBack
  const slotCards = side === 'front' ? deck.frontCards : deck.backCards

  /** 写回指定面的卡牌列表 */
  const setSlots = (cards: DeckCard[]) =>
    props.onChange(side === 'front' ? { ...deck, frontCards: cards } : { ...deck, backCards: cards })

  const assign = (type: DeckCard['type'], path: string) => {
    if (drawerSlot === 'shared') {
      props.onChange({ ...deck, sharedBackCard: { index: 0, type, path } })
    } else if (drawerSlot !== null) {
      const next = slotCards.filter((c) => c.index !== drawerSlot)
      next.push({ index: drawerSlot, type, path })
      setSlots(next)
    }
    setDrawerSlot(null)
  }

  const removeAt = (index: number) => setSlots(slotCards.filter((c) => c.index !== index))

  const toggleShared = (enabled: boolean) => {
    let shared = deck.sharedBackCard
    // 开启时若无共享卡，取第一张独立背面作为初值（对等旧行为）
    if (enabled && !shared && deck.backCards.length) {
      const first = deck.backCards[0]
      shared = { index: 0, type: first.type, path: first.path }
    }
    props.onChange({ ...deck, isSharedBack: enabled, sharedBackCard: shared })
  }

  /** 拖拽放置：源槽与目标槽内容交换 */
  const handleDrop = (target: number) => {
    if (dragFrom === null || dragFrom === target) return setDragOver(null)
    const next = slotCards.map((c) => {
      if (c.index === dragFrom) return { ...c, index: target }
      if (c.index === target) return { ...c, index: dragFrom }
      return c
    })
    setSlots(next)
    setDragFrom(null)
    setDragOver(null)
  }

  const total = deck.width * deck.height

  return (
    <Flex vertical gap={12} style={{ height: '100%', overflow: 'auto', padding: 16 }}>
      <Tabs
        activeKey={side}
        onChange={(k) => setSide(k as DeckSide)}
        items={[
          {
            key: 'front',
            label: (
              <Badge count={deck.frontCards.length} size="small" offset={[8, 0]} color="blue">
                {t('deckBuilder.editor.sides.front', '正面')}
              </Badge>
            ),
          },
          {
            key: 'back',
            label: (
              <Badge count={deck.backCards.length} size="small" offset={[8, 0]} color="orange">
                {t('deckBuilder.editor.sides.back', '背面')}
              </Badge>
            ),
          },
        ]}
      />

      {side === 'back' && (
        <Flex align="center" gap={10}>
          <Switch checked={!!deck.isSharedBack} onChange={toggleShared} />
          <span style={{ fontSize: 13 }}>
            {deck.isSharedBack
              ? t('deckBuilder.editor.sharedBack.on', '共享背面（所有位置相同）')
              : t('deckBuilder.editor.sharedBack.off', '独立背面（每位置单独设置）')}
          </span>
        </Flex>
      )}

      {sharedMode ? (
        <Flex vertical gap={12} style={{ maxWidth: 200 }}>
          <SlotCell
            side="back"
            item={deck.sharedBackCard}
            label={deck.sharedBackCard ? itemLabel(deck.sharedBackCard, props.cards, t) : ''}
            onClick={() => setDrawerSlot('shared')}
            onRemove={() => props.onChange({ ...deck, sharedBackCard: undefined })}
          />
          <Alert
            type="info"
            showIcon
            message={t('deckBuilder.editor.sharedBack.hint', `共享背面：所有 ${total} 个位置使用相同背面`).replace(
              '{count}',
              String(total),
            )}
          />
        </Flex>
      ) : (
        <div
          style={{
            display: 'grid',
            gridTemplateColumns: `repeat(${deck.width}, minmax(90px, 1fr))`,
            gap: 8,
          }}
        >
          {Array.from({ length: total }, (_, index) => {
            const item = cardAtIndex(deck, index, side)
            return (
              <SlotCell
                key={`${side}-${index}`}
                index={index}
                side={side}
                item={item}
                label={item ? itemLabel(item, props.cards, t) : ''}
                draggable
                dragOver={dragOver === index}
                onClick={() => setDrawerSlot(index)}
                onRemove={() => removeAt(index)}
                onDragStart={() => setDragFrom(index)}
                onDragEnd={() => {
                  setDragFrom(null)
                  setDragOver(null)
                }}
                onDragOver={(e) => {
                  e.preventDefault()
                  setDragOver(index)
                }}
                onDragLeave={() => setDragOver((o) => (o === index ? null : o))}
                onDrop={() => handleDrop(index)}
              />
            )
          })}
        </div>
      )}

      <ContentSelectorDrawer
        open={drawerSlot !== null}
        cards={props.cards}
        images={props.images}
        onClose={() => setDrawerSlot(null)}
        onPick={assign}
      />
    </Flex>
  )
}
