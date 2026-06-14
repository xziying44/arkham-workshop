// 面板拖拽分割条（复刻旧 ResizeSplitter.vue 交互）；Pointer Events 兼容鼠标/触摸/触控笔
import { useRef } from 'react'

interface Props {
  onDelta: (dx: number) => void
}

export default function ResizeSplitter({ onDelta }: Props) {
  const lastX = useRef(0)

  const onPointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    const el = e.currentTarget
    el.setPointerCapture(e.pointerId)
    lastX.current = e.clientX
    const move = (ev: PointerEvent) => {
      onDelta(ev.clientX - lastX.current)
      lastX.current = ev.clientX
    }
    const up = (ev: PointerEvent) => {
      el.releasePointerCapture(ev.pointerId)
      el.removeEventListener('pointermove', move)
      el.removeEventListener('pointerup', up)
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
    }
    el.addEventListener('pointermove', move)
    el.addEventListener('pointerup', up)
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
  }

  return (
    <div
      onPointerDown={onPointerDown}
      style={{
        width: 5,
        cursor: 'col-resize',
        background: 'rgba(128,128,128,0.15)',
        flexShrink: 0,
        touchAction: 'none',
      }}
    />
  )
}
