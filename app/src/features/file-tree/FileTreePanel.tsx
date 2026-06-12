// 文件树面板：树渲染 + 右键菜单（新建/重命名/删除），对等旧 FileTreePanel.vue
import { useEffect, useState } from 'react'
import { Button, Dropdown, Flex, Input, Modal, Tree, Typography, App as AntApp } from 'antd'
import type { TreeDataNode } from 'antd'
import {
  FileOutlined,
  FolderOutlined,
  IdcardOutlined,
  ReloadOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import {
  createDirectory,
  createFile,
  deleteItem,
  getFileContent,
  getFileTree,
  renameItem,
} from '../../shared/api/workspace'
import type { FileNode } from '../../shared/api/types'
import { useWorkspaceStore } from '../../shared/store/workspace'

/** FileNode → antd TreeDataNode */
function toTreeData(node: FileNode): TreeDataNode {
  const isCard = !node.is_dir && node.name.endsWith('.card')
  return {
    key: node.path || '/',
    title: node.card_type ? `${node.name}（${node.card_type}）` : node.name,
    icon: node.is_dir ? <FolderOutlined /> : isCard ? <IdcardOutlined /> : <FileOutlined />,
    isLeaf: !node.is_dir,
    children: node.children?.map(toTreeData),
  }
}

type ModalKind = 'newFolder' | 'newCard' | 'rename' | null

export default function FileTreePanel() {
  const { t } = useTranslation()
  const { message, modal } = AntApp.useApp()
  const tree = useWorkspaceStore((s) => s.tree)
  const setTree = useWorkspaceStore((s) => s.setTree)
  const openCard = useWorkspaceStore((s) => s.openCard)

  const [modalKind, setModalKind] = useState<ModalKind>(null)
  const [modalTarget, setModalTarget] = useState('')
  const [nameInput, setNameInput] = useState('')

  const refresh = () => {
    getFileTree()
      .then(setTree)
      .catch((e) => message.error(String(e)))
  }

  useEffect(refresh, [])

  const onSelect = async (keys: React.Key[]) => {
    const path = String(keys[0] ?? '')
    if (!path.endsWith('.card')) return
    try {
      const text = await getFileContent(path)
      openCard(path, JSON.parse(text))
    } catch (e) {
      message.error(String(e))
    }
  }

  /** 右键目标 → 所属目录（文件取父目录） */
  const dirOf = (path: string, isLeaf: boolean) =>
    isLeaf ? path.split('/').slice(0, -1).join('/') : path === '/' ? '' : path

  const submitModal = async () => {
    try {
      if (modalKind === 'newFolder') await createDirectory(modalTarget, nameInput)
      if (modalKind === 'newCard')
        await createFile(
          modalTarget,
          nameInput.endsWith('.card') ? nameInput : `${nameInput}.card`,
          JSON.stringify({ type: '技能卡', name: nameInput }, null, 2),
        )
      if (modalKind === 'rename') await renameItem(modalTarget, nameInput)
      setModalKind(null)
      refresh()
    } catch (e) {
      message.error(String(e))
    }
  }

  const confirmDelete = (path: string) => {
    modal.confirm({
      title: t('workspaceMain.fileTree.contextMenu.delete'),
      content: path,
      okButtonProps: { danger: true },
      onOk: async () => {
        try {
          await deleteItem(path)
          refresh()
        } catch (e) {
          message.error(String(e))
        }
      },
    })
  }

  return (
    <Flex vertical style={{ height: '100%', padding: 8 }}>
      <Flex justify="space-between" align="center" style={{ marginBottom: 8 }}>
        <Typography.Text strong>{t('workspaceMain.fileTree.title')}</Typography.Text>
        <Button size="small" type="text" icon={<ReloadOutlined />} onClick={refresh} />
      </Flex>
      {tree && (
        <Tree
          showIcon
          treeData={toTreeData(tree).children ?? []}
          onSelect={onSelect}
          titleRender={(node) => (
            <Dropdown
              trigger={['contextMenu']}
              menu={{
                items: [
                  {
                    key: 'newFolder',
                    label: t('workspaceMain.fileTree.contextMenu.newFolder'),
                  },
                  { key: 'newCard', label: t('workspaceMain.fileTree.contextMenu.newCard') },
                  { key: 'rename', label: t('workspaceMain.fileTree.contextMenu.rename') },
                  {
                    key: 'delete',
                    label: t('workspaceMain.fileTree.contextMenu.delete'),
                    danger: true,
                  },
                ],
                onClick: ({ key, domEvent }) => {
                  domEvent.stopPropagation()
                  const path = String(node.key)
                  if (key === 'delete') return confirmDelete(path)
                  if (key === 'rename') {
                    setModalTarget(path)
                    setNameInput(path.split('/').pop() ?? '')
                  } else {
                    setModalTarget(dirOf(path, !!node.isLeaf))
                    setNameInput('')
                  }
                  setModalKind(key as ModalKind)
                },
              }}
            >
              <span>{node.title as React.ReactNode}</span>
            </Dropdown>
          )}
        />
      )}
      <Modal
        open={modalKind !== null}
        title={
          modalKind === 'rename'
            ? t('workspaceMain.fileTree.contextMenu.rename')
            : modalKind === 'newFolder'
              ? t('workspaceMain.fileTree.contextMenu.newFolder')
              : t('workspaceMain.fileTree.contextMenu.newCard')
        }
        onOk={submitModal}
        onCancel={() => setModalKind(null)}
      >
        <Input
          value={nameInput}
          onChange={(e) => setNameInput(e.target.value)}
          onPressEnter={submitModal}
          autoFocus
        />
      </Modal>
    </Flex>
  )
}
