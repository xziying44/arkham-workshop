// 工作区容器：侧边栏导航（主编辑器/牌库占位/设置/关于），对等旧 WorkspacePage.vue
import { useState } from 'react'
import { Layout, Menu, Button, Flex, Typography } from 'antd'
import {
  ArrowLeftOutlined,
  EditOutlined,
  AppstoreOutlined,
  InfoCircleOutlined,
  MoonOutlined,
  SettingOutlined,
  SunOutlined,
  TableOutlined,
  TranslationOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import WorkspaceMain from './WorkspaceMain'
import { DeckBuilderPage } from '../deck-builder'
import { PackageEditorPage } from '../package-editor'
import { LanguageConfigPage } from '../language-config'
import { SettingsPage as Settings } from '../settings'
import About from './About'

interface Props {
  mode: 'file' | 'folder'
  projectPath: string
  projectName: string
  dark: boolean
  onToggleTheme: () => void
  onNavigateToHome: () => void
}

type AreaKey = 'main' | 'deck' | 'package' | 'language' | 'settings' | 'about'

export default function WorkspacePage(props: Props) {
  const { t } = useTranslation()
  const [area, setArea] = useState<AreaKey>('main')

  return (
    <Layout style={{ height: '100%' }}>
      <Layout.Sider
        width={200}
        collapsible
        collapsedWidth={56}
        style={{ borderRight: '1px solid var(--ak-border-subtle)' }}
      >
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
          <Menu
            mode="inline"
            selectedKeys={[area]}
            onClick={({ key }) => setArea(key as AreaKey)}
            items={[
              { key: 'main', icon: <EditOutlined />, label: t('workspace.sidebar.navItems.workspace') },
              { key: 'deck', icon: <TableOutlined />, label: t('workspace.sidebar.navItems.deckBuilder') },
              {
                key: 'package',
                icon: <AppstoreOutlined />,
                label: t('workspace.sidebar.navItems.contentPackage'),
              },
              {
                key: 'language',
                icon: <TranslationOutlined />,
                label: t('workspace.sidebar.navItems.languageConfig'),
              },
              { key: 'settings', icon: <SettingOutlined />, label: t('workspace.sidebar.navItems.settings') },
              { key: 'about', icon: <InfoCircleOutlined />, label: t('workspace.sidebar.navItems.about') },
            ]}
            style={{ flex: 1 }}
          />
          <Button
            type="text"
            icon={props.dark ? <SunOutlined /> : <MoonOutlined />}
            style={{ margin: 8 }}
            onClick={props.onToggleTheme}
          />
        </Flex>
      </Layout.Sider>
      <Layout.Content style={{ height: '100%', overflow: 'hidden' }}>
        {area === 'main' && <WorkspaceMain />}
        {area === 'deck' && <DeckBuilderPage />}
        {area === 'package' && <PackageEditorPage />}
        {area === 'language' && <LanguageConfigPage />}
        {area === 'settings' && <Settings />}
        {area === 'about' && <About />}
      </Layout.Content>
    </Layout>
  )
}
