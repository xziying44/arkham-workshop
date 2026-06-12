// 根组件：主题（亮/暗）+ 页面切换（home ↔ workspace），结构对等旧 App.vue
import { useState } from 'react'
import { ConfigProvider, theme as antdTheme, App as AntApp } from 'antd'
import zhCN from 'antd/locale/zh_CN'
import './locales'
import HomePage from './pages/HomePage'
import WorkspacePage from './pages/workspace/WorkspacePage'

export interface WorkspaceParams {
  mode: 'file' | 'folder'
  projectPath: string
  projectName: string
}

export default function App() {
  const [dark, setDark] = useState(false)
  const [page, setPage] = useState<'home' | 'workspace'>('home')
  const [params, setParams] = useState<WorkspaceParams | null>(null)

  return (
    <ConfigProvider
      locale={zhCN}
      theme={{ algorithm: dark ? antdTheme.darkAlgorithm : antdTheme.defaultAlgorithm }}
    >
      <AntApp style={{ height: '100%' }}>
        {page === 'home' ? (
          <HomePage
            dark={dark}
            onToggleTheme={() => setDark((d) => !d)}
            onNavigateToWorkspace={(p) => {
              setParams(p)
              setPage('workspace')
            }}
          />
        ) : (
          params && (
            <WorkspacePage
              {...params}
              dark={dark}
              onToggleTheme={() => setDark((d) => !d)}
              onNavigateToHome={() => setPage('home')}
            />
          )
        )}
      </AntApp>
    </ConfigProvider>
  )
}
