// 牌组导出命令封装
import { invoke } from '@tauri-apps/api/core'

/** 导出牌库拼图到 DeckBuilder/ 目录，返回保存的相对路径列表 */
export const exportDeckImage = (
  deckName: string,
  exportFormat: 'PNG' | 'JPG' = 'PNG',
  quality = 95,
) => invoke<string[]>('export_deck_image', { deckName, exportFormat, quality })

/** 导出牌库 PDF（底图 + 矢量文字）到 DeckBuilder/ 目录，返回保存的相对路径 */
export const exportDeckPdf = (deckName: string) =>
  invoke<string>('export_deck_pdf', { deckName })
