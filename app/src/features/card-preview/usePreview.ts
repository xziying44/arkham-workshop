// 预览渲染逻辑：卡 JSON → debounce → generate_card（竞态防护）
import { useEffect, useRef, useState } from 'react'
import { generateCard } from '../../shared/api/card'
import { useWorkspaceStore } from '../../shared/store/workspace'

const DEBOUNCE_MS = 500

export function usePreview() {
  const cardData = useWorkspaceStore((s) => s.cardData)
  const previewImage = useWorkspaceStore((s) => s.previewImage)
  const previewBackImage = useWorkspaceStore((s) => s.previewBackImage)
  const previewError = useWorkspaceStore((s) => s.previewError)
  const setPreview = useWorkspaceStore((s) => s.setPreview)

  const [loading, setLoading] = useState(false)
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)
  // 只采纳最后一次请求的结果
  const requestId = useRef(0)

  useEffect(() => {
    if (!cardData) return
    if (timer.current) clearTimeout(timer.current)
    timer.current = setTimeout(async () => {
      const id = ++requestId.current
      setLoading(true)
      try {
        const r = await generateCard(cardData)
        if (id === requestId.current)
          setPreview(r.image, r.back_image ?? null, null, r.box_position)
      } catch (e) {
        if (id === requestId.current) setPreview(null, null, String(e))
      } finally {
        if (id === requestId.current) setLoading(false)
      }
    }, DEBOUNCE_MS)
    return () => {
      if (timer.current) clearTimeout(timer.current)
    }
  }, [cardData, setPreview])

  return { cardData, previewImage, previewBackImage, previewError, loading }
}
