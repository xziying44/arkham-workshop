// 移动端工作区：单列整屏 + 底部三视图切换（文件 / 编辑 / 预览）
import { useEffect, useState, type ReactNode } from 'react'
import { Flex } from 'antd'
import { EditOutlined, FolderOutlined, PictureOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { FileTreePanel } from '../file-tree'
import { CardFormPanel as FormEditPanel } from '../card-form'
import { CardPreviewPanel as ImagePreviewPanel } from '../card-preview'
import { useWorkspaceStore } from '../../shared/store/workspace'
import { MOBILE_VIEWS, type MobileViewId, type MobileViewMeta } from './mobileViews'

/** 图标标识 → AntD 图标 */
const ICONS: Record<MobileViewMeta['icon'], ReactNode> = {
  folder: <FolderOutlined />,
  edit: <EditOutlined />,
  picture: <PictureOutlined />,
}

/**
 * 视图容器：三视图全部常驻挂载（与桌面三栏一致），用 display 切显隐而非条件挂载。
 * - 常驻挂载：切走再切回，文件树展开态/表单 Tab 与滚动都不丢失；
 * - display:none（而非 visibility）：隐藏的子树不参与绘制，切换不发卡、不残影。
 * 注意：display:none 会让文件树容器高度塌成 0，故 useContainerHeight 已忽略 0 高度、
 * 保留上次有效值，使虚拟滚动的 Tree 保持挂载不被卸载。
 */
function ViewPane({ active, children }: { active: boolean; children: ReactNode }) {
  return (
    <div style={{ flex: 1, minHeight: 0, overflow: 'hidden', display: active ? 'block' : 'none' }}>
      {children}
    </div>
  )
}

export default function MobileWorkspace() {
  const { t } = useTranslation()
  // 初始视图：已有选中卡则进「编辑」，否则进「文件」——新打开工作区无选中卡，先停在文件页便于选卡
  const [activeView, setActiveView] = useState<MobileViewId>(() =>
    useWorkspaceStore.getState().currentPath ? 'edit' : 'file',
  )

  // 选中新卡后自动切到「编辑」视图；订阅回调中 setState，不在 effect 同步体
  useEffect(() => {
    return useWorkspaceStore.subscribe((state, prev) => {
      if (state.currentPath && state.currentPath !== prev.currentPath) {
        setActiveView('edit')
      }
    })
  }, [])

  return (
    <Flex vertical style={{ height: '100%' }}>
      {/* 主区：三视图全部常驻，仅切 display 显隐，活动视图占满剩余空间 */}
      <ViewPane active={activeView === 'file'}>
        <FileTreePanel />
      </ViewPane>
      <ViewPane active={activeView === 'edit'}>
        <FormEditPanel />
      </ViewPane>
      <ViewPane active={activeView === 'preview'}>
        <ImagePreviewPanel />
      </ViewPane>

      {/* 底栏：三视图切换 */}
      <Flex style={{ borderTop: '1px solid var(--ak-border-subtle)', flexShrink: 0 }}>
        {MOBILE_VIEWS.map((v) => {
          const active = v.id === activeView
          return (
            <button
              key={v.id}
              type="button"
              onClick={() => setActiveView(v.id)}
              style={{
                flex: 1,
                display: 'flex',
                flexDirection: 'column',
                alignItems: 'center',
                gap: 2,
                padding: '8px 0',
                border: 'none',
                cursor: 'pointer',
                background: active ? 'var(--ak-bg-panel)' : 'transparent',
                color: active ? 'var(--ak-accent)' : 'inherit',
                fontSize: 12,
              }}
            >
              <span style={{ fontSize: 18 }}>{ICONS[v.icon]}</span>
              {t(v.labelKey)}
            </button>
          )
        })}
      </Flex>
    </Flex>
  )
}
