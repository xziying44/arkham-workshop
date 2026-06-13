// 内容包管理主页：左侧内容包列表 + 右侧标签页（信息/卡牌/遭遇组/编号），含新建/删除/保存
import { useState } from 'react'
import { App as AntApp, Button, Empty, Flex, Form, Input, List, Modal, Popconfirm, Tabs, Typography } from 'antd'
import { DeleteOutlined, PlusOutlined, ReloadOutlined, SaveOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import PanelHeader from '../../shared/ui/PanelHeader'
import { usePackages } from './usePackages'
import PackageMetaForm from './PackageMetaForm'
import PackageCards from './PackageCards'
import PackageEncounterSets from './PackageEncounterSets'
import NumberingPanel from './NumberingPanel'
import type { PackageFile } from './types'

export default function PackageEditorPage() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const { packages, cards, loading, reload, createPackage, deletePackage, savePackage } = usePackages()
  const [selectedPath, setSelectedPath] = useState<string | null>(null)
  const [draft, setDraft] = useState<PackageFile | null>(null)
  const [createOpen, setCreateOpen] = useState(false)
  const [form] = Form.useForm()
  const [busy, setBusy] = useState(false)

  const selected = packages.find((p) => p.path === selectedPath)
  const editing = draft ?? selected ?? null
  const dirty = !!draft

  const select = (pkg: PackageFile) => {
    setSelectedPath(pkg.path)
    setDraft(null)
  }

  const doCreate = async () => {
    const values = await form.validateFields()
    const pkg = await createPackage({
      name: values.name.trim(),
      author: values.author ?? '',
      description: values.description ?? '',
      language: values.language ?? 'zh',
    })
    if (pkg) {
      setCreateOpen(false)
      form.resetFields()
      select(pkg)
    }
  }

  const doSave = async () => {
    if (!draft) return
    setBusy(true)
    try {
      await savePackage(draft)
      setDraft(null)
    } catch (e) {
      message.error(String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Flex style={{ height: '100%' }}>
      {/* 左侧内容包列表 */}
      <Flex vertical style={{ width: 260, borderRight: '1px solid var(--ak-border-subtle)' }}>
        <PanelHeader
          title={t('contentPackage.panels.myPackages', '我的内容包')}
          extra={
            <Flex gap={4}>
              <Button size="small" type="text" icon={<ReloadOutlined />} loading={loading} onClick={reload} />
              <Button size="small" type="text" icon={<PlusOutlined />} onClick={() => setCreateOpen(true)} />
            </Flex>
          }
        />
        <div style={{ flex: 1, overflow: 'auto' }}>
          <List
            dataSource={packages}
            locale={{ emptyText: <Empty description={t('contentPackage.packageList.empty', '暂无内容包')} /> }}
            renderItem={(pkg) => (
              <List.Item
                onClick={() => select(pkg)}
                style={{
                  padding: '10px 14px',
                  cursor: 'pointer',
                  background: pkg.path === selectedPath ? 'var(--ak-surface-2)' : undefined,
                }}
                actions={[
                  <Popconfirm
                    key="del"
                    title={t('contentPackage.deleteDialog.title', '删除确认')}
                    description={t('contentPackage.deleteDialog.message', '确定删除？').replace('{name}', pkg.meta.name)}
                    okType="danger"
                    onConfirm={async () => {
                      await deletePackage(pkg)
                      if (pkg.path === selectedPath) setSelectedPath(null)
                    }}
                  >
                    <Button
                      size="small"
                      type="text"
                      danger
                      icon={<DeleteOutlined />}
                      onClick={(e) => e.stopPropagation()}
                    />
                  </Popconfirm>,
                ]}
              >
                <List.Item.Meta
                  title={<span style={{ fontSize: 13 }}>📦 {pkg.meta.name}</span>}
                  description={
                    <span style={{ fontSize: 11 }}>
                      {pkg.cards?.length ?? 0} {t('deckBuilder.deckList.grid', '卡')} ·{' '}
                      {pkg.meta.author || t('contentPackage.common.unknownAuthor', '未知作者')}
                    </span>
                  }
                />
              </List.Item>
            )}
          />
        </div>
      </Flex>

      {/* 右侧编辑区 */}
      <Flex vertical style={{ flex: 1, minWidth: 0 }}>
        {editing ? (
          <>
            <PanelHeader
              title={
                <Typography.Text style={{ fontSize: 13 }}>
                  {editing.meta.name}
                  {dirty ? ' *' : ''}
                </Typography.Text>
              }
              extra={
                <Button
                  size="small"
                  type="primary"
                  icon={<SaveOutlined />}
                  loading={busy}
                  disabled={!dirty}
                  onClick={doSave}
                >
                  {t('contentPackage.actions.save', '保存')}
                </Button>
              }
            />
            <div style={{ flex: 1, minHeight: 0, padding: 16, overflow: 'hidden' }}>
              <Tabs
                style={{ height: '100%' }}
                items={[
                  {
                    key: 'info',
                    label: t('contentPackage.editor.tabs.info', '基础信息'),
                    children: <PackageMetaForm pkg={editing} onChange={setDraft} />,
                  },
                  {
                    key: 'cards',
                    label: t('contentPackage.editor.tabs.cards', '卡牌管理'),
                    children: <PackageCards pkg={editing} cards={cards} onChange={setDraft} />,
                  },
                  {
                    key: 'encounters',
                    label: t('contentPackage.editor.tabs.encounters', '遭遇组'),
                    children: <PackageEncounterSets pkg={editing} onChange={setDraft} />,
                  },
                  {
                    key: 'numbering',
                    label: t('contentPackage.editor.tabs.numbering', '自动编号'),
                    children: <NumberingPanel pkg={editing} onApplied={reload} />,
                  },
                ]}
              />
            </div>
          </>
        ) : (
          <Flex align="center" justify="center" style={{ height: '100%' }}>
            <Empty description={t('contentPackage.noSelection.title', '请选择或创建一个内容包')} />
          </Flex>
        )}
      </Flex>

      {/* 新建内容包对话框 */}
      <Modal
        open={createOpen}
        title={t('contentPackage.forms.newPackage.title', '新建内容包')}
        okText={t('contentPackage.actions.create', '创建')}
        cancelText={t('contentPackage.actions.cancel', '取消')}
        onOk={doCreate}
        onCancel={() => setCreateOpen(false)}
        destroyOnClose
      >
        <Form form={form} layout="vertical" initialValues={{ language: 'zh' }} preserve={false}>
          <Form.Item
            name="name"
            label={t('contentPackage.forms.newPackage.name', '名称')}
            rules={[
              { required: true, message: t('contentPackage.forms.validation.nameRequired', '请输入名称') },
              { max: 100, message: t('contentPackage.forms.validation.nameLength', '名称过长') },
              { pattern: /^[^\\/:*?"<>|]+$/, message: t('contentPackage.forms.validation.namePattern', '名称含非法字符') },
            ]}
          >
            <Input placeholder={t('contentPackage.forms.newPackage.namePlaceholder', '请输入内容包名称')} />
          </Form.Item>
          <Form.Item name="author" label={t('contentPackage.forms.newPackage.author', '作者')}>
            <Input placeholder={t('contentPackage.forms.newPackage.authorPlaceholder', '请输入作者名称')} />
          </Form.Item>
          <Form.Item name="description" label={t('contentPackage.forms.newPackage.description', '描述')}>
            <Input.TextArea autoSize={{ minRows: 2, maxRows: 4 }} />
          </Form.Item>
        </Form>
      </Modal>
    </Flex>
  )
}
