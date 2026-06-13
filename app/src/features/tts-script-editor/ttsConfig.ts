// TTS 配置读写：tts_config 为卡牌根级字段，统一经此处不可变 helper 修改
import type { CardData } from '../../shared/store/workspace'

export interface PhaseButton {
  id: string
  label: string
  color: string
}

export interface EntryToken {
  type: string
  token: string
  count?: number
  countPerInvestigator?: number
}

export interface LocationCfg {
  icons: string[]
  connections: string[]
}

export interface SealCfg {
  enabled: boolean
  allTokens?: boolean
  tokens?: string[]
  max?: number
}

export interface SignatureEntry {
  path: string
  count: number
}

export interface InvestigatorCfg {
  willpowerIcons?: number
  intellectIcons?: number
  combatIcons?: number
  agilityIcons?: number
  extraToken?: string[]
}

export interface TtsConfig {
  version: 'v2'
  script_id?: string
  gameStart?: { startsInPlay?: boolean; startsInHand?: boolean }
  entryTokens?: EntryToken[]
  investigator?: InvestigatorCfg
  signatures?: SignatureEntry[]
  enablePhaseButtons?: boolean
  phaseButtonConfig?: { buttons: PhaseButton[] }
  location?: LocationCfg
  locationFront?: LocationCfg
  locationBack?: LocationCfg
  seal?: SealCfg
  upgrade?: { coordinates: number[][] }
  custom?: { bind: { path: string } }
  mini?: { bind: { path: string } }
}

/** 读卡牌根级 tts_config；缺省回默认 v2 配置，并强制 version=v2 */
export function getTtsConfig(card: CardData | null): TtsConfig {
  const raw = card?.tts_config
  if (raw && typeof raw === 'object') {
    return { ...(raw as TtsConfig), version: 'v2' }
  }
  return { version: 'v2' }
}

/** 浅合并补丁返回新配置；始终带 version=v2，不修改原对象 */
export function patchTtsConfig(config: TtsConfig, patch: Partial<TtsConfig>): TtsConfig {
  return { ...config, ...patch, version: 'v2' }
}

/** 8 位大写十六进制随机脚本 ID（无显式 script_id 时兜底） */
export function randomScriptId(): string {
  let s = ''
  for (let i = 0; i < 8; i += 1) {
    s += Math.floor(Math.random() * 16).toString(16)
  }
  return s.toUpperCase()
}
