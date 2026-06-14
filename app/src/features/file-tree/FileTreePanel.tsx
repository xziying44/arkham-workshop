// 文件树面板：树渲染 + 右键菜单（数据逻辑在 useFileTree）
// 性能：大工作区（数千张卡）下三处关键优化——
//   1) treeData 转换 useMemo 化，避免每次重渲染重建整棵树与图标 JSX
//   2) Tree 设 height 开启虚拟滚动，只渲染可视行（DOM 节点数与树规模解耦）
//   3) 整棵树共享一个右键菜单（onRightClick 记录目标），取代「每节点一个 Dropdown」
import { useEffect, useMemo, useRef, useState } from 'react'
import { Button, Dropdown, Flex, Tree, App as AntApp } from 'antd'
import type { TreeDataNode } from 'antd'
import {
  FileAddOutlined,
  FileOutlined,
  FolderAddOutlined,
  FolderOutlined,
  IdcardOutlined,
  ReloadOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { FileNode } from '../../shared/api/types'
import { cardTypeOptions } from '../../config/cardTypeConfigs'
import PanelHeader from '../../shared/ui/PanelHeader'
import NameModal, { type NameModalKind } from './NameModal'
import { useFileTree } from './useFileTree'

/** FileNode → antd TreeDataNode（图标随节点类型；卡型并入标题） */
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

/** 容器实时像素高度（喂给 Tree 的虚拟滚动；ResizeObserver 跟随面板拖拽变化） */
function useContainerHeight() {
  const ref = useRef<HTMLDivElement>(null)
  const [height, setHeight] = useState(0)
  useEffect(() => {
    const el = ref.current
    if (!el) return
    // 忽略 0 高度：移动端切走视图时容器 display:none，高度会瞬时塌成 0，
    // 保留上次有效值可让虚拟滚动 Tree 保持挂载（展开态不丢），切回即恢复
    const ro = new ResizeObserver(([e]) => {
      if (e.contentRect.height > 0) setHeight(e.contentRect.height)
    })
    ro.observe(el)
    if (el.clientHeight > 0) setHeight(el.clientHeight)
    return () => ro.disconnect()
  }, [])
  return { ref, height }
}

export default function FileTreePanel() {
  const { t } = useTranslation()
  const { modal } = AntApp.useApp()
  const { tree, refresh, selectCard, createFolder, createCard, rename, remove } = useFileTree()

  const [modalKind, setModalKind] = useState<NameModalKind | null>(null)
  const [modalTarget, setModalTarget] = useState('')
  const [modalInitial, setModalInitial] = useState('')
  // 最近一次右键命中的节点（供共享菜单定位操作目标）
  const [ctxNode, setCtxNode] = useState<{ path: string; isLeaf: boolean } | null>(null)
  const { ref: listRef, height: listHeight } = useContainerHeight()

  // 整棵树仅在数据变化时转换一次，避免每次重渲染重建数千节点
  const treeData = useMemo(() => (tree ? toTreeData(tree).children ?? [] : []), [tree])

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

  const submitModal = async (name: string, cardType?: string) => {
    let ok = false
    if (modalKind === 'newFolder') ok = await createFolder(modalTarget, name)
    else if (modalKind === 'newCard') ok = await createCard(modalTarget, name, cardType)
    else if (modalKind === 'rename') ok = await rename(modalTarget, name)
    if (ok) setModalKind(null)
  }

  const menuLabel = (k: string) => t(`workspaceMain.fileTree.contextMenu.${k}`)

  /** 工具栏新建：建在根目录（右键文件夹/卡牌仍可就地新建） */
  const openCreateAtRoot = (kind: NameModalKind) => {
    setModalTarget('')
    setModalInitial('')
    setModalKind(kind)
  }

  return (
    <Flex vertical style={{ height: '100%' }}>
      <PanelHeader
        title={t('workspaceMain.fileTree.title')}
        extra={
          <Flex gap={2}>
            <Button
              size="small"
              type="text"
              title={menuLabel('newFolder')}
              icon={<FolderAddOutlined />}
              onClick={() => openCreateAtRoot('newFolder')}
            />
            <Button
              size="small"
              type="text"
              title={menuLabel('newCard')}
              icon={<FileAddOutlined />}
              onClick={() => openCreateAtRoot('newCard')}
            />
            <Button size="small" type="text" icon={<ReloadOutlined />} onClick={refresh} />
          </Flex>
        }
      />
      {/* 单一共享右键菜单包裹整棵树：onRightClick 记录命中节点，菜单据此操作 */}
      <Dropdown
        trigger={['contextMenu']}
        menu={{
          items: [
            { key: 'newFolder', label: menuLabel('newFolder') },
            { key: 'newCard', label: menuLabel('newCard') },
            { key: 'rename', label: menuLabel('rename') },
            { key: 'delete', label: menuLabel('delete'), danger: true },
          ],
          onClick: ({ key }) => {
            // 新建：无命中节点（右键空白）时回落到根目录；重命名/删除需有目标节点
            if (key === 'newFolder' || key === 'newCard') {
              handleMenu(key, ctxNode?.path ?? '', ctxNode?.isLeaf ?? false)
            } else if (ctxNode) {
              handleMenu(key, ctxNode.path, ctxNode.isLeaf)
            }
          },
        }}
      >
        <div
          ref={listRef}
          style={{ flex: 1, overflow: 'hidden', padding: 8 }}
          // 右键空白区域（非树节点）→ 清空命中目标，使「新建」落到根目录
          onContextMenu={(e) => {
            if (!(e.target as HTMLElement).closest('.ant-tree-treenode')) setCtxNode(null)
          }}
        >
          {tree && listHeight > 0 && (
            <Tree
              showIcon
              height={listHeight - 16}
              treeData={treeData}
              onSelect={(keys) => selectCard(String(keys[0] ?? ''))}
              onRightClick={({ node }) =>
                setCtxNode({ path: String(node.key), isLeaf: !!node.isLeaf })
              }
            />
          )}
        </div>
      </Dropdown>
      <NameModal
        kind={modalKind}
        title={modalKind ? menuLabel(modalKind) : ''}
        initialValue={modalInitial}
        cardTypeOptions={cardTypeOptions}
        onSubmit={submitModal}
        onCancel={() => setModalKind(null)}
      />
    </Flex>
  )
}
