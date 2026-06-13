// 内容选择抽屉：卡牌 / 内置卡背 / 工作区图片三标签页，点击项回填到当前槽位
import { useMemo, useState } from 'react'
import { Drawer, Empty, Flex, Input, Tabs } from 'antd'
import { useTranslation } from 'react-i18next'
import playerBack from '../../assets/cardbacks/player-back.jpg'
import encounterBack from '../../assets/cardbacks/encounter-back.jpg'
import type { ContentFile, DeckCard } from './types'

interface Props {
  open: boolean
  cards: ContentFile[]
  images: ContentFile[]
  onClose: () => void
  onPick: (type: DeckCard['type'], path: string) => void
}

/** 列表项行 */
function ContentRow({ icon, name, sub, onClick }: { icon: string; name: string; sub?: string; onClick: () => void }) {
  return (
    <Flex
      align="center"
      gap={10}
      onClick={onClick}
      style={{ padding: '8px 10px', cursor: 'pointer', borderRadius: 6 }}
      className="ak-hover-row"
    >
      <span style={{ fontSize: 18 }}>{icon}</span>
      <Flex vertical style={{ minWidth: 0 }}>
        <span style={{ fontSize: 13 }}>{name}</span>
        {sub && (
          <span
            style={{
              fontSize: 11,
              color: 'var(--ak-text-tertiary)',
              whiteSpace: 'nowrap',
              overflow: 'hidden',
              textOverflow: 'ellipsis',
            }}
          >
            {sub}
          </span>
        )}
      </Flex>
    </Flex>
  )
}

export default function ContentSelectorDrawer(props: Props) {
  const { t } = useTranslation()
  const [cardKw, setCardKw] = useState('')
  const [imageKw, setImageKw] = useState('')

  const filteredCards = useMemo(
    () => props.cards.filter((c) => c.name.toLowerCase().includes(cardKw.toLowerCase())),
    [props.cards, cardKw],
  )
  const filteredImages = useMemo(
    () => props.images.filter((i) => i.name.toLowerCase().includes(imageKw.toLowerCase())),
    [props.images, imageKw],
  )

  const cardback = (path: 'player' | 'encounter', src: string, label: string) => (
    <Flex
      vertical
      align="center"
      gap={6}
      onClick={() => props.onPick('cardback', path)}
      style={{ cursor: 'pointer', padding: 8, borderRadius: 6 }}
      className="ak-hover-row"
    >
      <img src={src} alt={label} style={{ width: 90, borderRadius: 4 }} />
      <span style={{ fontSize: 12 }}>{label}</span>
    </Flex>
  )

  return (
    <Drawer
      open={props.open}
      onClose={props.onClose}
      width={420}
      title={t('deckBuilder.editor.content.selectContent', '选择内容')}
      styles={{ body: { padding: 12 } }}
    >
      <Tabs
        items={[
          {
            key: 'cards',
            label: t('deckBuilder.editor.tabs.cards', '卡牌'),
            children: (
              <Flex vertical gap={8}>
                <Input.Search
                  allowClear
                  placeholder={t('deckBuilder.editor.search.cards', '搜索卡牌')}
                  value={cardKw}
                  onChange={(e) => setCardKw(e.target.value)}
                />
                {filteredCards.length ? (
                  filteredCards.map((c) => (
                    <ContentRow
                      key={c.path}
                      icon="🎯"
                      name={c.name}
                      sub={c.path}
                      onClick={() => props.onPick('card', c.path)}
                    />
                  ))
                ) : (
                  <Empty description={t('deckBuilder.editor.empty.noCards', '无卡牌')} />
                )}
              </Flex>
            ),
          },
          {
            key: 'cardbacks',
            label: t('deckBuilder.editor.tabs.cardbacks', '卡背'),
            children: (
              <Flex gap={16} wrap>
                {cardback('player', playerBack, t('deckBuilder.editor.cardbacks.player', '玩家卡背'))}
                {cardback('encounter', encounterBack, t('deckBuilder.editor.cardbacks.encounter', '遭遇卡背'))}
              </Flex>
            ),
          },
          {
            key: 'images',
            label: t('deckBuilder.editor.tabs.images', '图片'),
            children: (
              <Flex vertical gap={8}>
                <Input.Search
                  allowClear
                  placeholder={t('deckBuilder.editor.search.images', '搜索图片')}
                  value={imageKw}
                  onChange={(e) => setImageKw(e.target.value)}
                />
                {filteredImages.length ? (
                  filteredImages.map((i) => (
                    <ContentRow
                      key={i.path}
                      icon="🖼️"
                      name={i.name}
                      sub={i.path}
                      onClick={() => props.onPick('image', i.path)}
                    />
                  ))
                ) : (
                  <Empty description={t('deckBuilder.editor.empty.noImages', '无图片')} />
                )}
              </Flex>
            ),
          },
        ]}
      />
    </Drawer>
  )
}
