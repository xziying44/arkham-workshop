// 首页：语言切换 + 最近项目 + 打开项目（结构对等旧 HomePage.vue）
import { useEffect, useState } from 'react'
import {
  Button,
  Card,
  Dropdown,
  Empty,
  Flex,
  List,
  Space,
  Typography,
  App as AntApp,
} from 'antd'
import {
  ClearOutlined,
  DeleteOutlined,
  FolderOpenOutlined,
  GlobalOutlined,
  MoonOutlined,
  SunOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { WorkspaceParams } from '../App'
import {
  clearRecentProjects,
  getRecentProjects,
  removeRecentProject,
  selectDirectory,
} from '../api/directory'
import { openWorkspace } from '../api/workspace'
import { setLanguage } from '../locales'
import LanguageWelcomeModal from '../components/LanguageWelcomeModal'

interface Props {
  dark: boolean
  onToggleTheme: () => void
  onNavigateToWorkspace: (params: WorkspaceParams) => void
}

export default function HomePage({ dark, onToggleTheme, onNavigateToWorkspace }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [recent, setRecent] = useState<string[]>([])

  const refreshRecent = () => {
    getRecentProjects()
      .then(setRecent)
      .catch(() => setRecent([]))
  }

  useEffect(refreshRecent, [])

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
      refreshRecent()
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
    <Flex vertical align="center" justify="center" style={{ height: '100%', padding: 24 }}>
      <LanguageWelcomeModal />
      <Space style={{ position: 'absolute', top: 16, right: 16 }}>
        <Dropdown
          menu={{
            items: [
              { key: 'zh', label: '简体中文' },
              { key: 'en', label: 'English' },
            ],
            onClick: ({ key }) => setLanguage(key),
          }}
        >
          <Button icon={<GlobalOutlined />} />
        </Dropdown>
        <Button icon={dark ? <SunOutlined /> : <MoonOutlined />} onClick={onToggleTheme} />
      </Space>

      <Typography.Title level={2}>{t('home.title')}</Typography.Title>
      <Typography.Paragraph type="secondary">{t('home.subtitle')}</Typography.Paragraph>

      <Button type="primary" size="large" icon={<FolderOpenOutlined />} onClick={handleOpen}>
        {t('home.actions.openProject')}
      </Button>

      <Card
        title={t('home.recentProjects.title')}
        style={{ width: 480, maxWidth: '90vw', marginTop: 32 }}
        extra={
          recent.length > 0 && (
            <Button
              type="text"
              size="small"
              icon={<ClearOutlined />}
              onClick={async () => {
                await clearRecentProjects()
                refreshRecent()
              }}
            >
              {t('home.recentProjects.clearRecords')}
            </Button>
          )
        }
      >
        {recent.length === 0 ? (
          <Empty description={t('home.recentProjects.emptyState')} />
        ) : (
          <List
            dataSource={recent}
            renderItem={(dir) => (
              <List.Item
                style={{ cursor: 'pointer' }}
                onClick={() => enterWorkspace(dir)}
                actions={[
                  <Button
                    key="rm"
                    type="text"
                    size="small"
                    icon={<DeleteOutlined />}
                    onClick={async (e) => {
                      e.stopPropagation()
                      setRecent(await removeRecentProject(dir))
                    }}
                  />,
                ]}
              >
                <List.Item.Meta
                  title={dir.split('/').pop()}
                  description={<Typography.Text type="secondary">{dir}</Typography.Text>}
                />
              </List.Item>
            )}
          />
        )}
      </Card>
    </Flex>
  )
}
