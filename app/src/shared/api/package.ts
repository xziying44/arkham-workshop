// 内容包命令封装
import { invoke } from '@tauri-apps/api/core'

export interface NumberingPlanResult {
  numbering_plan: Record<string, unknown>[]
  logs: string[]
}

export interface ApplyNumberingResult {
  updated_count: number
  logs: string[]
}

/** 生成卡牌编号方案（读内容包收录卡 + 遭遇组集） */
export const generateNumberingPlan = (
  packagePath: string,
  noEncounterPosition: 'before' | 'after',
  startNumber: number,
  footerCopyright = '',
  footerIconPath = '',
) =>
  invoke<NumberingPlanResult>('generate_card_numbering_plan', {
    packagePath,
    noEncounterPosition,
    startNumber,
    footerCopyright,
    footerIconPath,
  })

/** 应用编号方案写回卡文件 */
export const applyCardNumbering = (numberingPlan: Record<string, unknown>[]) =>
  invoke<ApplyNumberingResult>('apply_card_numbering', { numberingPlan })
