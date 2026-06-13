# 阶段三-A：TTS 脚本编辑器 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为所有卡型提供编辑 `tts_config` 的 UI，作为 `GroupedFieldTabs` 的新「📢 TTS脚本」Tab，配合已就绪的 Rust 后端生成 GMNotes/LuaScript。

**Architecture:** 新建独立 feature 模块 `app/src/features/tts-script-editor/`：纯逻辑层（`ttsConfig`/`ttsSections`/`ttsOptions`，vitest 单测）+ 按卡型条件渲染的段子组件 + 自给自足的装配组件 `TtsScriptTab`（直接读 zustand store，经 `updateCard({tts_config})` 根级写入）。复用 `BindCardField`（上移至 shared）、`previewBoxPosition`、`shared/api/tts.ts`、`ttsScriptEditor.ts` i18n。

**Tech Stack:** React 19 + TypeScript + Ant Design 6 + Zustand + i18next + Vitest（node env，仅测纯逻辑）。

**门禁（每个含验证的任务都要满足）：** `pnpm build`（tsc -b + vite）+ `pnpm lint:size`（≤300 行/文件）+ `pnpm test` 全绿；触改文件无新增 eslint 错误；`git diff --name-only master...HEAD` 不含 `.rs`/`src-tauri/`/`crates/`/字体。所有命令在 `app/` 目录下执行。

**关键约定：**
- 所有注释/文案用简体中文；标识符英文。
- `tts_config` 是卡牌**根级**字段；写入用 `updateCard({ tts_config })`，**不**用 `updateSideField`。
- 卡型值为中文串（调查员/支援卡/事件卡/地点卡/定制卡/调查员小卡…），存于 `cardData.type`（双面卡背面在 `cardData.back.type`）。
- 段子组件统一签名 `({ value, onChange, ... })`：`value` 是该段切片，`onChange` 回传新切片；由 `TtsScriptTab` 包成 `patchTtsConfig` patch。
- 禁 `any`；事件回调 `onXxx`，处理器 `handleXxx`。

---

## Task 1: 上移 BindCardField 到 shared/ui

`BindCardField` 当前位于 `card-form/controls/`，新模块 `tts-script-editor` 要复用它（features 间不互相 import 红线）。它无 card-form 私有依赖，且**当前无任何消费者**（grep 确认），可安全上移。

**Files:**
- Create: `app/src/shared/ui/BindCardField.tsx`
- Delete: `app/src/features/card-form/controls/BindCardField.tsx`

- [ ] **Step 1: 确认无消费者**

Run: `cd app && grep -rn "controls/BindCardField\|from './BindCardField'\|from '../controls/BindCardField'" src`
Expected: 无输出（无任何 import 引用）。若有输出，记录这些文件，在 Step 3 一并改其 import 路径。

- [ ] **Step 2: 创建 shared/ui/BindCardField.tsx**

新文件内容与原文件完全一致，仅把相对 import 改为 shared 内部相对路径（少两层 `../`）：

```tsx
// 绑定卡牌字段：从工作区文件树选取单张 .card（对等旧 BindCardField + CardFileBrowser 简化为 TreeSelect）
import { Button, Space, TreeSelect, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { FileNode } from '../api/types'
import { useWorkspaceStore } from '../store/workspace'

interface Props {
  path: string
  label?: string
  /** 未绑定时的占位文案（由调用方按场景传入，对等旧组件 noneText） */
  placeholder?: string
  clearText?: string
  onChange: (path: string) => void
}

interface TreeOption {
  title: string
  value: string
  selectable: boolean
  children?: TreeOption[]
}

/** 文件树 → TreeSelect 选项：目录可展开不可选，.card 可选，其余文件剔除 */
function toOptions(node: FileNode): TreeOption | null {
  if (node.is_dir) {
    const children = (node.children ?? [])
      .map(toOptions)
      .filter((c): c is TreeOption => c !== null)
    if (children.length === 0) return null
    return { title: node.name, value: node.path, selectable: false, children }
  }
  if (!node.name.endsWith('.card')) return null
  return { title: node.name, value: node.path, selectable: true }
}

export default function BindCardField({ path, label, placeholder, clearText, onChange }: Props) {
  const { t } = useTranslation()
  const tree = useWorkspaceStore((s) => s.tree)
  const root = tree ? toOptions(tree) : null
  // 根节点本身不作为选项，直接展开其子级
  const options = root?.children ?? []

  return (
    <Space direction="vertical" size={4} style={{ width: '100%' }}>
      {label && (
        <Typography.Text type="secondary" style={{ fontSize: 12 }}>
          {label}
        </Typography.Text>
      )}
      <Space.Compact style={{ width: '100%' }}>
        <TreeSelect
          value={path || undefined}
          treeData={options}
          placeholder={placeholder ?? t('common.none', '无')}
          showSearch
          treeNodeFilterProp="title"
          style={{ flex: 1 }}
          onChange={(v) => onChange(v ?? '')}
        />
        {path && (
          <Button danger onClick={() => onChange('')}>
            {clearText ?? t('common.clear', '清除')}
          </Button>
        )}
      </Space.Compact>
    </Space>
  )
}
```

- [ ] **Step 3: 删除原文件并修正任何残留 import**

```bash
cd app && rm src/features/card-form/controls/BindCardField.tsx
```
若 Step 1 发现了消费者，把它们的 import 改为 `from '../../../shared/ui/BindCardField'`（按各文件层级调整 `../` 数量）。

- [ ] **Step 4: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 均通过，无 TS 报错。

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "上移 BindCardField 至 shared/ui 以便跨 feature 复用"
```

---

## Task 2: ttsConfig.ts 纯逻辑 + 单测

**Files:**
- Create: `app/src/features/tts-script-editor/ttsConfig.ts`
- Test: `app/src/features/tts-script-editor/ttsConfig.test.ts`

- [ ] **Step 1: 写失败测试**

`app/src/features/tts-script-editor/ttsConfig.test.ts`：

```ts
import { describe, it, expect } from 'vitest'
import { getTtsConfig, patchTtsConfig, randomScriptId } from './ttsConfig'

describe('getTtsConfig', () => {
  it('无 tts_config 时回默认 v2 配置', () => {
    expect(getTtsConfig(null)).toEqual({ version: 'v2' })
    expect(getTtsConfig({})).toEqual({ version: 'v2' })
  })

  it('读取已有配置并强制 version=v2', () => {
    const card = { tts_config: { version: 'v1', script_id: 'ABCD' } }
    expect(getTtsConfig(card)).toEqual({ version: 'v2', script_id: 'ABCD' })
  })
})

describe('patchTtsConfig', () => {
  it('浅合并并始终带 version=v2', () => {
    const cfg = { version: 'v2' as const, script_id: 'X' }
    const next = patchTtsConfig(cfg, { gameStart: { startsInPlay: true } })
    expect(next).toEqual({ version: 'v2', script_id: 'X', gameStart: { startsInPlay: true } })
  })

  it('不可变：不修改原对象', () => {
    const cfg = { version: 'v2' as const, script_id: 'X' }
    patchTtsConfig(cfg, { script_id: 'Y' })
    expect(cfg.script_id).toBe('X')
  })
})

describe('randomScriptId', () => {
  it('返回 8 位大写十六进制', () => {
    expect(randomScriptId()).toMatch(/^[0-9A-F]{8}$/)
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cd app && pnpm test`
Expected: FAIL —— 找不到模块 `./ttsConfig`。

- [ ] **Step 3: 实现 ttsConfig.ts**

```ts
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
```

- [ ] **Step 4: 跑测试确认通过**

Run: `cd app && pnpm test`
Expected: PASS（ttsConfig 相关全绿）。

- [ ] **Step 5: Commit**

```bash
git add app/src/features/tts-script-editor/ttsConfig.ts app/src/features/tts-script-editor/ttsConfig.test.ts
git commit -m "新增 tts-script-editor：tts_config 读写纯逻辑 + 单测"
```

---

## Task 3: ttsSections.ts 卡型→段映射 + 单测

**Files:**
- Create: `app/src/features/tts-script-editor/ttsSections.ts`
- Test: `app/src/features/tts-script-editor/ttsSections.test.ts`

- [ ] **Step 1: 写失败测试**

```ts
import { describe, it, expect } from 'vitest'
import { visibleSections } from './ttsSections'

describe('visibleSections', () => {
  it('调查员：含 investigator，不含 seal', () => {
    expect(visibleSections('调查员')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'investigator', 'preview',
    ])
  })

  it('支援卡/事件卡：含 seal，不含 basicNotice', () => {
    const want = ['scriptId', 'entryTokens', 'gameStart', 'seal', 'preview']
    expect(visibleSections('支援卡')).toEqual(want)
    expect(visibleSections('事件卡')).toEqual(want)
  })

  it('地点卡：含 location 与 seal', () => {
    expect(visibleSections('地点卡')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'location', 'seal', 'preview',
    ])
  })

  it('定制卡：仅绑定 + 升级坐标 + 预览，无 seal/entryTokens', () => {
    expect(visibleSections('定制卡')).toEqual(['scriptId', 'customBind', 'upgradeAuto', 'preview'])
  })

  it('调查员小卡：仅绑定 + 预览', () => {
    expect(visibleSections('调查员小卡')).toEqual(['scriptId', 'miniBind', 'preview'])
  })

  it('其他类型：含 basicNotice 与 seal', () => {
    expect(visibleSections('技能卡')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'seal', 'basicNotice', 'preview',
    ])
    expect(visibleSections('玩家卡背')).toEqual([
      'scriptId', 'entryTokens', 'gameStart', 'seal', 'basicNotice', 'preview',
    ])
  })

  it('seal 排除调查员/定制卡/调查员小卡', () => {
    for (const tp of ['调查员', '定制卡', '调查员小卡']) {
      expect(visibleSections(tp)).not.toContain('seal')
    }
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cd app && pnpm test`
Expected: FAIL —— 找不到模块 `./ttsSections`。

- [ ] **Step 3: 实现 ttsSections.ts**

```ts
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
```

- [ ] **Step 4: 跑测试确认通过**

Run: `cd app && pnpm test`
Expected: PASS。

- [ ] **Step 5: Commit**

```bash
git add app/src/features/tts-script-editor/ttsSections.ts app/src/features/tts-script-editor/ttsSections.test.ts
git commit -m "新增 ttsSections：卡型→TTS 可见段映射 + 单测"
```

---

## Task 4: ttsOptions.ts 选项常量 + 单测

**Files:**
- Create: `app/src/features/tts-script-editor/ttsOptions.ts`
- Test: `app/src/features/tts-script-editor/ttsOptions.test.ts`

- [ ] **Step 1: 写失败测试**

```ts
import { describe, it, expect } from 'vitest'
import {
  defaultPhaseButtons,
  chaosTokens,
  tokenTypeOptions,
  resourceTypeOptions,
  locationIconOptions,
} from './ttsOptions'

describe('ttsOptions', () => {
  it('defaultPhaseButtons 与后端 lua.rs 默认四阶段逐字一致', () => {
    expect(defaultPhaseButtons).toEqual([
      { id: 'Mythos', label: 'u', color: '#ffffff' },
      { id: 'Investigation', label: 'u', color: '#ff7800' },
      { id: 'Enemy', label: 'u', color: '#e011ff' },
      { id: 'Upkeep', label: 'u', color: '#ffe400' },
    ])
  })

  it('chaosTokens 含 19 个标记且包含 Frost', () => {
    expect(chaosTokens).toHaveLength(19)
    expect(chaosTokens).toContain('Frost')
    expect(chaosTokens[0]).toBe('Elder Sign')
  })

  it('tokenTypeOptions 值与后端一致（小写）', () => {
    expect(tokenTypeOptions.map((o) => o.value)).toEqual([
      'resource', 'damage', 'horror', 'doom', 'clue',
    ])
  })

  it('resourceTypeOptions 含 8 种资源子类型', () => {
    expect(resourceTypeOptions.map((o) => o.value)).toEqual([
      'Ammo', 'Resource', 'Bounty', 'Charge', 'Evidence', 'Secret', 'Supply', 'Offering',
    ])
  })

  it('locationIconOptions 值为中文（供后端 map_icon 映射）', () => {
    expect(locationIconOptions.map((o) => o.value)).toContain('绿菱')
    expect(locationIconOptions).toHaveLength(14)
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `cd app && pnpm test`
Expected: FAIL —— 找不到模块 `./ttsOptions`。

- [ ] **Step 3: 实现 ttsOptions.ts**

```ts
// TTS 编辑器选项常量。
// - buttonLabelOptions/colorOptions/defaultPhaseButtons 源自旧 config/ttsScriptGenerator.ts（标签为含 emoji 的原文，属数据）。
// - i18n 驱动的选项导出 {value, i18nKey}，组件用 t(i18nKey) 渲染标签。
import type { PhaseButton } from './ttsConfig'

/** {value, i18nKey} 选项：组件映射为 antd {value, label:t(i18nKey)} */
export interface I18nOption {
  value: string
  i18nKey: string
}

/** 阶段按钮标签（单字符代号对应 Arkham 图标字体）；标签为原文数据 */
export const buttonLabelOptions: { value: string; label: string }[] = [
  { value: 'b', label: '🔍 探求者' },
  { value: 'c', label: '🧘 潜修者' },
  { value: 'd', label: '🚶 流浪者' },
  { value: 'e', label: '🏕️ 生存者' },
  { value: 'f', label: '🧠 脑' },
  { value: 'g', label: '📚 书' },
  { value: 'h', label: '👊 拳' },
  { value: 'i', label: '🦶 脚' },
  { value: 'j', label: '❓ ?' },
  { value: 'k', label: '⭐ 旧印' },
  { value: 'l', label: '⚖️ 中立' },
  { value: 'm', label: '💀 骷髅' },
  { value: 'n', label: '👤 异教徒' },
  { value: 'o', label: '📜 石板' },
  { value: 'p', label: '👹 古神' },
  { value: 'q', label: '🐙 触手' },
  { value: 'r', label: '🕵️ 调查员' },
  { value: 's', label: '🎯 弱点' },
  { value: 't', label: '➡️ 启动' },
  { value: 'u', label: '⭕ 反应' },
  { value: 'v', label: '⚡ 免费' },
  { value: 'w', label: '🔵 点' },
  { value: 'y', label: '🌑 诅咒' },
  { value: 'z', label: '🌟 祝福' },
]

/** 阶段按钮预定义颜色 */
export const colorOptions: { value: string; label: string }[] = [
  { value: '#ffffff', label: '⚪ 白色' },
  { value: '#ff7800', label: '🟠 橙色' },
  { value: '#e011ff', label: '🟣 紫色' },
  { value: '#ffe400', label: '🟡 黄色' },
  { value: '#ff0000', label: '🔴 红色' },
  { value: '#00ff00', label: '🟢 绿色' },
  { value: '#0066ff', label: '🔵 蓝色' },
  { value: '#333333', label: '⚫ 黑色' },
  { value: '#888888', label: '🩶 灰色' },
  { value: '#8B4513', label: '🟤 棕色' },
]

/** 默认四阶段按钮（与后端 lua.rs 默认逐字一致） */
export const defaultPhaseButtons: PhaseButton[] = [
  { id: 'Mythos', label: 'u', color: '#ffffff' },
  { id: 'Investigation', label: 'u', color: '#ff7800' },
  { id: 'Enemy', label: 'u', color: '#e011ff' },
  { id: 'Upkeep', label: 'u', color: '#ffe400' },
]

/** 调查员额外标记（每轮一次）选项 */
export const extraTokenOptions: I18nOption[] = [
  { value: 'Activate', i18nKey: 'ttsScriptEditor.options.extraToken.activate' },
  { value: 'Engage', i18nKey: 'ttsScriptEditor.options.extraToken.engage' },
  { value: 'Evade', i18nKey: 'ttsScriptEditor.options.extraToken.evade' },
  { value: 'Explore', i18nKey: 'ttsScriptEditor.options.extraToken.explore' },
  { value: 'Fight', i18nKey: 'ttsScriptEditor.options.extraToken.fight' },
  { value: 'FreeTrigger', i18nKey: 'ttsScriptEditor.options.extraToken.freeTrigger' },
  { value: 'Investigate', i18nKey: 'ttsScriptEditor.options.extraToken.investigate' },
  { value: 'Move', i18nKey: 'ttsScriptEditor.options.extraToken.move' },
  { value: 'Parley', i18nKey: 'ttsScriptEditor.options.extraToken.parley' },
  { value: 'PlayItem', i18nKey: 'ttsScriptEditor.options.extraToken.playItem' },
  { value: 'Reaction', i18nKey: 'ttsScriptEditor.options.extraToken.reaction' },
  { value: 'Resource', i18nKey: 'ttsScriptEditor.options.extraToken.resource' },
  { value: 'Scan', i18nKey: 'ttsScriptEditor.options.extraToken.scan' },
  { value: 'Spell', i18nKey: 'ttsScriptEditor.options.extraToken.spell' },
  { value: 'Tome', i18nKey: 'ttsScriptEditor.options.extraToken.tome' },
  { value: 'Guardian', i18nKey: 'ttsScriptEditor.options.extraToken.guardian' },
  { value: 'Mystic', i18nKey: 'ttsScriptEditor.options.extraToken.mystic' },
  { value: 'Neutral', i18nKey: 'ttsScriptEditor.options.extraToken.neutral' },
  { value: 'Rogue', i18nKey: 'ttsScriptEditor.options.extraToken.rogue' },
  { value: 'Seeker', i18nKey: 'ttsScriptEditor.options.extraToken.seeker' },
  { value: 'Survivor', i18nKey: 'ttsScriptEditor.options.extraToken.survivor' },
]

/** 入场标记「令牌」类型（决定下方可选的子类型）；值小写，与后端一致 */
export const tokenTypeOptions: I18nOption[] = [
  { value: 'resource', i18nKey: 'ttsScriptEditor.options.tokenTypes.resource' },
  { value: 'damage', i18nKey: 'ttsScriptEditor.options.tokenTypes.damage' },
  { value: 'horror', i18nKey: 'ttsScriptEditor.options.tokenTypes.horror' },
  { value: 'doom', i18nKey: 'ttsScriptEditor.options.tokenTypes.doom' },
  { value: 'clue', i18nKey: 'ttsScriptEditor.options.tokenTypes.clue' },
]

/** token=resource 时的子类型选项 */
export const resourceTypeOptions: I18nOption[] = [
  { value: 'Ammo', i18nKey: 'ttsScriptEditor.options.resourceTypes.ammo' },
  { value: 'Resource', i18nKey: 'ttsScriptEditor.options.resourceTypes.resource' },
  { value: 'Bounty', i18nKey: 'ttsScriptEditor.options.resourceTypes.bounty' },
  { value: 'Charge', i18nKey: 'ttsScriptEditor.options.resourceTypes.charge' },
  { value: 'Evidence', i18nKey: 'ttsScriptEditor.options.resourceTypes.evidence' },
  { value: 'Secret', i18nKey: 'ttsScriptEditor.options.resourceTypes.secret' },
  { value: 'Supply', i18nKey: 'ttsScriptEditor.options.resourceTypes.supply' },
  { value: 'Offering', i18nKey: 'ttsScriptEditor.options.resourceTypes.offering' },
]

/** token 非 resource 时的固定子类型（首字母大写，与后端一致） */
export const fixedTokenTypeMap: Record<string, I18nOption> = {
  damage: { value: 'Damage', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.damage' },
  horror: { value: 'Horror', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.horror' },
  doom: { value: 'Doom', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.doom' },
  clue: { value: 'Clue', i18nKey: 'ttsScriptEditor.options.fixedTokenTypes.clue' },
}

/** 给定 token 类型，返回可选的子类型选项 */
export function typeOptionsForToken(token: string): I18nOption[] {
  if (token === 'resource') return resourceTypeOptions
  const fixed = fixedTokenTypeMap[token]
  return fixed ? [fixed] : []
}

/** 封印可选混沌标记（与后端 lua.rs ALLOWED_CHAOS_TOKENS 一致） */
export const chaosTokens: string[] = [
  'Elder Sign', '+1', '0', '-1', '-2', '-3', '-4', '-5', '-6', '-7', '-8',
  'Skull', 'Cultist', 'Tablet', 'Elder Thing', 'Auto-fail', 'Bless', 'Curse', 'Frost',
]

/** 地点图标选项（值为中文，后端 map_icon 转 TTS 名）；标签含 emoji 为原文数据 */
export const locationIconOptions: { value: string; label: string }[] = [
  { value: '绿菱', label: '🔶 绿菱' },
  { value: '暗红漏斗', label: '🔴 暗红漏斗' },
  { value: '橙心', label: '🧡 橙心' },
  { value: '浅褐水滴', label: '🟤 浅褐水滴' },
  { value: '深紫星', label: '🟣 深紫星' },
  { value: '深绿斜二', label: '🟢 深绿斜二' },
  { value: '深蓝T', label: '🔷 深蓝T' },
  { value: '紫月', label: '🌙 紫月' },
  { value: '红十', label: '➕ 红十' },
  { value: '红方', label: '🟥 红方' },
  { value: '蓝三角', label: '🔺 蓝三角' },
  { value: '褐扭', label: '🌀 褐扭' },
  { value: '青花', label: '🌸 青花' },
  { value: '黄圆', label: '🟡 黄圆' },
]
```

- [ ] **Step 4: 跑测试确认通过**

Run: `cd app && pnpm test`
Expected: PASS。

- [ ] **Step 5: Commit**

```bash
git add app/src/features/tts-script-editor/ttsOptions.ts app/src/features/tts-script-editor/ttsOptions.test.ts
git commit -m "新增 ttsOptions：TTS 选项常量 + 默认按钮 parity 单测"
```

---

## Task 5: useTtsScripts hook（debounce 调后端生成 GMNotes）

**Files:**
- Create: `app/src/features/tts-script-editor/useTtsScripts.ts`

- [ ] **Step 1: 实现 hook**

```ts
// 监听卡牌数据变化，debounce 调后端生成 GMNotes/LuaScript
import { useEffect, useRef, useState } from 'react'
import { generateTtsScripts } from '../../shared/api/tts'
import type { CardData } from '../../shared/store/workspace'

interface TtsScriptsState {
  gmnotes: string
  lua: string
  loading: boolean
  error: string | null
}

const EMPTY: TtsScriptsState = { gmnotes: '', lua: '', loading: false, error: null }

/** 卡牌数据变化时 debounce(300ms) 重新生成 TTS 脚本 */
export function useTtsScripts(card: CardData | null): TtsScriptsState {
  const [state, setState] = useState<TtsScriptsState>(EMPTY)
  // 用序列化的卡数据做依赖，避免对象引用变动导致的重复触发
  const key = card ? JSON.stringify(card) : ''
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null)

  useEffect(() => {
    if (!card) {
      setState(EMPTY)
      return
    }
    if (timer.current) clearTimeout(timer.current)
    let cancelled = false
    setState((s) => ({ ...s, loading: true }))
    timer.current = setTimeout(() => {
      generateTtsScripts(card as Record<string, unknown>)
        .then((res) => {
          if (cancelled) return
          setState({ gmnotes: res.GMNotes, lua: res.LuaScript, loading: false, error: null })
        })
        .catch((e: unknown) => {
          if (cancelled) return
          setState({ gmnotes: '', lua: '', loading: false, error: e instanceof Error ? e.message : String(e) })
        })
    }, 300)
    return () => {
      cancelled = true
      if (timer.current) clearTimeout(timer.current)
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key])

  return state
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/useTtsScripts.ts
git commit -m "新增 useTtsScripts：debounce 调后端生成 TTS 脚本"
```

---

## Task 6: GmNotesPreview 组件（实时 GMNotes + 复制）

**Files:**
- Create: `app/src/features/tts-script-editor/sections/GmNotesPreview.tsx`

- [ ] **Step 1: 实现组件**

```tsx
// GMNotes 实时预览 + 复制（只读展示后端生成结果）
import { App as AntApp, Button, Spin, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { CardData } from '../../../shared/store/workspace'
import { useTtsScripts } from '../useTtsScripts'

interface Props {
  card: CardData | null
}

export default function GmNotesPreview({ card }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const { gmnotes, loading, error } = useTtsScripts(card)

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(gmnotes)
      message.success(t('ttsScriptEditor.messages.copySuccess', 'GMNotes已复制到剪贴板'))
    } catch {
      message.error(t('ttsScriptEditor.messages.copyError', '复制失败，请手动复制'))
    }
  }

  return (
    <div style={{ marginTop: 12 }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 6 }}>
        <Typography.Text strong>{t('ttsScriptEditor.preview.label', '📋 GMNotes预览')}</Typography.Text>
        <Button size="small" onClick={handleCopy} disabled={!gmnotes}>
          {t('ttsScriptEditor.preview.copyBtn', '📋 复制')}
        </Button>
      </div>
      {error ? (
        <Typography.Text type="danger" style={{ fontSize: 12 }}>
          {error}
        </Typography.Text>
      ) : (
        <Spin spinning={loading} size="small">
          <pre
            style={{
              margin: 0,
              padding: 8,
              maxHeight: 240,
              overflow: 'auto',
              fontSize: 12,
              background: 'var(--ak-bg-subtle, rgba(0,0,0,0.03))',
              border: '1px solid var(--ak-border-subtle)',
              borderRadius: 4,
              whiteSpace: 'pre-wrap',
              wordBreak: 'break-all',
            }}
          >
            {gmnotes || ' '}
          </pre>
        </Spin>
      )}
    </div>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/GmNotesPreview.tsx
git commit -m "新增 GmNotesPreview：实时 GMNotes 预览 + 复制"
```

---

## Task 7: 简单段组件（ScriptIdField / GameStartToggles / BasicNotice）

**Files:**
- Create: `app/src/features/tts-script-editor/sections/ScriptIdField.tsx`
- Create: `app/src/features/tts-script-editor/sections/GameStartToggles.tsx`
- Create: `app/src/features/tts-script-editor/sections/BasicNotice.tsx`

- [ ] **Step 1: 实现 ScriptIdField.tsx**

```tsx
// 脚本 ID：文本框 + 随机生成；绑定卡（定制卡/小卡）时只读并提示派生
import { Alert, Button, Form, Input, Space } from 'antd'
import { useTranslation } from 'react-i18next'
import { randomScriptId } from '../ttsConfig'

interface Props {
  value: string
  /** 绑定后只读，并显示派生提示文案 */
  lockedHint?: string
  onChange: (value: string) => void
}

export default function ScriptIdField({ value, lockedHint, onChange }: Props) {
  const { t } = useTranslation()
  if (lockedHint) {
    return (
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.scriptId.label', '🔖 脚本ID')} style={{ marginBottom: 12 }}>
          <Input value={value} disabled />
        </Form.Item>
        <Alert type="info" showIcon message={lockedHint} style={{ marginBottom: 12 }} />
      </Form>
    )
  }
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.scriptId.label', '🔖 脚本ID')} style={{ marginBottom: 12 }}>
        <Space.Compact style={{ width: '100%' }}>
          <Input
            value={value}
            placeholder={t('ttsScriptEditor.scriptId.placeholder', '输入自定义ID或使用随机生成')}
            onChange={(e) => onChange(e.target.value)}
          />
          <Button onClick={() => onChange(randomScriptId())}>
            {t('ttsScriptEditor.scriptId.button', '🎲 随机')}
          </Button>
        </Space.Compact>
      </Form.Item>
    </Form>
  )
}
```

- [ ] **Step 2: 实现 GameStartToggles.tsx**

```tsx
// 游戏开始位置：入场自动放置 / 入场加入手牌
import { Form, Switch } from 'antd'
import { useTranslation } from 'react-i18next'

interface GameStart {
  startsInPlay?: boolean
  startsInHand?: boolean
}

interface Props {
  value: GameStart
  onChange: (value: GameStart) => void
}

export default function GameStartToggles({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Form layout="horizontal" size="small" labelCol={{ flex: '140px' }}>
      <Form.Item label={t('ttsScriptEditor.gameStart.startsInPlay', '入场时自动放置')} style={{ marginBottom: 8 }}>
        <Switch
          checked={Boolean(value.startsInPlay)}
          onChange={(v) => onChange({ ...value, startsInPlay: v })}
        />
      </Form.Item>
      <Form.Item label={t('ttsScriptEditor.gameStart.startsInHand', '入场时加入手牌')} style={{ marginBottom: 8 }}>
        <Switch
          checked={Boolean(value.startsInHand)}
          onChange={(v) => onChange({ ...value, startsInHand: v })}
        />
      </Form.Item>
    </Form>
  )
}
```

- [ ] **Step 3: 实现 BasicNotice.tsx**

```tsx
// 基础配置说明：仅含基础 TTS 配置的卡型显示的提示文案
import { Alert } from 'antd'
import { useTranslation } from 'react-i18next'

export default function BasicNotice() {
  const { t } = useTranslation()
  return (
    <Alert
      type="info"
      showIcon
      message={t('ttsScriptEditor.basicConfig.title', 'ℹ️ 基础配置')}
      description={t(
        'ttsScriptEditor.basicConfig.description',
        '此卡牌类型仅支持基础的TTS脚本配置。脚本ID用于在Tabletop Simulator中唯一标识此卡牌。',
      )}
      style={{ marginBottom: 12 }}
    />
  )
}
```

- [ ] **Step 4: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 5: Commit**

```bash
git add app/src/features/tts-script-editor/sections/ScriptIdField.tsx app/src/features/tts-script-editor/sections/GameStartToggles.tsx app/src/features/tts-script-editor/sections/BasicNotice.tsx
git commit -m "新增 TTS 简单段：脚本ID / 游戏开始 / 基础说明"
```

---

## Task 8: EntryTokensEditor 入场标记列表编辑器

**Files:**
- Create: `app/src/features/tts-script-editor/sections/EntryTokensEditor.tsx`

- [ ] **Step 1: 实现组件**

token 变更时把 type 重置为该 token 的首个子类型；行对象 `{token, type, count}` 原样存入 `entryTokens[]`。

```tsx
// 入场标记配置：每行 令牌(token) + 子类型(type) + 数量(count)，可增删
import { Button, Card, Form, InputNumber, Select, Space } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { EntryToken } from '../ttsConfig'
import { tokenTypeOptions, typeOptionsForToken } from '../ttsOptions'

interface Props {
  value: EntryToken[]
  onChange: (value: EntryToken[]) => void
}

export default function EntryTokensEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const rows = value ?? []

  const tokenOpts = tokenTypeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const subTypeOpts = (token: string) =>
    typeOptionsForToken(token).map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  const updateRow = (idx: number, patch: Partial<EntryToken>) => {
    onChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  }
  const handleTokenChange = (idx: number, token: string) => {
    const first = typeOptionsForToken(token)[0]
    updateRow(idx, { token, type: first ? first.value : '' })
  }
  const addRow = () => {
    const first = typeOptionsForToken('resource')[0]
    onChange([...rows, { token: 'resource', type: first ? first.value : '', count: 1 }])
  }
  const removeRow = (idx: number) => onChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.entryTokens.label', '🎯 入场标记配置')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {rows.map((row, idx) => (
          <Space key={idx} align="end" wrap>
            <Form.Item label={t('ttsScriptEditor.entryTokens.token', '令牌')} style={{ marginBottom: 0 }}>
              <Select
                style={{ width: 120 }}
                value={row.token}
                options={tokenOpts}
                onChange={(v) => handleTokenChange(idx, v)}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.entryTokens.type', '类型')} style={{ marginBottom: 0 }}>
              <Select
                style={{ width: 120 }}
                value={row.type}
                options={subTypeOpts(row.token)}
                onChange={(v) => updateRow(idx, { type: v })}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.entryTokens.count', '数量')} style={{ marginBottom: 0 }}>
              <InputNumber
                min={0}
                style={{ width: 80 }}
                value={row.count ?? 0}
                onChange={(v) => updateRow(idx, { count: v ?? 0 })}
              />
            </Form.Item>
            <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
          </Space>
        ))}
        <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
          {t('ttsScriptEditor.entryTokens.addBtn', '➕ 添加标记配置')}
        </Button>
      </Space>
    </Card>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/EntryTokensEditor.tsx
git commit -m "新增 EntryTokensEditor：入场标记列表编辑"
```

---

## Task 9: 调查员属性与额外标记（InvestigatorAttributes / ExtraTokenSelect）

两者都读写 `investigator` 对象切片，各自只改自己的键，保留其余键。

**Files:**
- Create: `app/src/features/tts-script-editor/sections/InvestigatorAttributes.tsx`
- Create: `app/src/features/tts-script-editor/sections/ExtraTokenSelect.tsx`

- [ ] **Step 1: 实现 InvestigatorAttributes.tsx**

```tsx
// 调查员能力值图标数（默认 3/3/2/2，与后端默认一致）
import { Form, InputNumber } from 'antd'
import { useTranslation } from 'react-i18next'
import type { InvestigatorCfg } from '../ttsConfig'

interface Props {
  value: InvestigatorCfg
  onChange: (value: InvestigatorCfg) => void
}

const FIELDS: { key: keyof InvestigatorCfg; i18nKey: string; def: number }[] = [
  { key: 'willpowerIcons', i18nKey: 'ttsScriptEditor.investigator.willpower', def: 3 },
  { key: 'intellectIcons', i18nKey: 'ttsScriptEditor.investigator.intellect', def: 3 },
  { key: 'combatIcons', i18nKey: 'ttsScriptEditor.investigator.combat', def: 2 },
  { key: 'agilityIcons', i18nKey: 'ttsScriptEditor.investigator.agility', def: 2 },
]

export default function InvestigatorAttributes({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.investigator.attributesLabel', '🎯 能力值')} style={{ marginBottom: 8 }}>
        <div style={{ display: 'flex', gap: 8, flexWrap: 'wrap' }}>
          {FIELDS.map((f) => (
            <InputNumber
              key={f.key}
              min={0}
              addonBefore={t(f.i18nKey)}
              style={{ width: 130 }}
              value={(value[f.key] as number | undefined) ?? f.def}
              onChange={(v) => onChange({ ...value, [f.key]: v ?? f.def })}
            />
          ))}
        </div>
      </Form.Item>
    </Form>
  )
}
```

- [ ] **Step 2: 实现 ExtraTokenSelect.tsx**

```tsx
// 调查员额外标记（每轮一次）多选 → investigator.extraToken
import { Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { InvestigatorCfg } from '../ttsConfig'
import { extraTokenOptions } from '../ttsOptions'

interface Props {
  value: InvestigatorCfg
  onChange: (value: InvestigatorCfg) => void
}

export default function ExtraTokenSelect({ value, onChange }: Props) {
  const { t } = useTranslation()
  const opts = extraTokenOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  return (
    <Form layout="vertical" size="small">
      <Form.Item label={t('ttsScriptEditor.investigator.extraTokenLabel', '🏷️ 额外标记（每轮一次）')} style={{ marginBottom: 8 }}>
        <Select
          mode="multiple"
          allowClear
          placeholder={t('ttsScriptEditor.investigator.extraTokenPlaceholder', '选择额外标记类型')}
          options={opts}
          value={value.extraToken ?? []}
          onChange={(v: string[]) => onChange({ ...value, extraToken: v })}
        />
      </Form.Item>
    </Form>
  )
}
```

- [ ] **Step 3: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 4: Commit**

```bash
git add app/src/features/tts-script-editor/sections/InvestigatorAttributes.tsx app/src/features/tts-script-editor/sections/ExtraTokenSelect.tsx
git commit -m "新增调查员属性与额外标记段"
```

---

## Task 10: PhaseButtonsEditor 阶段按钮编辑器

**Files:**
- Create: `app/src/features/tts-script-editor/sections/PhaseButtonsEditor.tsx`

- [ ] **Step 1: 实现组件**

`enabled` 切换写 `enablePhaseButtons`；按钮列表写 `phaseButtonConfig.buttons`；启用且列表空时用 `defaultPhaseButtons` 兜底。

```tsx
// 调查员每阶段按钮：启用开关 + 按钮列表（ID/标签/颜色），增删
import { Button, Card, Form, Input, Select, Space, Switch } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { PhaseButton } from '../ttsConfig'
import { buttonLabelOptions, colorOptions, defaultPhaseButtons } from '../ttsOptions'

interface Props {
  enabled: boolean
  buttons: PhaseButton[]
  onEnabledChange: (enabled: boolean) => void
  onButtonsChange: (buttons: PhaseButton[]) => void
}

export default function PhaseButtonsEditor({ enabled, buttons, onEnabledChange, onButtonsChange }: Props) {
  const { t } = useTranslation()
  const rows = buttons.length ? buttons : defaultPhaseButtons

  const handleEnable = (v: boolean) => {
    onEnabledChange(v)
    if (v && buttons.length === 0) onButtonsChange(defaultPhaseButtons)
  }
  const updateRow = (idx: number, patch: Partial<PhaseButton>) =>
    onButtonsChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  const addRow = () => onButtonsChange([...rows, { id: `Button${rows.length + 1}`, label: 'u', color: '#ffffff' }])
  const removeRow = (idx: number) => onButtonsChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.investigator.phaseButtons.label', '🎮 每阶段按钮配置')} style={{ marginBottom: 12 }}>
      <Form layout="horizontal" size="small">
        <Form.Item label={t('ttsScriptEditor.investigator.phaseButtons.enable', '启用')} style={{ marginBottom: 8 }}>
          <Switch checked={enabled} onChange={handleEnable} />
        </Form.Item>
      </Form>
      {enabled && (
        <Space direction="vertical" size={8} style={{ width: '100%' }}>
          {rows.map((row, idx) => (
            <Space key={idx} align="end" wrap>
              <Input
                style={{ width: 120 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.idPlaceholder', '按钮ID')}
                value={row.id}
                onChange={(e) => updateRow(idx, { id: e.target.value })}
              />
              <Select
                style={{ width: 130 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.labelPlaceholder', '选择标签')}
                options={buttonLabelOptions}
                value={row.label}
                onChange={(v) => updateRow(idx, { label: v })}
              />
              <Select
                style={{ width: 110 }}
                placeholder={t('ttsScriptEditor.investigator.phaseButtons.colorPlaceholder', '选择颜色')}
                options={colorOptions}
                value={row.color}
                onChange={(v) => updateRow(idx, { color: v })}
              />
              <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
            </Space>
          ))}
          <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
            {t('ttsScriptEditor.investigator.phaseButtons.addBtn', '➕ 添加按钮')}
          </Button>
        </Space>
      )}
    </Card>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/PhaseButtonsEditor.tsx
git commit -m "新增 PhaseButtonsEditor：调查员阶段按钮编辑"
```

---

## Task 11: SignatureCardsEditor 签名卡列表

**Files:**
- Create: `app/src/features/tts-script-editor/sections/SignatureCardsEditor.tsx`

- [ ] **Step 1: 实现组件**

每行 `BindCardField`（选 .card 路径）+ 数量，写 `signatures[]`（path 形式）。

```tsx
// 调查员签名卡：每行 绑定卡(path) + 数量，可增删
import { Button, Card, InputNumber, Space } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import BindCardField from '../../../shared/ui/BindCardField'
import type { SignatureEntry } from '../ttsConfig'

interface Props {
  value: SignatureEntry[]
  onChange: (value: SignatureEntry[]) => void
}

export default function SignatureCardsEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const rows = value ?? []

  const updateRow = (idx: number, patch: Partial<SignatureEntry>) =>
    onChange(rows.map((r, i) => (i === idx ? { ...r, ...patch } : r)))
  const addRow = () => onChange([...rows, { path: '', count: 1 }])
  const removeRow = (idx: number) => onChange(rows.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('ttsScriptEditor.investigator.signatureCardsLabel', '🃏 签名卡配置')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {rows.map((row, idx) => (
          <Space key={idx} align="end" style={{ width: '100%' }}>
            <div style={{ flex: 1, minWidth: 200 }}>
              <BindCardField
                path={row.path}
                placeholder={t('ttsScriptEditor.investigator.selectSignatureCards', '选择签名卡')}
                onChange={(p) => updateRow(idx, { path: p })}
              />
            </div>
            <InputNumber
              min={1}
              style={{ width: 80 }}
              value={row.count}
              onChange={(v) => updateRow(idx, { count: v ?? 1 })}
            />
            <Button danger size="small" icon={<DeleteOutlined />} onClick={() => removeRow(idx)} />
          </Space>
        ))}
        <Button type="dashed" icon={<PlusOutlined />} onClick={addRow} block>
          {t('ttsScriptEditor.investigator.addSignatureCard', '➕ 添加签名卡')}
        </Button>
      </Space>
    </Card>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/SignatureCardsEditor.tsx
git commit -m "新增 SignatureCardsEditor：签名卡列表"
```

---

## Task 12: SealEditor 封印脚本配置

**Files:**
- Create: `app/src/features/tts-script-editor/sections/SealEditor.tsx`

- [ ] **Step 1: 实现组件**

```tsx
// 封印脚本：启用 + 可封印所有 + 可封印标记多选 + 最大数量
import { Card, Form, InputNumber, Select, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { SealCfg } from '../ttsConfig'
import { chaosTokens } from '../ttsOptions'

interface Props {
  value: SealCfg
  onChange: (value: SealCfg) => void
}

export default function SealEditor({ value, onChange }: Props) {
  const { t } = useTranslation()
  const tokenOpts = chaosTokens.map((name) => ({
    value: name,
    label: t(`ttsScriptEditor.seal.tokenNames.${name}`, name),
  }))

  return (
    <Card size="small" title={t('ttsScriptEditor.seal.label', '🔒 封印脚本')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.seal.enable', '启用封印脚本')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(value.enabled)} onChange={(v) => onChange({ ...value, enabled: v })} />
        </Form.Item>
        {value.enabled && (
          <>
            <Form.Item label={t('ttsScriptEditor.seal.all', '可封印所有 Token')} style={{ marginBottom: 8 }}>
              <Switch checked={Boolean(value.allTokens)} onChange={(v) => onChange({ ...value, allTokens: v })} />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.seal.tokens', '可封印的混沌标记')} style={{ marginBottom: 8 }}>
              <Select
                mode="multiple"
                allowClear
                disabled={Boolean(value.allTokens)}
                placeholder={t('ttsScriptEditor.seal.tokensPlaceholder', '选择可封印的标记')}
                options={tokenOpts}
                value={value.tokens ?? []}
                onChange={(v: string[]) => onChange({ ...value, tokens: v })}
              />
            </Form.Item>
            <Form.Item
              label={t('ttsScriptEditor.seal.max', '最大可封印数量')}
              extra={t('ttsScriptEditor.seal.maxHint', '0 或留空表示不限制（≈99）')}
              style={{ marginBottom: 8 }}
            >
              <InputNumber
                min={0}
                style={{ width: 120 }}
                value={value.max ?? 0}
                onChange={(v) => onChange({ ...value, max: v ?? 0 })}
              />
            </Form.Item>
          </>
        )}
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/SealEditor.tsx
git commit -m "新增 SealEditor：封印脚本配置"
```

---

## Task 13: LocationIconsEditor 地点图标编辑器

**Files:**
- Create: `app/src/features/tts-script-editor/sections/LocationIconsEditor.tsx`

- [ ] **Step 1: 实现组件**

默认模式（cfg 为空）：只读展示卡面图标/连接。高级模式（cfg 存在）：图标单选 + 连接多选；"从卡面同步一次"把卡面图标写入 cfg。双面卡显示"应用到另一侧"按钮（由父级处理复制）。

```tsx
// 地点图标：默认/高级模式 + 从卡面同步 + 应用到另一侧
import { Button, Card, Form, Select, Switch, Typography } from 'antd'
import { useTranslation } from 'react-i18next'
import type { LocationCfg } from '../ttsConfig'
import { locationIconOptions } from '../ttsOptions'

interface Props {
  /** 当前面的高级配置；undefined 表示默认模式（用卡面图标） */
  cfg: LocationCfg | undefined
  /** 卡面 location_icon（默认模式只读展示 / 同步来源） */
  sideIcon: string
  /** 卡面 location_link（默认模式只读展示 / 同步来源） */
  sideLinks: string[]
  isDoubleSided: boolean
  onChange: (cfg: LocationCfg | undefined) => void
  onApplyOtherSide: () => void
}

const labelOf = (value: string) =>
  locationIconOptions.find((o) => o.value === value)?.label ?? value

export default function LocationIconsEditor({
  cfg, sideIcon, sideLinks, isDoubleSided, onChange, onApplyOtherSide,
}: Props) {
  const { t } = useTranslation()
  const advanced = cfg !== undefined

  const handleModeToggle = (enabled: boolean) => {
    if (enabled) {
      // 进入高级：空配置则从卡面同步一次
      const icon = sideIcon ? [sideIcon] : []
      onChange({ icons: icon, connections: [...sideLinks] })
    } else {
      onChange(undefined)
    }
  }
  const syncFromCard = () => onChange({ icons: sideIcon ? [sideIcon] : [], connections: [...sideLinks] })

  return (
    <Card size="small" title={t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('ttsScriptEditor.location.modeLabel', '🎛️ 图标模式')} extra={t('ttsScriptEditor.location.modeHelp', '')} style={{ marginBottom: 8 }}>
          <Switch
            checked={advanced}
            checkedChildren={t('ttsScriptEditor.location.mode.advanced', '高级配置')}
            unCheckedChildren={t('ttsScriptEditor.location.mode.default', '默认模式')}
            onChange={handleModeToggle}
          />
        </Form.Item>

        {!advanced && (
          <Typography.Paragraph type="secondary" style={{ fontSize: 12, marginBottom: 0 }}>
            {t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')}：{sideIcon ? labelOf(sideIcon) : t('ttsScriptEditor.location.notSet', '未设置')}
            <br />
            {t('ttsScriptEditor.location.connectionIconLabel', '🔗 连接地点图标')}：
            {sideLinks.length ? sideLinks.map(labelOf).join('、') : t('ttsScriptEditor.location.notSet', '未设置')}
          </Typography.Paragraph>
        )}

        {advanced && (
          <>
            <Form.Item label={t('ttsScriptEditor.location.locationIconLabel', '📍 地点图标')} style={{ marginBottom: 8 }}>
              <Select
                allowClear
                placeholder={t('ttsScriptEditor.location.addPlaceholder', '输入或选择图标')}
                options={locationIconOptions}
                value={cfg.icons[0]}
                onChange={(v) => onChange({ ...cfg, icons: v ? [v] : [] })}
              />
            </Form.Item>
            <Form.Item label={t('ttsScriptEditor.location.connectionIconLabel', '🔗 连接地点图标')} style={{ marginBottom: 8 }}>
              <Select
                mode="multiple"
                allowClear
                placeholder={t('ttsScriptEditor.location.addPlaceholder', '输入或选择图标')}
                options={locationIconOptions}
                value={cfg.connections}
                onChange={(v: string[]) => onChange({ ...cfg, connections: v })}
              />
            </Form.Item>
            <div style={{ display: 'flex', gap: 8 }}>
              <Button size="small" onClick={syncFromCard}>
                {t('ttsScriptEditor.location.syncFromCardOnce', '从卡面同步一次')}
              </Button>
              {isDoubleSided && (
                <Button size="small" type="dashed" onClick={onApplyOtherSide}>
                  {t('ttsScriptEditor.preview.applyToOtherSide', '应用到另一侧')}
                </Button>
              )}
            </div>
          </>
        )}
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 3: Commit**

```bash
git add app/src/features/tts-script-editor/sections/LocationIconsEditor.tsx
git commit -m "新增 LocationIconsEditor：地点图标默认/高级模式"
```

---

## Task 14: BindCardSection 与 UpgradePanel

**Files:**
- Create: `app/src/features/tts-script-editor/sections/BindCardSection.tsx`
- Create: `app/src/features/tts-script-editor/sections/UpgradePanel.tsx`

- [ ] **Step 1: 实现 BindCardSection.tsx**

```tsx
// 定制卡/小卡绑定：选一张 .card，绑定后脚本ID软链接
import { Alert, Card, Space } from 'antd'
import { useTranslation } from 'react-i18next'
import BindCardField from '../../../shared/ui/BindCardField'

interface Props {
  /** 'custom' | 'mini'：决定 i18n 文案与提示 */
  kind: 'custom' | 'mini'
  path: string
  onChange: (path: string) => void
}

export default function BindCardSection({ kind, path, onChange }: Props) {
  const { t } = useTranslation()
  const base = kind === 'custom' ? 'ttsScriptEditor.custom.bind' : 'ttsScriptEditor.mini.bind'
  return (
    <Card size="small" title={t(`${base}.label`, '🔗 绑定卡牌')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        <BindCardField
          path={path}
          placeholder={t(`${base}.noneSelected`, '未选择')}
          clearText={t(`${base}.clear`, '清除')}
          onChange={onChange}
        />
        {path && <Alert type="info" showIcon message={t(`${base}.infoBound`, '')} />}
      </Space>
    </Card>
  )
}
```

- [ ] **Step 2: 实现 UpgradePanel.tsx**

副作用：把 store 的 `previewBoxPosition` 写入 `upgrade.coordinates`（仅当变化时），只读展示已采集数量。

```tsx
// 升级表坐标：自动采集预览返回的复选框坐标，写入 upgrade.coordinates（只读展示）
import { useEffect } from 'react'
import { Alert, Card } from 'antd'
import { useTranslation } from 'react-i18next'

interface Props {
  coordinates: number[][]
  boxPosition: number[][]
  onChange: (coordinates: number[][]) => void
}

export default function UpgradePanel({ coordinates, boxPosition, onChange }: Props) {
  const { t } = useTranslation()

  // 预览坐标变化时同步进配置（避免无变化时的多余写入）
  useEffect(() => {
    if (JSON.stringify(coordinates ?? []) !== JSON.stringify(boxPosition ?? [])) {
      onChange(boxPosition ?? [])
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [boxPosition])

  const count = boxPosition?.length ?? 0
  return (
    <Card size="small" title={t('ttsScriptEditor.title', '📢 TTS脚本')} style={{ marginBottom: 12 }}>
      {count > 0 ? (
        <Alert type="success" showIcon message={`已采集 ${count} 个升级复选框坐标`} />
      ) : (
        <Alert type="warning" showIcon message="未采集到升级复选框，请先预览一次卡面" />
      )}
    </Card>
  )
}
```

- [ ] **Step 3: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过。

- [ ] **Step 4: Commit**

```bash
git add app/src/features/tts-script-editor/sections/BindCardSection.tsx app/src/features/tts-script-editor/sections/UpgradePanel.tsx
git commit -m "新增 BindCardSection 与 UpgradePanel"
```

---

## Task 15: TtsScriptTab 装配 + index.ts

**Files:**
- Create: `app/src/features/tts-script-editor/TtsScriptTab.tsx`
- Create: `app/src/features/tts-script-editor/index.ts`

- [ ] **Step 1: 实现 TtsScriptTab.tsx**

读 store → `visibleSections(当前面卡型)` → 渲染各段 → `updateCard({ tts_config: patchTtsConfig(...) })`。地点卡按单/双面选 `location` / `locationFront` / `locationBack`。

```tsx
// TTS 脚本 Tab：按当前面卡型渲染可见配置段，根级写入 tts_config
import { Empty } from 'antd'
import { useWorkspaceStore } from '../../shared/store/workspace'
import type { CardData } from '../../shared/store/workspace'
import { getTtsConfig, patchTtsConfig, type LocationCfg, type TtsConfig } from './ttsConfig'
import { visibleSections, type SectionKey } from './ttsSections'
import ScriptIdField from './sections/ScriptIdField'
import GameStartToggles from './sections/GameStartToggles'
import BasicNotice from './sections/BasicNotice'
import EntryTokensEditor from './sections/EntryTokensEditor'
import InvestigatorAttributes from './sections/InvestigatorAttributes'
import ExtraTokenSelect from './sections/ExtraTokenSelect'
import PhaseButtonsEditor from './sections/PhaseButtonsEditor'
import SignatureCardsEditor from './sections/SignatureCardsEditor'
import SealEditor from './sections/SealEditor'
import LocationIconsEditor from './sections/LocationIconsEditor'
import BindCardSection from './sections/BindCardSection'
import UpgradePanel from './sections/UpgradePanel'
import GmNotesPreview from './sections/GmNotesPreview'
import { useTranslation } from 'react-i18next'

/** 取当前编辑面的数据对象（双面卡背面取 back） */
function currentSideData(card: CardData, side: 'front' | 'back'): CardData {
  if (side === 'back') return (card.back as CardData) ?? card
  return card
}

export default function TtsScriptTab() {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const currentSide = useWorkspaceStore((s) => s.currentSide)
  const previewBoxPosition = useWorkspaceStore((s) => s.previewBoxPosition)
  const updateCard = useWorkspaceStore((s) => s.updateCard)

  if (!cardData) return <Empty description={t('ttsScriptEditor.title', '📢 TTS脚本')} />

  const side = currentSideData(cardData, currentSide)
  const cardType = String(side.type ?? cardData.type ?? '')
  const config = getTtsConfig(cardData)
  const sections = visibleSections(cardType)

  const patch = (p: Partial<TtsConfig>) => updateCard({ tts_config: patchTtsConfig(config, p) })

  // 地点配置键：单面用 location；双面按当前面用 locationFront/locationBack
  const isDoubleSided = cardData.version === '2.0'
  const locKey: 'location' | 'locationFront' | 'locationBack' = !isDoubleSided
    ? 'location'
    : currentSide === 'back'
      ? 'locationBack'
      : 'locationFront'
  const otherLocKey: 'locationFront' | 'locationBack' =
    locKey === 'locationBack' ? 'locationFront' : 'locationBack'

  const investigator = config.investigator ?? {}
  const bound = (kind: 'custom' | 'mini') => Boolean(config[kind]?.bind?.path)

  const render = (key: SectionKey) => {
    switch (key) {
      case 'scriptId':
        return (
          <ScriptIdField
            key={key}
            value={config.script_id ?? ''}
            lockedHint={
              bound('custom')
                ? t('ttsScriptEditor.custom.bind.infoBound', '')
                : bound('mini')
                  ? t('ttsScriptEditor.mini.bind.infoBound', '')
                  : undefined
            }
            onChange={(v) => patch({ script_id: v })}
          />
        )
      case 'gameStart':
        return <GameStartToggles key={key} value={config.gameStart ?? {}} onChange={(v) => patch({ gameStart: v })} />
      case 'entryTokens':
        return <EntryTokensEditor key={key} value={config.entryTokens ?? []} onChange={(v) => patch({ entryTokens: v })} />
      case 'investigator':
        return (
          <div key={key}>
            <InvestigatorAttributes value={investigator} onChange={(v) => patch({ investigator: v })} />
            <ExtraTokenSelect value={investigator} onChange={(v) => patch({ investigator: v })} />
            <PhaseButtonsEditor
              enabled={Boolean(config.enablePhaseButtons)}
              buttons={config.phaseButtonConfig?.buttons ?? []}
              onEnabledChange={(v) => patch({ enablePhaseButtons: v })}
              onButtonsChange={(b) => patch({ phaseButtonConfig: { buttons: b } })}
            />
            <SignatureCardsEditor value={config.signatures ?? []} onChange={(v) => patch({ signatures: v })} />
          </div>
        )
      case 'location':
        return (
          <LocationIconsEditor
            key={key}
            cfg={config[locKey] as LocationCfg | undefined}
            sideIcon={String(side.location_icon ?? '')}
            sideLinks={Array.isArray(side.location_link) ? (side.location_link as unknown[]).map(String) : []}
            isDoubleSided={isDoubleSided}
            onChange={(cfg) => patch({ [locKey]: cfg } as Partial<TtsConfig>)}
            onApplyOtherSide={() => patch({ [otherLocKey]: config[locKey] } as Partial<TtsConfig>)}
          />
        )
      case 'seal':
        return <SealEditor key={key} value={config.seal ?? { enabled: false }} onChange={(v) => patch({ seal: v })} />
      case 'customBind':
        return <BindCardSection key={key} kind="custom" path={config.custom?.bind?.path ?? ''} onChange={(p) => patch({ custom: { bind: { path: p } } })} />
      case 'miniBind':
        return <BindCardSection key={key} kind="mini" path={config.mini?.bind?.path ?? ''} onChange={(p) => patch({ mini: { bind: { path: p } } })} />
      case 'upgradeAuto':
        return (
          <UpgradePanel
            key={key}
            coordinates={config.upgrade?.coordinates ?? []}
            boxPosition={previewBoxPosition}
            onChange={(coords) => patch({ upgrade: { coordinates: coords } })}
          />
        )
      case 'basicNotice':
        return <BasicNotice key={key} />
      case 'preview':
        return <GmNotesPreview key={key} card={cardData} />
      default:
        return null
    }
  }

  return <div>{sections.map(render)}</div>
}
```

- [ ] **Step 2: 实现 index.ts**

```ts
export { default as TtsScriptTab } from './TtsScriptTab'
```

- [ ] **Step 3: 验证 build + lint:size**

Run: `cd app && pnpm build && pnpm lint:size`
Expected: 通过（TtsScriptTab ≤300 行）。

- [ ] **Step 4: Commit**

```bash
git add app/src/features/tts-script-editor/TtsScriptTab.tsx app/src/features/tts-script-editor/index.ts
git commit -m "新增 TtsScriptTab：按卡型装配各 TTS 配置段"
```

---

## Task 16: 接入 GroupedFieldTabs + cardEditor.groups.tts i18n

**Files:**
- Modify: `app/src/features/card-form/GroupedFieldTabs.tsx`
- Modify: `app/src/shared/i18n/zh/cardEditor.ts:218-227`
- Modify: `app/src/shared/i18n/en/cardEditor.ts:195-204`

- [ ] **Step 1: zh cardEditor 加 tts 标题**

把 `app/src/shared/i18n/zh/cardEditor.ts` 的 `groups` 块（约 218-227 行）中 `info: '卡牌信息',` 行后新增一行：

```ts
    info: '卡牌信息',
    tts: '📢 TTS脚本',
    other: '其他'
```

- [ ] **Step 2: en cardEditor 加 tts 标题**

把 `app/src/shared/i18n/en/cardEditor.ts` 的 `groups` 块（约 195-204 行）中 `info: 'Card Info',` 行后新增一行：

```ts
    info: 'Card Info',
    tts: 'TTS Script',
    other: 'Other'
```

- [ ] **Step 3: GroupedFieldTabs 挂入 TTS Tab**

在 `app/src/features/card-form/GroupedFieldTabs.tsx`：

顶部 import 区加：

```tsx
import { TtsScriptTab } from '../tts-script-editor'
```

在「信息」组 `items.push({...})`（约 66-79 行）之后、`const keys = ...` 之前，新增：

```tsx
  // 「TTS脚本」组恒置末尾（信息组之后）：所有卡型可见
  items.push({
    key: 'tts',
    label: t('cardEditor.groups.tts', '📢 TTS脚本'),
    children: <TtsScriptTab />,
  })
```

- [ ] **Step 4: 验证 build + lint:size + test**

Run: `cd app && pnpm build && pnpm lint:size && pnpm test`
Expected: 全部通过。

- [ ] **Step 5: 验证无新增 eslint 错误**

Run: `cd app && pnpm lint 2>&1 | tail -20`
Expected: 错误数不超过基线 7 个；新建/触改文件（`tts-script-editor/*`、`GroupedFieldTabs.tsx`、两个 cardEditor i18n）不在错误列表中。若出现新错误，修复后重跑。

- [ ] **Step 6: Commit**

```bash
git add app/src/features/card-form/GroupedFieldTabs.tsx app/src/shared/i18n/zh/cardEditor.ts app/src/shared/i18n/en/cardEditor.ts
git commit -m "接入 TTS脚本 Tab：GroupedFieldTabs + groups.tts 文案"
```

---

## Task 17: 出口红线验证与记录

**Files:**
- Modify: `docs/superpowers/plans/2026-06-13-phase3a-tts-script-editor.md`（追加验证记录）

- [ ] **Step 1: 全门禁验证**

Run: `cd app && pnpm build && pnpm lint:size && pnpm test`
Expected: 三者全绿。记录 `pnpm test` 的用例数（应含 ttsConfig/ttsSections/ttsOptions 新增用例 + 既有 18 个）。

- [ ] **Step 2: 零渲染引擎影响验证**

Run: `git diff --name-only master...HEAD`
Expected: 仅前端文件（`app/src/...`、`docs/...`），不含任何 `.rs`/`src-tauri/`/`crates/`/字体文件。把输出贴入记录。

- [ ] **Step 3: 运行时 dev 自验**

Run（项目根目录）: `app/node_modules/.bin/tauri dev`
逐一打开 调查员 / 支援卡 / 地点卡 / 定制卡 / 调查员小卡 各一张，确认：
- 「📢 TTS脚本」Tab 出现，各段按卡型正确显隐（调查员有属性/阶段按钮/签名卡且无封印；支援卡有封印；地点卡有地点图标；定制卡只有绑定+升级坐标+预览；小卡只有绑定+预览）。
- 编辑任一段后，`tts_config` 写入（可在 JSON 查看或保存后复查）。
- GMNotes 预览随编辑实时刷新；复制按钮可用。
- 控制台无报错（尤其无 `<form>` 嵌套告警）。
记录观察结果。

- [ ] **Step 4: parity 抽查**

拿原 App 生成的一张已知调查员卡的 `tts_config` 结构，对照本编辑器对同类卡产出的字段（investigator/signatures/phaseButtonConfig 等）核对键名一致。记录结论。

- [ ] **Step 5: 追加验证记录并提交**

在本计划文件末尾追加「## 阶段出口验证记录」小节，填入 Step 1-4 的实际输出/结论。

```bash
git add docs/superpowers/plans/2026-06-13-phase3a-tts-script-editor.md
git commit -m "阶段三-A 完成：TTS 脚本编辑器出口验证记录"
```

- [ ] **Step 6: 收尾**

进入 `superpowers:finishing-a-development-branch` 决定合并方式（沿用 Phase 1/2：合并回 master）。

---

## 自检备注（写计划时已核对）

- **Spec 覆盖**：tts_config 契约→Task2 类型 + 各段组件；段映射→Task3；选项→Task4；预览→Task5/6；各段→Task6-14；装配→Task15；接入+i18n→Task16；测试/红线→Task2-4 单测 + Task17。BindCardField 上移→Task1。✅ 无遗漏。
- **类型一致**：`TtsConfig`/`LocationCfg`/`PhaseButton`/`EntryToken`/`SignatureEntry`/`InvestigatorCfg`/`SealCfg` 定义于 Task2，后续 Task 一致引用；`visibleSections`/`SectionKey`（Task3）；`patchTtsConfig`/`getTtsConfig`/`randomScriptId`（Task2）；`typeOptionsForToken`/各选项常量（Task4）。`updateCard`/`previewBoxPosition`/`currentSide` 均来自现有 store。
- **无占位符**：各步均含完整代码或精确命令与预期。

---

## 阶段出口验证记录（2026-06-13）

### Step 1：全门禁（自动）✅

- `pnpm build`（tsc -b + vite）：通过，`✓ built`，无 TS 报错。
- `pnpm lint:size`：通过，「文件行数检查通过（≤300 行）」。
- `pnpm test`：**8 个测试文件 / 35 个用例全通过**（既有 18 + 本阶段新增 17：ttsConfig 5 + ttsSections 7 + ttsOptions 5）。
- `pnpm lint`：总计 **7 个错误**，与基线一致；触改文件（`tts-script-editor/*`、`GroupedFieldTabs.tsx`、两个 `cardEditor.ts`）**无任何报错**。
  - 实现期 `useTtsScripts.ts` 曾因 React 19 新规 `react-hooks/set-state-in-effect` 触发 1 处新错误（effect 体内同步 `setState`）；已修复：`loading` 置位移入 debounce 定时器（异步），`!card` 重置加单行 disable 注释（属外部状态对齐，非级联渲染）。修复后回到 7 基线。

### Step 2：零渲染引擎影响（自动）✅

`git diff --name-only master...HEAD` 共 26 个文件，**全部为前端**（`app/src/...` 与本计划文档），**不含**任何 `.rs` / `src-tauri/` / `crates/` / 字体文件。grep 红线模式无命中，结论：零渲染引擎影响。

### i18n 键解析（自动）✅

`ttsScriptEditor` 命名空间（zh/en）已存在并在 i18n index 注册；逐一核对各段组件引用的键（scriptId / entryTokens / gameStart / basicConfig / investigator.* / location.* / preview.* / custom.bind / mini.bind / seal.* / options.* / messages.*）均在 zh 命名空间中存在，无静默回落到默认串。

### Step 3：运行时 dev 自验（待用户）⏳

需在项目根目录运行 `app/node_modules/.bin/tauri dev`，逐一打开 调查员 / 支援卡 / 地点卡 / 定制卡 / 调查员小卡 各一张，确认：
- 「📢 TTS脚本」Tab 出现，各段按卡型正确显隐（调查员：属性/阶段按钮/签名卡，无封印；支援卡：封印；地点卡：地点图标 + 封印；定制卡：仅绑定 + 升级坐标 + 预览；小卡：仅绑定 + 预览）。
- 编辑任一段后 `tts_config` 根级写入（保存后复查 JSON）。
- GMNotes 预览随编辑实时刷新（300ms debounce）；复制按钮可用。
- 控制台无报错（尤其无 `<form>` 嵌套告警）。

### Step 4：parity 抽查（待用户，随 Step 3 一并核对）⏳

对照原 App 生成的同类调查员卡 `tts_config` 结构，核对 investigator / signatures / phaseButtonConfig 等键名一致。
