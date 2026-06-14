// 移动端底部三视图配置（纯数据，供 MobileWorkspace 渲染与单测）
export type MobileViewId = 'file' | 'edit' | 'preview'

export interface MobileViewMeta {
  id: MobileViewId
  /** 底栏标签 i18n key */
  labelKey: string
  /** 图标标识，在 MobileWorkspace 内映射为实际 AntD 图标 */
  icon: 'folder' | 'edit' | 'picture'
}

/** 底栏三视图，顺序即展示顺序：文件 → 编辑 → 预览 */
export const MOBILE_VIEWS: MobileViewMeta[] = [
  { id: 'file', labelKey: 'workspace.mobileTab.file', icon: 'folder' },
  { id: 'edit', labelKey: 'workspace.mobileTab.edit', icon: 'edit' },
  { id: 'preview', labelKey: 'workspace.mobileTab.preview', icon: 'picture' },
]
