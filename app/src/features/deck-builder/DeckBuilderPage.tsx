// 牌库制作主页：左侧牌库列表 + 右侧网格编辑器，含新建/删除对话框与图片/PDF 导出
import { useState } from 'react'
import {
  App as AntApp,
  Button,
  Empty,
  Flex,
  Form,
  Input,
  InputNumber,
  List,
  Modal,
  Popconfirm,
  Typography,
} from 'antd'
import {
  DeleteOutlined,
  ExportOutlined,
  FilePdfOutlined,
  PlusOutlined,
  ReloadOutlined,
  SaveOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import PanelHeader from '../../shared/ui/PanelHeader'
import { exportDeckImage, exportDeckPdf } from '../../shared/api/deck'
import { useDecks } from './useDecks'
import DeckGrid from './DeckGrid'
import type { DeckFile } from './types'

export default function DeckBuilderPage() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const { decks, cards, images, loading, reload, createDeck, deleteDeck, saveDeck } = useDecks()
  const [selectedPath, setSelectedPath] = useState<string | null>(null)
  const [draft, setDraft] = useState<DeckFile | null>(null)
  const [createOpen, setCreateOpen] = useState(false)
  const [form] = Form.useForm()
  const [busy, setBusy] = useState(false)

  // 选中牌库 = 列表项的本地可编辑副本
  const selected = decks.find((d) => d.path === selectedPath)
  const editing = draft ?? selected ?? null
  const dirty = !!draft

  const select = (deck: DeckFile) => {
    setSelectedPath(deck.path)
    setDraft(null)
  }

  const doCreate = async () => {
    const values = await form.validateFields()
    const deck = await createDeck(values.name.trim(), values.width, values.height)
    if (deck) {
      setCreateOpen(false)
      form.resetFields()
      select(deck)
    }
  }

  const doSave = async () => {
    if (!draft) return
    setBusy(true)
    try {
      await saveDeck(draft)
      setDraft(null)
    } catch (e) {
      message.error(String(e))
    } finally {
      setBusy(false)
    }
  }

  /** 导出前要求先保存（导出读盘文件） */
  const ensureSaved = (): boolean => {
    if (dirty) {
      message.warning(t('deckBuilder.messages.saveBeforeExport', '请先保存牌库再导出'))
      return false
    }
    return true
  }

  const doExportImage = async () => {
    if (!editing || !ensureSaved()) return
    setBusy(true)
    try {
      const saved = await exportDeckImage(editing.path.split('/').pop()!, 'PNG', 95)
      message.success(`${t('deckBuilder.messages.exportSuccess', '导出成功')}: ${saved.join(', ')}`)
    } catch (e) {
      message.error(`${t('deckBuilder.messages.exportFailed', '导出失败')}: ${e}`)
    } finally {
      setBusy(false)
    }
  }

  const doExportPdf = async () => {
    if (!editing || !ensureSaved()) return
    setBusy(true)
    try {
      const saved = await exportDeckPdf(editing.path.split('/').pop()!)
      message.success(`${t('deckBuilder.messages.exportSuccess', '导出成功')}: ${saved}`)
    } catch (e) {
      message.error(`${t('deckBuilder.messages.exportFailed', '导出失败')}: ${e}`)
    } finally {
      setBusy(false)
    }
  }

  return (
    <Flex style={{ height: '100%' }}>
      {/* 左侧牌库列表 */}
      <Flex vertical style={{ width: 260, borderRight: '1px solid var(--ak-border-subtle)' }}>
        <PanelHeader
          title={t('deckBuilder.panels.myDecks', '我的牌库')}
          extra={
            <Flex gap={4}>
              <Button size="small" type="text" icon={<ReloadOutlined />} loading={loading} onClick={reload} />
              <Button size="small" type="text" icon={<PlusOutlined />} onClick={() => setCreateOpen(true)} />
            </Flex>
          }
        />
        <div style={{ flex: 1, overflow: 'auto' }}>
          <List
            dataSource={decks}
            locale={{ emptyText: <Empty description={t('deckBuilder.deckList.empty', '暂无牌库')} /> }}
            renderItem={(deck) => (
              <List.Item
                onClick={() => select(deck)}
                style={{
                  padding: '10px 14px',
                  cursor: 'pointer',
                  background: deck.path === selectedPath ? 'var(--ak-surface-2)' : undefined,
                }}
                actions={[
                  <Popconfirm
                    key="del"
                    title={t('deckBuilder.deleteDialog.title', '删除确认')}
                    description={t('deckBuilder.deleteDialog.message', '此操作不可恢复，确定删除？').replace(
                      '{name}',
                      deck.name,
                    )}
                    okType="danger"
                    onConfirm={async () => {
                      await deleteDeck(deck)
                      if (deck.path === selectedPath) setSelectedPath(null)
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
                  title={<span style={{ fontSize: 13 }}>🎴 {deck.name}</span>}
                  description={
                    <span style={{ fontSize: 11 }}>
                      {deck.width}×{deck.height} {t('deckBuilder.deckList.grid', '网格')}
                      {deck.isSharedBack ? ` · ${t('deckBuilder.editor.sharedBack.tag', '共享背面')}` : ''}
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
                  {editing.name}
                  {dirty ? ' *' : ''}
                </Typography.Text>
              }
              extra={
                <Flex gap={8}>
                  <Button size="small" icon={<ExportOutlined />} onClick={doExportImage} disabled={busy}>
                    {t('deckBuilder.actions.exportImage', '导出图片')}
                  </Button>
                  <Button size="small" icon={<FilePdfOutlined />} onClick={doExportPdf} disabled={busy}>
                    {t('deckBuilder.actions.exportPDF', '导出PDF')}
                  </Button>
                  <Button
                    size="small"
                    type="primary"
                    icon={<SaveOutlined />}
                    loading={busy}
                    disabled={!dirty}
                    onClick={doSave}
                  >
                    {t('deckBuilder.actions.saveDeck', '保存')}
                  </Button>
                </Flex>
              }
            />
            <div style={{ flex: 1, minHeight: 0 }}>
              <DeckGrid deck={editing} cards={cards} images={images} onChange={setDraft} />
            </div>
          </>
        ) : (
          <Flex align="center" justify="center" style={{ height: '100%' }}>
            <Empty description={t('deckBuilder.noSelection.title', '请选择或创建一个牌库')} />
          </Flex>
        )}
      </Flex>

      {/* 新建牌库对话框 */}
      <Modal
        open={createOpen}
        title={t('deckBuilder.forms.newDeck.title', '新建牌库')}
        okText={t('deckBuilder.actions.create', '创建')}
        cancelText={t('deckBuilder.actions.cancel', '取消')}
        onOk={doCreate}
        onCancel={() => setCreateOpen(false)}
        destroyOnClose
      >
        <Form form={form} layout="vertical" initialValues={{ width: 5, height: 3 }} preserve={false}>
          <Form.Item
            name="name"
            label={t('deckBuilder.forms.newDeck.name', '牌库名称')}
            rules={[
              { required: true, message: t('deckBuilder.forms.validation.nameRequired', '请输入名称') },
              { max: 50, message: t('deckBuilder.forms.validation.nameLength', '名称过长') },
              {
                pattern: /^[^\\/:*?"<>|]+$/,
                message: t('deckBuilder.forms.validation.namePattern', '名称含非法字符'),
              },
            ]}
          >
            <Input placeholder={t('deckBuilder.forms.newDeck.namePlaceholder', '请输入牌库名称')} />
          </Form.Item>
          <Flex gap={12}>
            <Form.Item
              name="width"
              label={t('deckBuilder.forms.newDeck.width', '宽度 (1-10)')}
              rules={[{ required: true, type: 'number', min: 1, max: 10 }]}
              style={{ flex: 1 }}
            >
              <InputNumber min={1} max={10} style={{ width: '100%' }} />
            </Form.Item>
            <Form.Item
              name="height"
              label={t('deckBuilder.forms.newDeck.height', '高度 (1-7)')}
              rules={[{ required: true, type: 'number', min: 1, max: 7 }]}
              style={{ flex: 1 }}
            >
              <InputNumber min={1} max={7} style={{ width: '100%' }} />
            </Form.Item>
          </Flex>
        </Form>
      </Modal>
    </Flex>
  )
}
