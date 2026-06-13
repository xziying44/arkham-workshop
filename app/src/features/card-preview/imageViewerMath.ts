// 预览视图纯数学：缩放范围与适应计算（无副作用，可单测）

export const ZOOM_MIN = 0.1
export const ZOOM_MAX = 5
export const ZOOM_STEP_WHEEL = 0.1
export const ZOOM_STEP_BUTTON = 0.2

interface Size {
  w: number
  h: number
}

/** 把缩放钳制在合法范围 */
export function clampScale(scale: number): number {
  return Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, scale))
}

/**
 * 计算图片适应容器的缩放比例：取宽高比例较小者保证完整可见，封顶 1（不放大）。
 * margin 预留工具栏/边距占用的空间。
 */
export function computeFitScale(
  container: Size,
  natural: Size,
  margin: Size = { w: 32, h: 64 },
): number {
  const cw = container.w - margin.w
  const ch = container.h - margin.h
  if (cw <= 0 || ch <= 0 || natural.w <= 0 || natural.h <= 0) return 1
  return Math.min(cw / natural.w, ch / natural.h, 1)
}
