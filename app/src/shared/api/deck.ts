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

/** PNP 导出结果 */
export interface PnpExportResult {
  success: boolean
  mode?: string
  output_path?: string
  cards_exported?: number
  error?: string
  logs: string[]
}

/** 导出 PNP（单卡 PDF / 打印纸 PDF / 独立图片）；实时日志监听 'pnp-export-log' 事件 */
export const exportPnp = (
  cards: { filename: string }[],
  outputPath: string,
  mode: 'single_card' | 'print_sheet' | 'images',
  exportParams: Record<string, unknown>,
  paperSize?: 'A4' | 'A3' | 'Letter',
) => invoke<PnpExportResult>('export_pnp', { cards, outputPath, mode, paperSize, exportParams })
