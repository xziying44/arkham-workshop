// 预览视图变换 hook：缩放/平移状态 + 滚轮/拖拽手势 + 按 imageKey 自动适应
import { useCallback, useRef, useState } from 'react'
import {
  clampScale,
  computeFitScale,
  ZOOM_STEP_BUTTON,
  ZOOM_STEP_WHEEL,
} from './imageViewerMath'

export interface ViewerState {
  scale: number
  offsetX: number
  offsetY: number
}

const INITIAL: ViewerState = { scale: 1, offsetX: 0, offsetY: 0 }

/**
 * @param imageKey 同卡同面稳定、切卡/切面才变——仅其变化时自动适应，避免编辑重渲弹回视图
 */
export function useImageViewer(imageKey: string) {
  const [state, setState] = useState<ViewerState>(INITIAL)
  // 容器与原图尺寸（fit 计算用）；用户是否已手动控制视图
  const containerRef = useRef<HTMLDivElement>(null)
  const naturalRef = useRef<{ w: number; h: number } | null>(null)
  const userControlled = useRef(false)
  const dragging = useRef<{ x: number; y: number; ox: number; oy: number } | null>(null)

  const applyFit = useCallback(() => {
    const el = containerRef.current
    const nat = naturalRef.current
    if (!el || !nat) return
    const scale = computeFitScale({ w: el.clientWidth, h: el.clientHeight }, nat)
    setState({ scale, offsetX: 0, offsetY: 0 })
  }, [])

  // 上次已适应的 imageKey：切卡/切面后首次加载时在回调里重置自动适应态（不在 render/effect 内做副作用）
  const fittedKey = useRef(imageKey)

  const onImageLoad = useCallback(
    (natural: { w: number; h: number }) => {
      naturalRef.current = natural
      if (fittedKey.current !== imageKey) {
        fittedKey.current = imageKey
        userControlled.current = false
      }
      if (!userControlled.current) applyFit()
    },
    [imageKey, applyFit],
  )

  const zoomBy = useCallback((delta: number) => {
    userControlled.current = true
    setState((s) => ({ ...s, scale: clampScale(s.scale + delta) }))
  }, [])

  const zoomIn = useCallback(() => zoomBy(ZOOM_STEP_BUTTON), [zoomBy])
  const zoomOut = useCallback(() => zoomBy(-ZOOM_STEP_BUTTON), [zoomBy])

  const reset = useCallback(() => {
    userControlled.current = true
    setState({ scale: 1, offsetX: 0, offsetY: 0 })
  }, [])

  const fit = useCallback(() => {
    userControlled.current = false
    applyFit()
  }, [applyFit])

  const onWheel = useCallback(
    (e: React.WheelEvent) => {
      e.preventDefault()
      zoomBy(e.deltaY > 0 ? -ZOOM_STEP_WHEEL : ZOOM_STEP_WHEEL)
    },
    [zoomBy],
  )

  const onMouseDown = useCallback(
    (e: React.MouseEvent) => {
      userControlled.current = true
      dragging.current = { x: e.clientX, y: e.clientY, ox: state.offsetX, oy: state.offsetY }
      const onMove = (ev: MouseEvent) => {
        const d = dragging.current
        if (!d) return
        setState((s) => ({
          ...s,
          offsetX: d.ox + (ev.clientX - d.x),
          offsetY: d.oy + (ev.clientY - d.y),
        }))
      }
      const onUp = () => {
        dragging.current = null
        document.removeEventListener('mousemove', onMove)
        document.removeEventListener('mouseup', onUp)
      }
      document.addEventListener('mousemove', onMove)
      document.addEventListener('mouseup', onUp)
    },
    [state.offsetX, state.offsetY],
  )

  return { state, containerRef, onImageLoad, onWheel, onMouseDown, zoomIn, zoomOut, reset, fit }
}
