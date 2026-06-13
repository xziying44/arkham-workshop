// 槽位内容预览图：渲染/读取后压缩为小图，按 type:path 模块级缓存
import { useEffect, useState } from 'react'
import { generateCard } from '../../shared/api/card'
import { getFileContent, getImageContent } from '../../shared/api/workspace'
import playerBack from '../../assets/cardbacks/player-back.jpg'
import encounterBack from '../../assets/cardbacks/encounter-back.jpg'
import type { DeckCard } from './types'

const CARDBACK_SRC: Record<string, string> = { player: playerBack, encounter: encounterBack }

/** 压缩为最长边 maxWidth 的 JPEG dataURL（对等旧 compressImage） */
const compressImage = (src: string, maxWidth = 120, quality = 0.7): Promise<string> =>
  new Promise((resolve, reject) => {
    const img = new Image()
    img.onload = () => {
      const canvas = document.createElement('canvas')
      const ratio = Math.min(maxWidth / img.width, maxWidth / img.height)
      canvas.width = img.width * ratio
      canvas.height = img.height * ratio
      canvas.getContext('2d')!.drawImage(img, 0, 0, canvas.width, canvas.height)
      resolve(canvas.toDataURL('image/jpeg', quality))
    }
    img.onerror = reject
    img.src = src
  })

/** 预览缓存：type:path → dataURL（卡牌内容变化需重进页面刷新，对等旧行为） */
const previewCache = new Map<string, Promise<string | null>>()

async function loadPreview(item: DeckCard): Promise<string | null> {
  try {
    if (item.type === 'card') {
      const content = await getFileContent(item.path)
      const result = await generateCard(JSON.parse(content))
      return result.image ? compressImage(result.image) : null
    }
    if (item.type === 'cardback') {
      const src = CARDBACK_SRC[item.path]
      return src ? compressImage(src) : null
    }
    if (item.type === 'image') {
      const content = await getImageContent(item.path)
      return compressImage(content)
    }
  } catch (e) {
    console.error('生成内容预览失败:', item.path, e)
  }
  return null
}

/** 取内容项的预览图 dataURL（未就绪时为 null） */
export function usePreview(item: DeckCard | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null)
  const key = item ? `${item.type}:${item.path}` : null

  useEffect(() => {
    if (!item || !key) {
      setUrl(null)
      return
    }
    let alive = true
    let promise = previewCache.get(key)
    if (!promise) {
      promise = loadPreview(item)
      previewCache.set(key, promise)
    }
    promise.then((v) => {
      if (alive) setUrl(v)
    })
    return () => {
      alive = false
    }
    // item 由 key 唯一标识
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key])

  return url
}
