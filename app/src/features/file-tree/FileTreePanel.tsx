// 文件树面板：树渲染 + 右键菜单（数据逻辑在 useFileTree）
import { useState } from 'react'
import { Button, Dropdown, Flex, Tree, App as AntApp } from 'antd'
import type { TreeDataNode } from 'antd'
import {
  FileOutlined,
  FolderOutlined,
  IdcardOutlined,
  ReloadOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { FileNode } from '../../shared/api/types'
import PanelHeader from '../../shared/ui/PanelHeader'
import NameModal, { type NameModalKind } from './NameModal'
import { useFileTree } from './useFileTree'

/** FileNode → antd TreeDataNode */
function toTreeData(node: FileNode): TreeDataNode {
  const isCard = !node.is_dir && node.name.endsWith('.card')
  return {
    key: node.path || '/',
    title: node.card_type ? `${node.name}（${node.card_type}）` : node.name,
    icon: node.is_dir ? (
      <FolderOutlined />
    ) : isCard ? (
      <IdcardOutlined style={{ color: 'var(--ak-accent)' }} />
    ) : (
      <FileOutlined />
    ),
    isLeaf: !node.is_dir,
    children: node.children?.map(toTreeData),
  }
}

export default function FileTreePanel() {
  const { t } = useTranslation()
  const { modal } = AntApp.useApp()
  const { tree, refresh, selectCard, createFolder, createCard, rename, remove } = useFileTree()

  const [modalKind, setModalKind] = useState<NameModalKind | null>(null)
  const [modalTarget, setModalTarget] = useState('')
  const [modalInitial, setModalInitial] = useState('')

  /** 右键目标 → 所属目录（文件取父目录） */
  const dirOf = (path: string, isLeaf: boolean) =>
    isLeaf ? path.split('/').slice(0, -1).join('/') : path === '/' ? '' : path

  const handleMenu = (key: string, path: string, isLeaf: boolean) => {
    if (key === 'delete') {
      modal.confirm({
        title: t('workspaceMain.fileTree.contextMenu.delete'),
        content: path,
        okButtonProps: { danger: true },
        onOk: () => remove(path),
      })
      return
    }
    if (key === 'rename') {
      setModalTarget(path)
      setModalInitial(path.split('/').pop() ?? '')
    } else {
      setModalTarget(dirOf(path, isLeaf))
      setModalInitial('')
    }
    setModalKind(key as NameModalKind)
  }

  const submitModal = async (name: string) => {
    const ops = { newFolder: createFolder, newCard: createCard, rename } as const
    if (modalKind && (await ops[modalKind](modalTarget, name))) setModalKind(null)
  }

  const menuLabel = (k: string) => t(`workspaceMain.fileTree.contextMenu.${k}`)

  return (
    <Flex vertical style={{ height: '100%' }}>
      <PanelHeader
        title={t('workspaceMain.fileTree.title')}
        extra={<Button size="small" type="text" icon={<ReloadOutlined />} onClick={refresh} />}
      />
      <div style={{ flex: 1, overflow: 'auto', padding: 8 }}>
        {tree && (
          <Tree
            showIcon
            treeData={toTreeData(tree).children ?? []}
            onSelect={(keys) => selectCard(String(keys[0] ?? ''))}
            titleRender={(node) => (
              <Dropdown
                trigger={['contextMenu']}
                menu={{
                  items: [
                    { key: 'newFolder', label: menuLabel('newFolder') },
                    { key: 'newCard', label: menuLabel('newCard') },
                    { key: 'rename', label: menuLabel('rename') },
                    { key: 'delete', label: menuLabel('delete'), danger: true },
                  ],
                  onClick: ({ key, domEvent }) => {
                    domEvent.stopPropagation()
                    handleMenu(key, String(node.key), !!node.isLeaf)
                  },
                }}
              >
                <span>{node.title as React.ReactNode}</span>
              </Dropdown>
            )}
          />
        )}
      </div>
      <NameModal
        kind={modalKind}
        title={modalKind ? menuLabel(modalKind) : ''}
        initialValue={modalInitial}
        onSubmit={submitModal}
        onCancel={() => setModalKind(null)}
      />
    </Flex>
  )
}
