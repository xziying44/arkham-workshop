// PNP（Print-and-Play）导出命令封装：属于内容包功能
import { invoke } from '@tauri-apps/api/core'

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
