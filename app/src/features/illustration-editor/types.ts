// 插画布局数据模型（与后端 paste_image_with_transform 的 transform_params 对应）

export interface PictureLayout {
  mode: 'auto' | 'custom'
  offset: { x: number; y: number }
  scale: number
  /** 裁剪（原图像素） */
  crop: { top: number; right: number; bottom: number; left: number }
  /** 旋转角度（度） */
  rotation: number
  flip_horizontal: boolean
  flip_vertical: boolean
}

export const defaultLayout: PictureLayout = {
  mode: 'auto',
  offset: { x: 0, y: 0 },
  scale: 1,
  crop: { top: 0, right: 0, bottom: 0, left: 0 },
  rotation: 0,
  flip_horizontal: false,
  flip_vertical: false,
}

/** 部分布局 → 完整布局（缺省字段补默认值，对等旧 watch 合并逻辑） */
export function mergeLayout(partial?: Partial<PictureLayout> | null): PictureLayout {
  return {
    ...defaultLayout,
    ...partial,
    offset: { ...defaultLayout.offset, ...partial?.offset },
    crop: { ...defaultLayout.crop, ...partial?.crop },
    rotation: partial?.rotation ?? 0,
    flip_horizontal: partial?.flip_horizontal ?? false,
    flip_vertical: partial?.flip_vertical ?? false,
  }
}

/** 预览画布缩比：大画/调查员卡原图大，缩小预览（对等旧 internalScaleRatio） */
export function previewScaleRatio(cardType?: string): number {
  if (cardType === '调查员' || cardType === '场景卡-大画' || cardType === '密谋卡-大画') {
    return 0.35
  }
  return 0.5
}

/** crop 归一约束：非负取整，且两侧之和不超过原图尺寸（对等旧 emitUpdate 前处理） */
export function clampCrop(layout: PictureLayout, width: number, height: number): PictureLayout {
  const crop = { ...layout.crop }
  for (const k of ['top', 'right', 'bottom', 'left'] as const) {
    crop[k] = Math.max(0, Math.round(crop[k]))
  }
  if (crop.top + crop.bottom >= height) {
    const total = crop.top + crop.bottom
    crop.top = (crop.top / total) * (height - 1)
    crop.bottom = (crop.bottom / total) * (height - 1)
  }
  if (crop.left + crop.right >= width) {
    const total = crop.left + crop.right
    crop.left = (crop.left / total) * (width - 1)
    crop.right = (crop.right / total) * (width - 1)
  }
  return { ...layout, crop }
}
