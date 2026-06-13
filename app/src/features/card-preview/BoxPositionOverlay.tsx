// 升级卡复选框定位层：在预览图上标记 box_position 点，点击复制卡图像素坐标
import { useState } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'

interface Props {
  /** 预览图 dataURL（叠加层与图片同包一层 relative 容器） */
  src: string
}

export default function BoxPositionOverlay({ src }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const boxPosition = useWorkspaceStore((s) => s.previewBoxPosition)
  const side = useWorkspaceStore((s) => s.currentSide)
  // 原图像素尺寸（onLoad 时获取，用于百分比定位免缩放换算）
  const [natural, setNatural] = useState<{ w: number; h: number } | null>(null)

  const copy = async (x: number, y: number) => {
    await navigator.clipboard.writeText(`[${x}, ${y}]`)
    message.success(t('cardEditor.boxPositionCopied', '已复制坐标') + ` [${x}, ${y}]`)
  }

  // box_position 仅来自正面（升级卡）渲染，背面不显示标记
  const points = side === 'front' && natural ? boxPosition : []

  return (
    <div style={{ position: 'relative', display: 'inline-block' }}>
      <img
        src={src}
        alt="card preview"
        onLoad={(e) =>
          setNatural({ w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight })
        }
        style={{
          maxWidth: '100%',
          maxHeight: 'calc(100vh - 96px)',
          objectFit: 'contain',
          boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
          borderRadius: 6,
          display: 'block',
        }}
      />
      {points.map(([x, y], i) => (
        <div
          key={i}
          title={`[${x}, ${y}]`}
          onClick={() => copy(x, y)}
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
    </div>
  )
}
