// 工作区共享状态：文件树 / 当前文件 / 脏缓存 / 预览
import { create } from 'zustand'
import type { FileNode } from '../api/types'

export interface CardData {
  [key: string]: unknown
}

interface WorkspaceState {
  tree: FileNode | null
  /** 当前选中的 .card 相对路径 */
  currentPath: string | null
  /** 当前编辑中的卡 JSON（含未保存修改） */
  cardData: CardData | null
  dirty: boolean
  /** 预览图（dataURL） */
  previewImage: string | null
  previewBackImage: string | null
  previewError: string | null

  setTree: (tree: FileNode | null) => void
  openCard: (path: string, data: CardData) => void
  updateCard: (patch: Partial<CardData>) => void
  markSaved: () => void
  setPreview: (image: string | null, back: string | null, error: string | null) => void
  closeCard: () => void
}

export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  tree: null,
  currentPath: null,
  cardData: null,
  dirty: false,
  previewImage: null,
  previewBackImage: null,
  previewError: null,

  setTree: (tree) => set({ tree }),
  openCard: (path, data) =>
    set({
      currentPath: path,
      cardData: data,
      dirty: false,
      previewImage: null,
      previewBackImage: null,
      previewError: null,
    }),
  updateCard: (patch) =>
    set((s) => ({
      cardData: s.cardData ? { ...s.cardData, ...patch } : (patch as CardData),
      dirty: true,
    })),
  markSaved: () => set({ dirty: false }),
  setPreview: (image, back, error) =>
    set({ previewImage: image, previewBackImage: back, previewError: error }),
  closeCard: () =>
    set({
      currentPath: null,
      cardData: null,
      dirty: false,
      previewImage: null,
      previewBackImage: null,
      previewError: null,
    }),
}))
