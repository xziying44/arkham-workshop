// 文件树数据与操作逻辑
import { useCallback, useEffect } from 'react'
import { App as AntApp } from 'antd'
import {
  createDirectory,
  createFile,
  deleteItem,
  getFileContent,
  getFileTree,
  renameItem,
} from '../../shared/api/workspace'
import { useWorkspaceStore } from '../../shared/store/workspace'

export function useFileTree() {
  const { message } = AntApp.useApp()
  const tree = useWorkspaceStore((s) => s.tree)
  const setTree = useWorkspaceStore((s) => s.setTree)
  const openCard = useWorkspaceStore((s) => s.openCard)

  const refresh = useCallback(() => {
    getFileTree()
      .then(setTree)
      .catch((e) => message.error(String(e)))
  }, [setTree, message])

  useEffect(refresh, [refresh])

  /** 选中 .card → 读文件入 store */
  const selectCard = async (path: string) => {
    if (!path.endsWith('.card')) return
    try {
      const text = await getFileContent(path)
      openCard(path, JSON.parse(text))
    } catch (e) {
      message.error(String(e))
    }
  }

  /** 增删改统一包装：成功后刷新树，失败弹中文错误 */
  const run = async (op: () => Promise<void>) => {
    try {
      await op()
      refresh()
      return true
    } catch (e) {
      message.error(String(e))
      return false
    }
  }

  return {
    tree,
    refresh,
    selectCard,
    createFolder: (parent: string, name: string) => run(() => createDirectory(parent, name)),
    createCard: (parent: string, name: string, cardType = '技能卡') =>
      run(() =>
        createFile(
          parent,
          name.endsWith('.card') ? name : `${name}.card`,
          JSON.stringify({ type: cardType, name, art_version: '2.0' }, null, 2),
        ),
      ),
    rename: (path: string, newName: string) => run(() => renameItem(path, newName)),
    remove: (path: string) => run(() => deleteItem(path)),
  }
}
