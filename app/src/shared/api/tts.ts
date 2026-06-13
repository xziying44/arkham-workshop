// TTS 脚本生成命令封装
import { invoke } from '@tauri-apps/api/core'

export interface TtsScripts {
  GMNotes: string
  LuaScript: string
}

/** 生成卡牌 TTS 脚本（GMNotes + LuaScript） */
export const generateTtsScripts = (cardData: Record<string, unknown>) =>
  invoke<TtsScripts>('generate_tts_scripts', { cardData })

/** TTS 物品导出参数（图集定位 + 图片 URL，URL 由图床给出） */
export interface TtsObjectParams {
  card_id: number
  custom_deck_id: string
  face_url: string
  back_url: string
  num_width: number
  num_height: number
  unique_back?: boolean
}

/** 将单张卡组装为 Tabletop Simulator 卡牌对象 */
export const exportTtsObject = (
  cardData: Record<string, unknown>,
  params: TtsObjectParams,
  options?: { isImage?: boolean; imageName?: string },
) =>
  invoke<Record<string, unknown>>('export_tts_object', {
    cardData,
    params,
    isImage: options?.isImage ?? false,
    imageName: options?.imageName,
  })
