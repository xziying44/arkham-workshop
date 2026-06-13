// 牌库列表加载/增删改：扫描 DeckBuilder/ 下 .deck 文件，维护可用卡牌与图片清单
import { useCallback, useEffect, useState } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import {
  createDirectory,
  createFile,
  deleteItem,
  getFileContent,
  getFileTree,
  saveFileContent,
} from '../../shared/api/workspace'
import type { FileNode } from '../../shared/api/types'
import {
  collectCards,
  collectImages,
  parseDeckData,
  serializeDeck,
  type ContentFile,
  type DeckData,
  type DeckFile,
} from './types'

/** 在文件树中查找 DeckBuilder 目录节点 */
function findDeckDir(node: FileNode): FileNode | null {
  if (node.name === 'DeckBuilder' && node.is_dir) return node
  for (const child of node.children ?? []) {
    const found = findDeckDir(child)
    if (found) return found
  }
  return null
}

export interface UseDecks {
  decks: DeckFile[]
  cards: ContentFile[]
  images: ContentFile[]
  loading: boolean
  reload: () => Promise<void>
  createDeck: (name: string, width: number, height: number) => Promise<DeckFile | null>
  deleteDeck: (deck: DeckFile) => Promise<void>
  saveDeck: (deck: DeckFile) => Promise<void>
}

export function useDecks(): UseDecks {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [decks, setDecks] = useState<DeckFile[]>([])
  const [cards, setCards] = useState<ContentFile[]>([])
  const [images, setImages] = useState<ContentFile[]>([])
  const [loading, setLoading] = useState(false)

  const reload = useCallback(async () => {
    setLoading(true)
    try {
      // 确保 DeckBuilder 目录存在（已存在则忽略错误）
      await createDirectory('', 'DeckBuilder').catch(() => {})
      const tree = await getFileTree()
      const dir = findDeckDir(tree)
      const loaded: DeckFile[] = []
      for (const file of dir?.children ?? []) {
        if (!file.name.endsWith('.deck')) continue
        try {
          loaded.push(parseDeckData(await getFileContent(file.path), file.path))
        } catch (e) {
          console.error('加载牌库文件失败:', file.path, e)
        }
      }
      setDecks(loaded)
      setCards(collectCards(tree))
      setImages(collectImages(tree))
    } catch (e) {
      console.error('加载牌库列表失败:', e)
      message.error(t('deckBuilder.messages.loadFailed', '加载牌库失败'))
    } finally {
      setLoading(false)
    }
  }, [message, t])

  useEffect(() => {
    void reload()
  }, [reload])

  const createDeck = useCallback(
    async (name: string, width: number, height: number): Promise<DeckFile | null> => {
      try {
        await createDirectory('', 'DeckBuilder').catch(() => {})
        const data: DeckData = { name, width, height, frontCards: [], backCards: [], isSharedBack: false }
        const path = `DeckBuilder/${name}.deck`
        await createFile('DeckBuilder', `${name}.deck`, JSON.stringify(data, null, 2))
        const deck: DeckFile = { ...data, path }
        setDecks((list) => [...list, deck])
        message.success(t('deckBuilder.messages.createSuccess', '创建成功'))
        return deck
      } catch (e) {
        console.error('创建牌库失败:', e)
        message.error(t('deckBuilder.messages.createFailed', '创建失败'))
        return null
      }
    },
    [message, t],
  )

  const deleteDeck = useCallback(
    async (deck: DeckFile) => {
      await deleteItem(deck.path)
      setDecks((list) => list.filter((d) => d.path !== deck.path))
      message.success(t('deckBuilder.messages.deleteSuccess', '删除成功'))
    },
    [message, t],
  )

  const saveDeck = useCallback(
    async (deck: DeckFile) => {
      await saveFileContent(deck.path, serializeDeck(deck))
      setDecks((list) => list.map((d) => (d.path === deck.path ? deck : d)))
      message.success(t('deckBuilder.messages.saveSuccess', '保存成功'))
    },
    [message, t],
  )

  return { decks, cards, images, loading, reload, createDeck, deleteDeck, saveDeck }
}
