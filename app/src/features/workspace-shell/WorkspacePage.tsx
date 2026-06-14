// 工作区容器：侧边栏导航（主编辑器/内容包/语言/设置/关于），对等旧 WorkspacePage.vue
// 移动端：隐藏侧栏，顶栏 ☰ 唤出抽屉装裁剪后的导航
import { useState, type ReactNode } from 'react'
import { Layout, Menu, Button, Drawer, Flex, Typography } from 'antd'
import {
  ArrowLeftOutlined,
  AppstoreOutlined,
  EditOutlined,
  InfoCircleOutlined,
  MenuOutlined,
  MoonOutlined,
  SettingOutlined,
  SunOutlined,
  TranslationOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import WorkspaceMain from './WorkspaceMain'
import { PackageEditorPage } from '../package-editor'
import { LanguageConfigPage } from '../language-config'
import { SettingsPage as Settings } from '../settings'
import About from './About'
import { useIsMobile } from '../../shared/hooks/useIsMobile'

interface Props {
  mode: 'file' | 'folder'
  projectPath: string
  projectName: string
  dark: boolean
  onToggleTheme: () => void
  onNavigateToHome: () => void
}

type AreaKey = 'main' | 'package' | 'language' | 'settings' | 'about'

interface NavItem {
  key: AreaKey
  icon: ReactNode
  labelKey: string
  /** 移动端隐藏（重布局/双栏，不适配窄屏） */
  mobileHidden?: boolean
}

// 导航项单一信源：桌面 Sider 与移动端 Drawer 共用
const NAV_ITEMS: NavItem[] = [
  { key: 'main', icon: <EditOutlined />, labelKey: 'workspace.sidebar.navItems.workspace' },
  { key: 'package', icon: <AppstoreOutlined />, labelKey: 'workspace.sidebar.navItems.contentPackage', mobileHidden: true },
  { key: 'language', icon: <TranslationOutlined />, labelKey: 'workspace.sidebar.navItems.languageConfig', mobileHidden: true },
  { key: 'settings', icon: <SettingOutlined />, labelKey: 'workspace.sidebar.navItems.settings' },
  { key: 'about', icon: <InfoCircleOutlined />, labelKey: 'workspace.sidebar.navItems.about' },
]

export default function WorkspacePage(props: Props) {
  const { t } = useTranslation()
  const isMobile = useIsMobile()
  const [area, setArea] = useState<AreaKey>('main')
  const [drawerOpen, setDrawerOpen] = useState(false)

  // 移动端可见的导航项与 area；停在隐藏页时回落到主编辑器
  const visibleItems = isMobile ? NAV_ITEMS.filter((n) => !n.mobileHidden) : NAV_ITEMS
  const effectiveArea: AreaKey =
    isMobile && !visibleItems.some((n) => n.key === area) ? 'main' : area

  const handleSelect = (key: AreaKey) => {
    setArea(key)
    setDrawerOpen(false)
  }

  // 导航菜单（桌面/抽屉共用）
  const navMenu = (
    <Menu
      mode="inline"
      selectedKeys={[effectiveArea]}
      onClick={({ key }) => handleSelect(key as AreaKey)}
      items={visibleItems.map((n) => ({ key: n.key, icon: n.icon, label: t(n.labelKey) }))}
      style={{ flex: 1, borderInlineEnd: 'none' }}
    />
  )

  // 侧栏/抽屉主体：返回首页 + 项目名 + 导航 + 主题切换
  const sidebarBody = (
    <Flex vertical style={{ height: '100%' }}>
      <Button
        type="text"
        icon={<ArrowLeftOutlined />}
        style={{ margin: 8, textAlign: 'left' }}
        onClick={props.onNavigateToHome}
      >
        {t('workspace.sidebar.backToHome')}
      </Button>
      <Typography.Text
        ellipsis
        className="ak-display"
        type="secondary"
        style={{ padding: '0 16px 8px' }}
        title={props.projectPath}
      >
        {props.projectName}
      </Typography.Text>
      {navMenu}
      <Button
        type="text"
        icon={props.dark ? <SunOutlined /> : <MoonOutlined />}
        style={{ margin: 8 }}
        onClick={props.onToggleTheme}
      />
    </Flex>
  )

  const content = (
    <Layout.Content style={{ height: '100%', overflow: 'hidden' }}>
      {effectiveArea === 'main' && <WorkspaceMain />}
      {effectiveArea === 'package' && <PackageEditorPage />}
      {effectiveArea === 'language' && <LanguageConfigPage />}
      {effectiveArea === 'settings' && <Settings />}
      {effectiveArea === 'about' && <About />}
    </Layout.Content>
  )

  // 移动端：顶栏 ☰ + 抽屉，无固定侧栏
  if (isMobile) {
    return (
      <Layout style={{ height: '100%' }}>
        <Flex
          align="center"
          gap={8}
          style={{ padding: 8, borderBottom: '1px solid var(--ak-border-subtle)', flexShrink: 0 }}
        >
          <Button type="text" icon={<MenuOutlined />} onClick={() => setDrawerOpen(true)} />
          <Typography.Text ellipsis className="ak-display" type="secondary">
            {props.projectName}
          </Typography.Text>
        </Flex>
        <Drawer
          placement="left"
          open={drawerOpen}
          onClose={() => setDrawerOpen(false)}
          size={240}
          styles={{ body: { padding: 0 } }}
        >
          {sidebarBody}
        </Drawer>
        {content}
      </Layout>
    )
  }

  // 桌面：固定可折叠侧栏（逐字保留原布局）
  return (
    <Layout style={{ height: '100%' }}>
      <Layout.Sider
        width={200}
        collapsible
        collapsedWidth={56}
        style={{ borderRight: '1px solid var(--ak-border-subtle)' }}
      >
        {sidebarBody}
      </Layout.Sider>
      {content}
    </Layout>
  )
}
