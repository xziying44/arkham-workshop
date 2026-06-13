// 多语言卡牌配置页：左侧语言列表，右侧基础信息 + 字体设置 + 文本映射
import { useState } from 'react'
import { Layout, List, Button, Flex, Typography, Input, Form, Tabs, Empty, Tag, Spin } from 'antd'
import { PlusOutlined, DeleteOutlined, SaveOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { useLanguageConfig } from './useLanguageConfig'
import FontTable from './FontTable'
import TextTable from './TextTable'

export default function LanguageConfigPage() {
  const { t } = useTranslation()
  const lc = useLanguageConfig()
  const [selected, setSelected] = useState(0)
  const entry = lc.config[selected]

  return (
    <Layout style={{ height: '100%' }}>
      <Layout.Sider width={220} theme="light" style={{ borderRight: '1px solid var(--ak-border-subtle)' }}>
        <Flex vertical style={{ height: '100%' }}>
          <Flex justify="space-between" align="center" style={{ padding: '12px 12px 8px' }}>
            <Typography.Text strong className="ak-display">
              {t('languageConfig.languageList.title')}
            </Typography.Text>
            <Button size="small" icon={<PlusOutlined />} onClick={lc.addLanguage} />
          </Flex>
          {lc.config.length === 0 ? (
            <Typography.Text type="secondary" style={{ padding: 12 }}>
              {t('languageConfig.languageList.empty')}
            </Typography.Text>
          ) : (
            <List
              size="small"
              style={{ flex: 1, overflow: 'auto' }}
              dataSource={lc.config}
              renderItem={(item, i) => (
                <List.Item
                  onClick={() => setSelected(i)}
                  style={{
                    cursor: 'pointer',
                    paddingInline: 12,
                    background: i === selected ? 'var(--ak-bg-active, rgba(0,0,0,0.04))' : undefined,
                  }}
                  actions={[
                    <Button
                      key="del"
                      type="text"
                      size="small"
                      danger
                      icon={<DeleteOutlined />}
                      onClick={(e) => {
                        e.stopPropagation()
                        lc.removeLanguage(i)
                        if (selected >= lc.config.length - 1) setSelected(0)
                      }}
                    />,
                  ]}
                >
                  <span>
                    {item.name} <Tag>{item.code}</Tag>
                  </span>
                </List.Item>
              )}
            />
          )}
        </Flex>
      </Layout.Sider>

      <Layout.Content style={{ height: '100%', overflow: 'auto', padding: 16 }}>
        <Flex justify="space-between" align="center" style={{ marginBottom: 12 }}>
          <Typography.Title level={4} className="ak-display" style={{ margin: 0 }}>
            {t('languageConfig.title')}
          </Typography.Title>
          <Button
            type="primary"
            icon={<SaveOutlined />}
            loading={lc.saving}
            onClick={lc.save}
          >
            {t('common.save')}
          </Button>
        </Flex>
        <Typography.Paragraph type="secondary">{t('languageConfig.description')}</Typography.Paragraph>
        <Typography.Text type="secondary" style={{ display: 'block', marginBottom: 12 }}>
          {t('languageConfig.fontFolder.current')}: {lc.fontsDir}
          {lc.fontsDirIsWorkspace && <Tag style={{ marginLeft: 8 }}>{t('languageConfig.fontFolder.workspace')}</Tag>}
        </Typography.Text>

        {lc.loading ? (
          <Spin />
        ) : !entry ? (
          <Empty description={t('languageConfig.languageList.empty')} />
        ) : (
          <Tabs
            items={[
              {
                key: 'basic',
                label: t('languageConfig.sections.basic'),
                children: (
                  <Form layout="vertical" style={{ maxWidth: 360 }}>
                    <Form.Item label={t('languageConfig.fields.name')}>
                      <Input
                        value={entry.name}
                        onChange={(e) => lc.updateLanguage(selected, { name: e.target.value })}
                      />
                    </Form.Item>
                    <Form.Item label={t('languageConfig.fields.code')}>
                      <Input
                        value={entry.code}
                        onChange={(e) => lc.updateLanguage(selected, { code: e.target.value })}
                      />
                    </Form.Item>
                  </Form>
                ),
              },
              {
                key: 'fonts',
                label: t('languageConfig.sections.fonts'),
                children: (
                  <FontTable
                    entry={entry}
                    fonts={lc.fonts}
                    onChange={(fonts) => lc.updateLanguage(selected, { fonts })}
                  />
                ),
              },
              {
                key: 'texts',
                label: t('languageConfig.sections.texts'),
                children: (
                  <TextTable
                    entry={entry}
                    onChange={(texts) => lc.updateLanguage(selected, { texts })}
                  />
                ),
              },
            ]}
          />
        )}
      </Layout.Content>
    </Layout>
  )
}
