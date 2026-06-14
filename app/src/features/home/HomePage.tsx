// 首页：品牌区 + 操作区（最近项目/打开工作区），视觉走主题 tokens
import { Button, Dropdown, Flex, Space, Typography, App as AntApp } from 'antd'
import {
  FolderOpenOutlined,
  GlobalOutlined,
  MoonOutlined,
  SunOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { WorkspaceParams } from '../../App'
import { selectDirectory } from '../../shared/api/directory'
import { openWorkspace } from '../../shared/api/workspace'
import { setLanguage } from '../../shared/i18n'
import LanguageWelcomeModal from './LanguageWelcomeModal'
import RecentProjectList from './RecentProjectList'

interface Props {
  dark: boolean
  onToggleTheme: () => void
  onNavigateToWorkspace: (params: WorkspaceParams) => void
}

export default function HomePage({ dark, onToggleTheme, onNavigateToWorkspace }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()

  const enterWorkspace = async (dir: string) => {
    try {
      const info = await openWorkspace(dir)
      onNavigateToWorkspace({
        mode: 'folder',
        projectPath: info.directory,
        projectName: info.name,
      })
    } catch (e) {
      message.error(String(e))
    }
  }

  const handleOpen = async () => {
    try {
      const dir = await selectDirectory()
      if (dir) await enterWorkspace(dir)
    } catch (e) {
      message.error(String(e))
    }
  }

  return (
    <Flex wrap style={{ height: '100%' }}>
      <LanguageWelcomeModal />

      {/* 品牌区：衬线标题 + 金线分隔（档案标签质感） */}
      <Flex
        vertical
        justify="center"
        style={{
          flex: '0 0 42%',
          minWidth: 300,
          padding: '0 56px',
          background: 'var(--ak-bg-panel)',
          borderRight: '1px solid var(--ak-border-subtle)',
        }}
      >
        <div className="ak-display" style={{ fontSize: 40, lineHeight: 1.3 }}>
          {t('home.title')}
        </div>
        <div
          style={{
            width: 64,
            height: 2,
            background: 'var(--ak-accent)',
            margin: '20px 0',
          }}
        />
        <Typography.Text type="secondary" style={{ fontSize: 15 }}>
          {t('home.subtitle')}
        </Typography.Text>
        <Button
          type="primary"
          size="large"
          icon={<FolderOpenOutlined />}
          onClick={handleOpen}
          style={{ marginTop: 40, width: 'fit-content' }}
        >
          {t('home.actions.openProject')}
        </Button>
        <Typography.Text type="secondary" style={{ marginTop: 12, fontSize: 12 }}>
          {t('home.actions.openProjectDesc')}
        </Typography.Text>
      </Flex>

      {/* 操作区：最近项目 */}
      <Flex vertical style={{ flex: 1, minWidth: 300, padding: '48px 56px', overflow: 'auto' }}>
        <Flex justify="flex-end" style={{ marginBottom: 24 }}>
          <Space>
            <Dropdown
              menu={{
                items: [
                  { key: 'zh', label: '简体中文' },
                  { key: 'en', label: 'English' },
                ],
                onClick: ({ key }) => setLanguage(key),
              }}
            >
              <Button type="text" icon={<GlobalOutlined />} />
            </Dropdown>
            <Button
              type="text"
              icon={dark ? <SunOutlined /> : <MoonOutlined />}
              onClick={onToggleTheme}
            />
          </Space>
        </Flex>
        <RecentProjectList onOpen={enterWorkspace} />
      </Flex>
    </Flex>
  )
}
