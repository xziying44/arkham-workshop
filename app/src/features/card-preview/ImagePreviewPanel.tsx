// 图像预览面板：卡 JSON → debounce → generate_card → dataURL 展示
import { useEffect, useRef, useState } from 'react'
import { Alert, Empty, Flex, Segmented, Spin } from 'antd'
import { useTranslation } from 'react-i18next'
import { generateCard } from '../../shared/api/card'
import { useWorkspaceStore } from '../../shared/store/workspace'

const DEBOUNCE_MS = 500

export default function ImagePreviewPanel() {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const previewImage = useWorkspaceStore((s) => s.previewImage)
  const previewBackImage = useWorkspaceStore((s) => s.previewBackImage)
  const previewError = useWorkspaceStore((s) => s.previewError)
  const setPreview = useWorkspaceStore((s) => s.setPreview)

  const [loading, setLoading] = useState(false)
  const [side, setSide] = useState<'front' | 'back'>('front')
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)
  // 渲染竞态防护：只采纳最后一次请求的结果
  const requestId = useRef(0)

  useEffect(() => {
    if (!cardData) return
    if (timer.current) clearTimeout(timer.current)
    timer.current = setTimeout(async () => {
      const id = ++requestId.current
      setLoading(true)
      try {
        const r = await generateCard(cardData)
        if (id === requestId.current) {
          setPreview(r.image, r.back_image ?? null, null)
          setSide('front')
        }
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

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.layout.imagePreview')} />
      </Flex>
    )
  }

  const img = side === 'back' ? previewBackImage : previewImage

  return (
    <Flex vertical style={{ height: '100%', padding: 8 }} gap={8}>
      {previewBackImage && (
        <Segmented
          value={side}
          onChange={(v) => setSide(v as 'front' | 'back')}
          options={[
            { value: 'front', label: t('cardEditor.front', '正面') },
            { value: 'back', label: t('cardEditor.back', '背面') },
          ]}
        />
      )}
      {previewError && <Alert type="error" message={previewError} showIcon />}
      <Flex align="center" justify="center" style={{ flex: 1, overflow: 'hidden' }}>
        <Spin spinning={loading}>
          {img ? (
            <img
              src={img}
              alt="card preview"
              style={{ maxWidth: '100%', maxHeight: 'calc(100vh - 80px)', objectFit: 'contain' }}
            />
          ) : (
            !previewError && <Empty />
          )}
        </Spin>
      </Flex>
    </Flex>
  )
}
