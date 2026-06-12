// 最近项目列表（数据逻辑在 useRecentProjects）
import { Button, Empty, Flex, List, Typography } from 'antd'
import { ClearOutlined, DeleteOutlined, FolderOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { useRecentProjects } from './useRecentProjects'

interface Props {
  onOpen: (dir: string) => void
}

export default function RecentProjectList({ onOpen }: Props) {
  const { t } = useTranslation()
  const { recent, remove, clear } = useRecentProjects()

  return (
    <Flex vertical style={{ flex: 1 }}>
      <Flex justify="space-between" align="baseline" style={{ marginBottom: 8 }}>
        <Typography.Text className="ak-display" style={{ fontSize: 18 }}>
          {t('home.recentProjects.title')}
        </Typography.Text>
        {recent.length > 0 && (
          <Button type="text" size="small" icon={<ClearOutlined />} onClick={clear}>
            {t('home.recentProjects.clearRecords')}
          </Button>
        )}
      </Flex>
      <div
        style={{
          height: 1,
          background: 'var(--ak-border-subtle)',
          marginBottom: 8,
        }}
      />
      {recent.length === 0 ? (
        <Empty
          description={t('home.recentProjects.emptyState')}
          style={{ marginTop: 48 }}
        />
      ) : (
        <List
          dataSource={recent}
          renderItem={(dir) => (
            <List.Item
              style={{ cursor: 'pointer', paddingLeft: 8, paddingRight: 8 }}
              onClick={() => onOpen(dir)}
              actions={[
                <Button
                  key="rm"
                  type="text"
                  size="small"
                  icon={<DeleteOutlined />}
                  onClick={(e) => {
                    e.stopPropagation()
                    remove(dir)
                  }}
                />,
              ]}
            >
              <List.Item.Meta
                avatar={<FolderOutlined style={{ color: 'var(--ak-accent)', fontSize: 18 }} />}
                title={dir.split('/').pop()}
                description={
                  <Typography.Text
                    type="secondary"
                    style={{ fontFamily: 'var(--ak-font-mono)', fontSize: 12 }}
                  >
                    {dir}
                  </Typography.Text>
                }
              />
            </List.Item>
          )}
        />
      )}
    </Flex>
  )
}
