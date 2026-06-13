// ArkhamDB 导入命令封装
import { invoke } from '@tauri-apps/api/core'

export interface ArkhamDbImport {
  front: Record<string, unknown>
  back: Record<string, unknown> | null
}

/**
 * 将一张 ArkhamDB 卡牌 JSON 转换为 .card 数据（正面 + 可选背面）。
 * 后端不发起网络请求；cardData 由调用方提供（粘贴或前端自行抓取）。
 */
export const importArkhamDbCard = (
  cardData: Record<string, unknown>,
  encounterIndex?: Record<string, string>,
) =>
  invoke<ArkhamDbImport>('import_arkhamdb_card', { cardData, encounterIndex })
