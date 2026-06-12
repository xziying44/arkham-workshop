// 主编辑器三栏：文件树 | 表单编辑 | 图像预览（对等旧 WorkspaceMain.vue 桌面布局）
import { useState } from 'react'
import { Flex } from 'antd'
import FileTreePanel from '../../components/FileTreePanel'
import FormEditPanel from '../../components/FormEditPanel'
import ImagePreviewPanel from '../../components/ImagePreviewPanel'
import ResizeSplitter from '../../components/ResizeSplitter'

const LEFT_KEY = 'arkham-panel-left'
const RIGHT_KEY = 'arkham-panel-right'

export default function WorkspaceMain() {
  // 面板宽度（px），持久化复刻旧交互
  const [leftWidth, setLeftWidth] = useState(() =>
    Number(localStorage.getItem(LEFT_KEY)) || 260,
  )
  const [rightWidth, setRightWidth] = useState(() =>
    Number(localStorage.getItem(RIGHT_KEY)) || 420,
  )

  return (
    <Flex style={{ height: '100%' }}>
      <div style={{ width: leftWidth, minWidth: 160, height: '100%', overflow: 'auto' }}>
        <FileTreePanel />
      </div>
      <ResizeSplitter
        onDelta={(dx) => {
          setLeftWidth((w) => {
            const next = Math.max(160, w + dx)
            localStorage.setItem(LEFT_KEY, String(next))
            return next
          })
        }}
      />
      <div style={{ flex: 1, minWidth: 240, height: '100%', overflow: 'auto' }}>
        <FormEditPanel />
      </div>
      <ResizeSplitter
        onDelta={(dx) => {
          setRightWidth((w) => {
            const next = Math.max(240, w - dx)
            localStorage.setItem(RIGHT_KEY, String(next))
            return next
          })
        }}
      />
      <div style={{ width: rightWidth, minWidth: 240, height: '100%', overflow: 'hidden' }}>
        <ImagePreviewPanel />
      </div>
    </Flex>
  )
}
