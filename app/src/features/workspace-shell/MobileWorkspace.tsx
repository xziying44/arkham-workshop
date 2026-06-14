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

export default function MobileWorkspace() {
  const { t } = useTranslation()
  const [activeView, setActiveView] = useState<MobileViewId>('edit')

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
      {/* 主区：按当前视图渲染对应面板，占满剩余空间 */}
      <div style={{ flex: 1, minHeight: 0, overflow: 'auto' }}>
        {activeView === 'file' && <FileTreePanel />}
        {activeView === 'edit' && <FormEditPanel />}
        {activeView === 'preview' && <ImagePreviewPanel />}
      </div>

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
