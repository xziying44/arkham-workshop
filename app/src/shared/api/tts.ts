// TTS 脚本生成命令封装
import { invoke } from '@tauri-apps/api/core'

export interface TtsScripts {
  GMNotes: string
  LuaScript: string
}

/** 生成卡牌 TTS 脚本（GMNotes + LuaScript） */
export const generateTtsScripts = (cardData: Record<string, unknown>) =>
  invoke<TtsScripts>('generate_tts_scripts', { cardData })
