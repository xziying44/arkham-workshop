// 画布交互：拖拽改 offset、四向手柄改 crop（含旋转逆变换与翻转方向交换）、Alt 滚轮缩放
import { useRef } from 'react'
import type { PictureLayout } from './types'

export type ResizeHandle = 'top' | 'right' | 'bottom' | 'left'

interface Options {
  layout: PictureLayout
  /** 预览画布缩比（屏幕像素 → 原图像素换算用） */
  scaleRatio: number
  onChange: (layout: PictureLayout) => void
  /** 交互结束（mouseup）时触发，用于提交归一后的布局 */
  onCommit: () => void
}

export function useLayoutInteraction({ layout, scaleRatio, onChange, onCommit }: Options) {
  // 用 ref 持最新 layout，避免拖拽闭包过期
  const layoutRef = useRef(layout)
  layoutRef.current = layout

  const actualScale = layout.scale * scaleRatio

  /** 拖拽：offset 在变换链最后应用，鼠标位移直接映射画布坐标（无需逆旋转） */
  const startDrag = (e: React.MouseEvent) => {
    e.preventDefault()
    const startX = e.clientX
    const startY = e.clientY
    const base = { ...layoutRef.current.offset }
    const move = (ev: MouseEvent) => {
      onChange({
        ...layoutRef.current,
        offset: {
          x: base.x + (ev.clientX - startX) / scaleRatio,
          y: base.y + (ev.clientY - startY) / scaleRatio,
        },
      })
    }
    const up = () => {
      window.removeEventListener('mousemove', move)
      window.removeEventListener('mouseup', up)
      onCommit()
    }
    window.addEventListener('mousemove', move)
    window.addEventListener('mouseup', up)
  }

  /** 手柄缩放：屏幕位移 → 除以显示比例 → 逆旋转 → 翻转交换方向 → 改对应 crop 边 */
  const startResize = (handle: ResizeHandle) => (e: React.MouseEvent) => {
    e.preventDefault()
    e.stopPropagation()
    const startX = e.clientX
    const startY = e.clientY
    const baseCrop = { ...layoutRef.current.crop }
    const move = (ev: MouseEvent) => {
      const cur = layoutRef.current
      let dx = (ev.clientX - startX) / (cur.scale * scaleRatio)
      let dy = (ev.clientY - startY) / (cur.scale * scaleRatio)
      // 逆旋转：屏幕坐标位移换算到原图坐标系
      if (cur.rotation !== 0) {
        const rad = (-cur.rotation * Math.PI) / 180
        const cos = Math.cos(rad)
        const sin = Math.sin(rad)
        const ox = dx
        const oy = dy
        dx = ox * cos - oy * sin
        dy = ox * sin + oy * cos
      }
      // 翻转：镜像后手柄拖动方向反转
      if (cur.flip_horizontal && (handle === 'left' || handle === 'right')) {
        dx = -dx
      }
      if (cur.flip_vertical && (handle === 'top' || handle === 'bottom')) {
        dy = -dy
      }
      const crop = { ...baseCrop }
      switch (handle) {
        case 'top':
          crop.top = Math.max(0, baseCrop.top + dy)
          break
        case 'bottom':
          crop.bottom = Math.max(0, baseCrop.bottom - dy)
          break
        case 'left':
          crop.left = Math.max(0, baseCrop.left + dx)
          break
        case 'right':
          crop.right = Math.max(0, baseCrop.right - dx)
          break
      }
      onChange({ ...cur, crop })
    }
    const up = () => {
      window.removeEventListener('mousemove', move)
      window.removeEventListener('mouseup', up)
      onCommit()
    }
    window.addEventListener('mousemove', move)
    window.addEventListener('mouseup', up)
  }

  /** Alt + 滚轮缩放（不按 Alt 让页面正常滚动） */
  const onWheel = (e: React.WheelEvent) => {
    if (!e.altKey) return
    e.preventDefault()
    const delta = e.deltaY > 0 ? -0.05 : 0.05
    const cur = layoutRef.current
    onChange({
      ...cur,
      scale: parseFloat(Math.max(0.1, Math.min(5, cur.scale + delta)).toFixed(2)),
    })
  }

  return { startDrag, startResize, onWheel, actualScale }
}
