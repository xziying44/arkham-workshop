// 布局预览画布：图片 transform 链 + 裁剪框 + 四向手柄
// transform 顺序与后端 paste_image_with_transform 一致：scale → flip → rotate → offset
// （CSS transform 从右到左执行，故书写顺序相反）
import { useState } from 'react'
import type { PictureLayout } from './types'
import { useLayoutInteraction, type ResizeHandle } from './useLayoutInteraction'

interface Props {
  imageSrc: string
  layout: PictureLayout
  scaleRatio: number
  onChange: (layout: PictureLayout) => void
  onCommit: () => void
  onImageLoad: (width: number, height: number) => void
}

const HANDLES: ResizeHandle[] = ['top', 'right', 'bottom', 'left']

const HANDLE_POS: Record<ResizeHandle, React.CSSProperties> = {
  top: { top: -6, left: '50%', marginLeft: -6, cursor: 'ns-resize' },
  bottom: { bottom: -6, left: '50%', marginLeft: -6, cursor: 'ns-resize' },
  left: { left: -6, top: '50%', marginTop: -6, cursor: 'ew-resize' },
  right: { right: -6, top: '50%', marginTop: -6, cursor: 'ew-resize' },
}

export default function LayoutCanvas({
  imageSrc,
  layout,
  scaleRatio,
  onChange,
  onCommit,
  onImageLoad,
}: Props) {
  const [dragging, setDragging] = useState(false)
  const { startDrag, startResize, onWheel, actualScale } = useLayoutInteraction({
    layout,
    scaleRatio,
    onChange,
    onCommit,
  })

  const transforms = [
    `translate(${layout.offset.x * scaleRatio}px, ${layout.offset.y * scaleRatio}px)`,
    layout.rotation !== 0 ? `rotate(${layout.rotation}deg)` : '',
    layout.flip_vertical ? 'scaleY(-1)' : '',
    layout.flip_horizontal ? 'scaleX(-1)' : '',
    `scale(${actualScale})`,
  ]
    .filter(Boolean)
    .join(' ')

  return (
    <div
      onWheel={onWheel}
      style={{
        position: 'relative',
        height: 420,
        overflow: 'hidden',
        background: 'var(--ak-bg-base)',
        border: '1px solid var(--ak-border)',
        borderRadius: 3,
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
      }}
    >
      <div
        style={{ position: 'relative', transform: transforms, cursor: dragging ? 'grabbing' : 'grab' }}
        onMouseDown={(e) => {
          setDragging(true)
          startDrag(e)
          const up = () => {
            setDragging(false)
            window.removeEventListener('mouseup', up)
          }
          window.addEventListener('mouseup', up)
        }}
      >
        <img
          src={imageSrc}
          alt="illustration"
          draggable={false}
          onLoad={(e) => {
            const img = e.currentTarget
            onImageLoad(img.naturalWidth, img.naturalHeight)
          }}
          style={{ display: 'block', userSelect: 'none' }}
        />
        {/* 裁剪框：inset 直接用原图像素（画布已被 scale 整体缩放） */}
        <div
          style={{
            position: 'absolute',
            top: layout.crop.top,
            right: layout.crop.right,
            bottom: layout.crop.bottom,
            left: layout.crop.left,
            border: '2px dashed var(--ak-accent)',
            boxShadow: '0 0 0 9999px rgba(0,0,0,0.55)',
          }}
        >
          {HANDLES.map((h) => (
            <div
              key={h}
              onMouseDown={startResize(h)}
              style={{
                position: 'absolute',
                width: 12,
                height: 12,
                background: 'var(--ak-accent)',
                borderRadius: 2,
                // 抵消画布缩放，手柄保持固定视觉尺寸
                transform: `scale(${1 / actualScale})`,
                ...HANDLE_POS[h],
              }}
            />
          ))}
        </div>
      </div>
    </div>
  )
}
