// 卡图命令封装
import { invoke } from '@tauri-apps/api/core'
import type { GenerateCardResult } from './types'

export const generateCard = (jsonData: Record<string, unknown>) =>
  invoke<GenerateCardResult>('generate_card', { jsonData })

export const saveCard = (
  jsonData: Record<string, unknown>,
  filename: string,
  parentPath: string,
  format: 'PNG' | 'JPG' = 'PNG',
  quality = 90,
) => invoke<string[]>('save_card', { jsonData, filename, parentPath, format, quality })
