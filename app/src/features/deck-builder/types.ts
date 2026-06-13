// 牌库数据类型（.deck JSON 结构，与旧格式完全兼容）
import type { FileNode } from '../../shared/api/types'

/** 网格中一项内容：卡牌 / 内置卡背 / 工作区图片 */
export interface DeckCard {
  index: number
  type: 'card' | 'cardback' | 'image'
  path: string
}

/** .deck 文件结构（ttsInfo 由 TTS 导出流程写入，本期透传保留） */
export interface DeckData {
  name: string
  width: number
  height: number
  frontCards: DeckCard[]
  backCards: DeckCard[]
  isSharedBack?: boolean
  sharedBackCard?: DeckCard
  ttsInfo?: Record<string, unknown>
}

/** 列表项 = 数据 + 工作区相对路径 */
export interface DeckFile extends DeckData {
  path: string
}

export interface ContentFile {
  name: string
  path: string
}

export type DeckSide = 'front' | 'back'

const IMAGE_EXT = /\.(png|jpg|jpeg|gif|bmp|webp|svg)$/i

/** 解析 .deck 内容（兼容旧 cards 字段格式：转为 frontCards） */
export function parseDeckData(content: string, path: string): DeckFile {
  const raw = JSON.parse(content) as DeckData & { cards?: { index: number; cardPath?: string; path?: string }[] }
  let frontCards = raw.frontCards ?? []
  if (raw.cards && !raw.frontCards) {
    frontCards = raw.cards.map((c) => ({ index: c.index, type: 'card' as const, path: c.cardPath ?? c.path ?? '' }))
  }
  return {
    name: raw.name,
    path,
    width: raw.width,
    height: raw.height,
    frontCards,
    backCards: raw.backCards ?? [],
    isSharedBack: raw.isSharedBack ?? false,
    sharedBackCard: raw.sharedBackCard,
    ttsInfo: raw.ttsInfo,
  }
}

/** 序列化为 .deck 文件内容（剔除 path 字段） */
export function serializeDeck(deck: DeckFile): string {
  const data: DeckData = {
    name: deck.name,
    width: deck.width,
    height: deck.height,
    frontCards: deck.frontCards,
    backCards: deck.backCards,
    isSharedBack: deck.isSharedBack,
    sharedBackCard: deck.sharedBackCard,
    ttsInfo: deck.ttsInfo,
  }
  return JSON.stringify(data, null, 2)
}

/** 从文件树收集全部 .card 文件 */
export function collectCards(node: FileNode, out: ContentFile[] = []): ContentFile[] {
  if (node.card_type || node.name.endsWith('.card')) {
    out.push({ name: node.name.replace(/\.card$/, ''), path: node.path })
  }
  node.children?.forEach((c) => collectCards(c, out))
  return out
}

/** 从文件树收集全部图片文件 */
export function collectImages(node: FileNode, out: ContentFile[] = []): ContentFile[] {
  if (!node.is_dir && IMAGE_EXT.test(node.name)) {
    out.push({ name: node.name, path: node.path })
  }
  node.children?.forEach((c) => collectImages(c, out))
  return out
}

/** 取指定面、指定位置的内容项 */
export function cardAtIndex(deck: DeckFile, index: number, side: DeckSide): DeckCard | undefined {
  const cards = side === 'front' ? deck.frontCards : deck.backCards
  return cards.find((c) => c.index === index)
}
