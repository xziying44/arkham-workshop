// 配置命令封装（全局/工作区由后端按是否已打开工作区路由，对等旧 /api/config）
import { invoke } from '@tauri-apps/api/core'

export const getConfig = () => invoke<Record<string, unknown>>('get_config')

export const setConfig = (config: Record<string, unknown>) =>
  invoke<void>('set_config', { config })

/** 遭遇组列表（扫描工作区配置的遭遇组目录，对等旧 /api/encounter-groups） */
export const getEncounterGroups = () => invoke<string[]>('list_encounter_groups')
