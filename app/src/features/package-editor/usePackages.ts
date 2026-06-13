// 内容包列表加载/增删改：扫描 ContentPackage/ 下 .pack 文件
import { useCallback, useEffect, useState } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import {
  createDirectory,
  createFile,
  deleteItem,
  getFileContent,
  getFileTree,
  saveFileContent,
} from '../../shared/api/workspace'
import type { FileNode } from '../../shared/api/types'
import { collectCards, type ContentFile } from '../deck-builder/types'
import {
  defaultMeta,
  parsePackage,
  serializePackage,
  type ContentPackage,
  type PackageFile,
  type PackageMeta,
} from './types'

const PKG_DIR = 'ContentPackage'

function findDir(node: FileNode, name: string): FileNode | null {
  if (node.name === name && node.is_dir) return node
  for (const child of node.children ?? []) {
    const found = findDir(child, name)
    if (found) return found
  }
  return null
}

export interface UsePackages {
  packages: PackageFile[]
  cards: ContentFile[]
  loading: boolean
  reload: () => Promise<void>
  createPackage: (meta: Partial<PackageMeta>) => Promise<PackageFile | null>
  deletePackage: (pkg: PackageFile) => Promise<void>
  savePackage: (pkg: PackageFile) => Promise<void>
}

/** 生成简单唯一 code（时间戳 + 随机，对等旧 UUID 用途：内容包/遭遇组标识） */
function genCode(): string {
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`
}

export function usePackages(): UsePackages {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [packages, setPackages] = useState<PackageFile[]>([])
  const [cards, setCards] = useState<ContentFile[]>([])
  const [loading, setLoading] = useState(false)

  const reload = useCallback(async () => {
    setLoading(true)
    try {
      await createDirectory('', PKG_DIR).catch(() => {})
      const tree = await getFileTree()
      const dir = findDir(tree, PKG_DIR)
      const loaded: PackageFile[] = []
      for (const file of dir?.children ?? []) {
        if (!file.name.endsWith('.pack')) continue
        try {
          loaded.push(parsePackage(await getFileContent(file.path), file.path))
        } catch (e) {
          console.error('加载内容包失败:', file.path, e)
        }
      }
      setPackages(loaded)
      setCards(collectCards(tree))
    } catch (e) {
      console.error('加载内容包列表失败:', e)
      message.error(t('contentPackage.messages.loadFailed', '加载内容包失败'))
    } finally {
      setLoading(false)
    }
  }, [message, t])

  useEffect(() => {
    void reload()
  }, [reload])

  const createPackage = useCallback(
    async (meta: Partial<PackageMeta>): Promise<PackageFile | null> => {
      try {
        await createDirectory('', PKG_DIR).catch(() => {})
        const fullMeta: PackageMeta = { ...defaultMeta(), ...meta, code: genCode() }
        const data: ContentPackage = { meta: fullMeta, banner_base64: '', cards: [], encounter_sets: [] }
        const path = `${PKG_DIR}/${fullMeta.name}.pack`
        await createFile(PKG_DIR, `${fullMeta.name}.pack`, JSON.stringify(data, null, 2))
        const pkg: PackageFile = { ...data, path }
        setPackages((list) => [...list, pkg])
        message.success(t('contentPackage.messages.createSuccess', '创建成功'))
        return pkg
      } catch (e) {
        console.error('创建内容包失败:', e)
        message.error(t('contentPackage.messages.createFailed', '创建失败'))
        return null
      }
    },
    [message, t],
  )

  const deletePackage = useCallback(
    async (pkg: PackageFile) => {
      await deleteItem(pkg.path)
      setPackages((list) => list.filter((p) => p.path !== pkg.path))
      message.success(t('contentPackage.messages.deleteSuccess', '删除成功'))
    },
    [message, t],
  )

  const savePackage = useCallback(
    async (pkg: PackageFile) => {
      await saveFileContent(pkg.path, serializePackage(pkg))
      setPackages((list) => list.map((p) => (p.path === pkg.path ? pkg : p)))
      message.success(t('contentPackage.messages.saveSuccess', '保存成功'))
    },
    [message, t],
  )

  return { packages, cards, loading, reload, createPackage, deletePackage, savePackage }
}

export { genCode }
