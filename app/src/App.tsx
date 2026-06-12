// 根装配：主题 Provider + 页面切换（不写业务逻辑，见 ARCHITECTURE.md）
import { useEffect, useState } from 'react'
import { ConfigProvider, App as AntApp } from 'antd'
import zhCN from 'antd/locale/zh_CN'
import './shared/i18n'
import { darkTheme, lightTheme } from './shared/theme/antdTheme'
import { HomePage } from './features/home'
import { WorkspacePage } from './features/workspace-shell'

export interface WorkspaceParams {
  mode: 'file' | 'folder'
  projectPath: string
  projectName: string
}

const THEME_KEY = 'arkham-theme'

export default function App() {
  const [dark, setDark] = useState(() => localStorage.getItem(THEME_KEY) !== 'light')
  const [page, setPage] = useState<'home' | 'workspace'>('home')
  const [params, setParams] = useState<WorkspaceParams | null>(null)

  // 同步 CSS 变量主题（global.css 的 data-theme 选择器）
  useEffect(() => {
    document.documentElement.dataset.theme = dark ? 'dark' : 'light'
    localStorage.setItem(THEME_KEY, dark ? 'dark' : 'light')
  }, [dark])

  return (
    <ConfigProvider locale={zhCN} theme={dark ? darkTheme : lightTheme}>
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
