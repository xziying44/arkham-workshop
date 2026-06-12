// 面板拖拽分割条（复刻旧 ResizeSplitter.vue 交互）
import { useRef } from 'react'

interface Props {
  onDelta: (dx: number) => void
}

export default function ResizeSplitter({ onDelta }: Props) {
  const lastX = useRef(0)

  const onMouseDown = (e: React.MouseEvent) => {
    lastX.current = e.clientX
    const move = (ev: MouseEvent) => {
      onDelta(ev.clientX - lastX.current)
      lastX.current = ev.clientX
    }
    const up = () => {
      window.removeEventListener('mousemove', move)
      window.removeEventListener('mouseup', up)
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
    }
    window.addEventListener('mousemove', move)
    window.addEventListener('mouseup', up)
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
  }

  return (
    <div
      onMouseDown={onMouseDown}
      style={{
        width: 5,
        cursor: 'col-resize',
        background: 'rgba(128,128,128,0.15)',
        flexShrink: 0,
      }}
    />
  )
}
