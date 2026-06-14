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
  // 容器节点与原图尺寸（fit 计算用）；用户是否已手动控制视图
  const containerRef = useRef<HTMLDivElement | null>(null)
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

  // 容器回调 ref：节点挂载/卸载时同步挂上/断开 IntersectionObserver。
  // 必须用回调 ref 而非 useEffect——预览图是条件渲染的，容器节点出现的时机晚于 hook 挂载，
  // useEffect 只在挂载时跑一次会错过节点，导致 observer 永远没 observe 上。
  // 用途：预览「变为可见」时自动适应——移动端用 display 切换三视图，图片常在隐藏态加载，
  // 那时容器尺寸为 0、computeFitScale 回退成 100%，揭示后必须重新适应。
  // 用 IntersectionObserver 判定可见性比监听尺寸可靠：display:none↔block 必然改变相交状态。
  // 仅在用户未手动缩放/平移时自动适应；桌面预览常驻可见，行为零回归。
  const ioRef = useRef<IntersectionObserver | null>(null)
  const setContainer = useCallback(
    (el: HTMLDivElement | null) => {
      ioRef.current?.disconnect()
      ioRef.current = null
      containerRef.current = el
      if (!el) return
      const io = new IntersectionObserver((entries) => {
        if (entries.some((e) => e.isIntersecting) && !userControlled.current) applyFit()
      })
      io.observe(el)
      ioRef.current = io
    },
    [applyFit],
  )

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

  return { state, setContainer, onImageLoad, onWheel, onMouseDown, zoomIn, zoomOut, reset, fit }
}
