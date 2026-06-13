// 卡型 → TTS 可见配置段映射（对齐原项目 supportsSealConfig/isLightScriptOnly/hasAdvancedConfig）

export type SectionKey =
  | 'scriptId'
  | 'miniBind'
  | 'customBind'
  | 'entryTokens'
  | 'gameStart'
  | 'seal'
  | 'investigator'
  | 'location'
  | 'upgradeAuto'
  | 'basicNotice'
  | 'preview'

/**
 * 返回某卡型应显示的配置段（按渲染顺序）。
 * - 轻量（仅绑定+预览）：调查员小卡 / 定制卡
 * - 封印：排除 调查员 / 定制卡 / 调查员小卡（取原项目注释意图，避免小卡冒出封印段）
 * - 高级（含专属段）：调查员（investigator）/ 地点卡（location）
 * - basicNotice：仅「其他」类型（非调查员/支援/事件/地点/定制/小卡）
 */
export function visibleSections(cardType: string): SectionKey[] {
  const t = (cardType ?? '').trim()
  if (t === '调查员小卡') return ['scriptId', 'miniBind', 'preview']
  if (t === '定制卡') return ['scriptId', 'customBind', 'upgradeAuto', 'preview']
  if (t === '调查员') return ['scriptId', 'entryTokens', 'gameStart', 'investigator', 'preview']
  if (t === '支援卡' || t === '事件卡') return ['scriptId', 'entryTokens', 'gameStart', 'seal', 'preview']
  if (t === '地点卡') return ['scriptId', 'entryTokens', 'gameStart', 'location', 'seal', 'preview']
  return ['scriptId', 'entryTokens', 'gameStart', 'seal', 'basicNotice', 'preview']
}
