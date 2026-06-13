// 预览视图：transform 容器同时包住图片与坐标点层，统一缩放/平移
import { useState } from 'react'
import BoxPositionOverlay from './BoxPositionOverlay'
import type { ViewerState } from './useImageViewer'

interface Props {
  src: string
  state: ViewerState
  containerRef: React.RefObject<HTMLDivElement | null>
  onImageLoad: (natural: { w: number; h: number }) => void
  onWheel: (e: React.WheelEvent) => void
  onMouseDown: (e: React.MouseEvent) => void
}

export default function PreviewViewer({
  src,
  state,
  containerRef,
  onImageLoad,
  onWheel,
  onMouseDown,
}: Props) {
  const [natural, setNatural] = useState<{ w: number; h: number } | null>(null)

  return (
    <div
      ref={containerRef}
      onWheel={onWheel}
      onMouseDown={onMouseDown}
      style={{
        flex: 1,
        width: '100%',
        height: '100%',
        overflow: 'hidden',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        cursor: 'grab',
      }}
    >
      <div
        style={{
          position: 'relative',
          transform: `scale(${state.scale}) translate(${state.offsetX}px, ${state.offsetY}px)`,
          transformOrigin: 'center center',
          lineHeight: 0,
        }}
      >
        <img
          src={src}
          alt="card preview"
          draggable={false}
          onLoad={(e) => {
            const nat = { w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight }
            setNatural(nat)
            onImageLoad(nat)
          }}
          style={{
            display: 'block',
            boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
            borderRadius: 6,
            userSelect: 'none',
          }}
        />
        <BoxPositionOverlay natural={natural} />
      </div>
    </div>
  )
}
