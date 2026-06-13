// 升级卡坐标点层：按原图百分比定位，放在 transform 容器内随缩放对齐；点击复制坐标（拖拽不误触）
import { useRef } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'

interface Props {
  /** 原图像素尺寸（由 viewer 在图片加载后注入） */
  natural: { w: number; h: number } | null
}

const DRAG_THRESHOLD = 4

export default function BoxPositionOverlay({ natural }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const boxPosition = useWorkspaceStore((s) => s.previewBoxPosition)
  const side = useWorkspaceStore((s) => s.currentSide)
  const down = useRef<{ x: number; y: number } | null>(null)

  // 坐标点仅来自正面（升级卡）渲染
  const points = side === 'front' && natural ? boxPosition : []

  const copy = async (x: number, y: number) => {
    await navigator.clipboard.writeText(`[${x}, ${y}]`)
    message.success(t('cardEditor.boxPositionCopied', '已复制坐标') + ` [${x}, ${y}]`)
  }

  return (
    <>
      {points.map(([x, y], i) => (
        <div
          key={i}
          title={`[${x}, ${y}]`}
          onMouseDown={(e) => {
            down.current = { x: e.clientX, y: e.clientY }
          }}
          onClick={(e) => {
            const d = down.current
            if (!d) return
            const moved = Math.hypot(e.clientX - d.x, e.clientY - d.y)
            if (moved <= DRAG_THRESHOLD) copy(x, y)
          }}
          style={{
            position: 'absolute',
            left: `${(x / natural!.w) * 100}%`,
            top: `${(y / natural!.h) * 100}%`,
            width: 14,
            height: 14,
            transform: 'translate(-50%, -50%)',
            borderRadius: '50%',
            border: '2px solid var(--ak-accent)',
            background: 'rgba(184, 146, 62, 0.25)',
            cursor: 'pointer',
          }}
        />
      ))}
    </>
  )
}
