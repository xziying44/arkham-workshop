// 移动端断点：视口 < 768px。全应用唯一信源，规避散落的 @media
import { useSyncExternalStore } from 'react'

/** 移动端断点媒体查询；< 768px 视为移动端 */
export const MOBILE_QUERY = '(max-width: 767px)'

/** 订阅媒体查询变化，回调在断点跨越时触发 */
function subscribe(callback: () => void): () => void {
  const mql = window.matchMedia(MOBILE_QUERY)
  mql.addEventListener('change', callback)
  return () => mql.removeEventListener('change', callback)
}

/** 读取当前是否命中移动端断点 */
function getSnapshot(): boolean {
  return window.matchMedia(MOBILE_QUERY).matches
}

/** SSR / 无 window 兜底，按桌面处理（本工具为 CSR，仅防御） */
function getServerSnapshot(): boolean {
  return false
}

/** 当前视口是否为移动端宽度（响应式，断点跨越时自动重渲染） */
export function useIsMobile(): boolean {
  return useSyncExternalStore(subscribe, getSnapshot, getServerSnapshot)
}
