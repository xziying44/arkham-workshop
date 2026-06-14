// 工作区共享状态：文件树 / 当前文件 / 脏缓存 / 预览
import { create } from 'zustand'
import type { FileNode } from '../api/types'

export interface CardData {
  [key: string]: unknown
}

export type CardSide = 'front' | 'back'

interface WorkspaceState {
  tree: FileNode | null
  /** 当前选中的 .card 相对路径 */
  currentPath: string | null
  /** 当前编辑中的卡 JSON（含未保存修改） */
  cardData: CardData | null
  /** 双面卡（version 2.0）当前编辑面：front=顶层字段，back=back 字段 */
  currentSide: CardSide
  dirty: boolean
  /** 预览图（dataURL） */
  previewImage: string | null
  previewBackImage: string | null
  previewError: string | null
  /** 升级卡复选框坐标（generate_card 返回的 box_position，卡图像素坐标） */
  previewBoxPosition: number[][]

  setTree: (tree: FileNode | null) => void
  openCard: (path: string, data: CardData) => void
  updateCard: (patch: Partial<CardData>) => void
  setSide: (side: CardSide) => void
  /** 按当前编辑面写单个字段（对等旧 CardSideEditor 的面区分写入与语言继承） */
  updateSideField: (key: string, value: unknown) => void
  markSaved: () => void
  setPreview: (
    image: string | null,
    back: string | null,
    error: string | null,
    boxPosition?: number[][],
  ) => void
  closeCard: () => void
  /** 切换/打开工作区：清空上一项目的全部残留（树/选中卡/编辑面/脏标记/预览），回到全新状态 */
  resetWorkspace: () => void
}

export const useWorkspaceStore = create<WorkspaceState>((set) => ({
  tree: null,
  currentPath: null,
  cardData: null,
  currentSide: 'front',
  dirty: false,
  previewImage: null,
  previewBackImage: null,
  previewError: null,
  previewBoxPosition: [],

  setTree: (tree) => set({ tree }),
  openCard: (path, data) =>
    set({
      currentPath: path,
      cardData: data,
      currentSide: 'front',
      dirty: false,
      previewImage: null,
      previewBackImage: null,
      previewError: null,
      previewBoxPosition: [],
    }),
  updateCard: (patch) =>
    set((s) => ({
      cardData: s.cardData ? { ...s.cardData, ...patch } : (patch as CardData),
      dirty: true,
    })),
  setSide: (side) => set({ currentSide: side }),
  updateSideField: (key, value) =>
    set((s) => {
      if (!s.cardData) return {}
      if (s.currentSide === 'back') {
        const back = { ...((s.cardData.back as CardData) ?? {}), [key]: value }
        return { cardData: { ...s.cardData, back }, dirty: true }
      }
      const next: CardData = { ...s.cardData, [key]: value }
      // 正面改语言时，背面语言为空则跟随正面（对等旧 currentLanguage setter）
      if (key === 'language' && next.version === '2.0') {
        const back = (next.back as CardData) ?? {}
        if (!back.language) next.back = { ...back, language: value }
      }
      return { cardData: next, dirty: true }
    }),
  markSaved: () => set({ dirty: false }),
  setPreview: (image, back, error, boxPosition) =>
    set({
      previewImage: image,
      previewBackImage: back,
      previewError: error,
      previewBoxPosition: boxPosition ?? [],
    }),
  closeCard: () =>
    set({
      currentPath: null,
      cardData: null,
      dirty: false,
      previewImage: null,
      previewBackImage: null,
      previewError: null,
      previewBoxPosition: [],
    }),
  resetWorkspace: () =>
    set({
      tree: null,
      currentPath: null,
      cardData: null,
      currentSide: 'front',
      dirty: false,
      previewImage: null,
      previewBackImage: null,
      previewError: null,
      previewBoxPosition: [],
    }),
}))
