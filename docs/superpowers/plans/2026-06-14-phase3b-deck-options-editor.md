# 阶段三-B 牌库选项编辑器 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 为调查员卡新增「🎯 牌组选项」Tab，以结构化 UI 编辑根级 `deck_options`，产出对齐 arkham.build 消费契约的 ArkhamDB 原生格式。

**Architecture:** 镜像阶段三-A（TTS 编辑器）的 feature 架构。新建 `app/src/features/deck-options-editor/`：纯函数 helper（`deckOptions.ts`）+ 码表/选择工具（`deckOptionsOptions.ts`）做单测；纯受控 section 组件组合进 `OptionCard`→`OptionList`→`DeckOptionsTab`；`DeckOptionsTab` 经 `updateCard({ deck_options })` 根级写入。仅当 `sideData.type === '调查员'` 时挂入 `GroupedFieldTabs`。纯前端，不碰渲染管线。

**Tech Stack:** React 19 + TypeScript + Ant Design 6 + Zustand + i18next + Vite + vitest。

**门禁（每个 Task 完成需保持）：** `pnpm build` 绿、`pnpm lint:size` 绿（每文件 ≤300 行）、`pnpm test` 绿、触改文件无新增 eslint 错误（基线 7 个不动）、`git diff --name-only master...HEAD` 不含 `.rs`/`src-tauri/`/`crates/`/字体文件。

**约定：** 命令在仓库根 `/Users/xziying/project/arkham/arkham-workshop` 执行。所有注释、commit 用中文。helper 硬不变量：增删改一律 `{ ...existing, ...patch }`，永不从零重建选项，冷门字段（`tag`/`buildql_query`/`virtual`/`error`）天然往返不丢。

---

### Task 1: deckOptions.ts —— 类型与不可变 helper（TDD）

**Files:**
- Create: `app/src/features/deck-options-editor/deckOptions.ts`
- Test: `app/src/features/deck-options-editor/deckOptions.test.ts`

- [ ] **Step 1: 写失败测试**

创建 `app/src/features/deck-options-editor/deckOptions.test.ts`：

```ts
import { describe, it, expect } from 'vitest'
import {
  getDeckOptions,
  addOption,
  removeOption,
  moveOption,
  patchOption,
  type DeckOption,
} from './deckOptions'

describe('getDeckOptions', () => {
  it('无 deck_options 返回空数组', () => {
    expect(getDeckOptions(null)).toEqual([])
    expect(getDeckOptions({})).toEqual([])
  })
  it('已有数组原样返回（同引用，不可变）', () => {
    const arr = [{ id: 'a' }]
    expect(getDeckOptions({ deck_options: arr })).toBe(arr)
  })
})

describe('addOption', () => {
  it('追加空白选项并返回新数组，不改原数组', () => {
    const list: DeckOption[] = [{ id: 'a' }]
    const next = addOption(list)
    expect(next).toHaveLength(2)
    expect(next[1]).toEqual({})
    expect(list).toHaveLength(1)
  })
})

describe('removeOption', () => {
  it('删除指定项，不改原数组', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(removeOption(list, 0)).toEqual([{ id: 'b' }])
    expect(list).toHaveLength(2)
  })
})

describe('moveOption', () => {
  it('下移交换相邻项', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 0, 1)).toEqual([{ id: 'b' }, { id: 'a' }])
  })
  it('首项上移为 no-op（返回原引用）', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 0, -1)).toBe(list)
  })
  it('末项下移为 no-op（返回原引用）', () => {
    const list: DeckOption[] = [{ id: 'a' }, { id: 'b' }]
    expect(moveOption(list, 1, 1)).toBe(list)
  })
})

describe('patchOption', () => {
  it('仅目标项浅合并，其余引用不变，原对象不改', () => {
    const a = { id: 'a' }
    const b = { id: 'b' }
    const next = patchOption([a, b], 0, { name: 'A' })
    expect(next[0]).toEqual({ id: 'a', name: 'A' })
    expect(next[1]).toBe(b)
    expect(a).toEqual({ id: 'a' })
  })
  it('非破坏式往返：保留无 UI 的冷门字段', () => {
    const list: DeckOption[] = [{ id: 'a', tag: ['st'], buildql_query: 'x' }]
    const next = patchOption(list, 0, { name: 'A' })
    expect(next[0]).toEqual({ id: 'a', name: 'A', tag: ['st'], buildql_query: 'x' })
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test -- deck-options-editor/deckOptions`
Expected: FAIL，报 `Failed to resolve import './deckOptions'` 或函数未定义。

- [ ] **Step 3: 写最小实现**

创建 `app/src/features/deck-options-editor/deckOptions.ts`：

```ts
// 牌库选项读写：deck_options 为调查员卡根级数组，统一经此处不可变 helper 修改。
// 硬不变量：增删改一律 { ...existing, ...patch }，永不从零重建选项，
// 故 tag/buildql_query/virtual/error 等无 UI 的冷门字段编辑时天然原样往返、不丢失。
import type { CardData } from '../../shared/store/workspace'

/** option_select 子项（高级属性选择，对齐 arkham.build OptionSelectSchema） */
export interface OptionSelectItem {
  id: string
  name: string
  type?: string[]
  trait?: string[]
  level?: { min: number; max: number }
  size?: number
  buildql_query?: string
}

/** 单条牌库构筑选项，对齐 arkham.build DeckOptionSchema */
export interface DeckOption {
  id?: string
  name?: string
  // 基础过滤
  type?: string[]
  faction?: string[]
  trait?: string[]
  slot?: string[]
  uses?: string[]
  // 文本匹配（两个独立数组）
  text?: string[]
  text_exact?: string[]
  // 等级
  level?: { min: number; max: number }
  base_level?: { min: number; max: number }
  // 数量 / 永久性
  limit?: number
  not?: boolean
  permanent?: boolean
  // 高级规则
  atleast?: { factions?: number; types?: number; traits?: number; min: number }
  // 选择机制（互斥三选一）
  faction_select?: string[]
  deck_size_select?: string[]
  option_select?: OptionSelectItem[]
  // 冷门字段：无 UI，patch 时原样保留
  tag?: string[]
  buildql_query?: string
  virtual?: boolean
  error?: string
}

/** 读卡牌根级 deck_options；非数组（含缺省）返回空数组；已有数组原样返回 */
export function getDeckOptions(card: CardData | null): DeckOption[] {
  const raw = card?.deck_options
  return Array.isArray(raw) ? (raw as DeckOption[]) : []
}

/** 追加一个空白选项；返回新数组 */
export function addOption(list: DeckOption[]): DeckOption[] {
  return [...list, {}]
}

/** 删除 idx 处选项；返回新数组 */
export function removeOption(list: DeckOption[], idx: number): DeckOption[] {
  return list.filter((_, i) => i !== idx)
}

/** 移动 idx 处选项（dir=-1 上移 / dir=1 下移）；越界为 no-op，返回原引用 */
export function moveOption(list: DeckOption[], idx: number, dir: -1 | 1): DeckOption[] {
  const target = idx + dir
  if (target < 0 || target >= list.length) return list
  const next = [...list]
  const tmp = next[idx]
  next[idx] = next[target]
  next[target] = tmp
  return next
}

/** 浅合并补丁到 idx 处选项；永不从零重建，保留未知字段；返回新数组 */
export function patchOption(
  list: DeckOption[],
  idx: number,
  patch: Partial<DeckOption>,
): DeckOption[] {
  return list.map((opt, i) => (i === idx ? { ...opt, ...patch } : opt))
}
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test -- deck-options-editor/deckOptions`
Expected: PASS（5 个 describe 全绿）。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/deck-options-editor/deckOptions.ts app/src/features/deck-options-editor/deckOptions.test.ts
git commit -m "新增牌库选项 deckOptions 类型与不可变 helper + 单测"
```

---

### Task 2: deckOptionsOptions.ts —— 码表与选择机制工具（TDD）

**Files:**
- Create: `app/src/features/deck-options-editor/deckOptionsOptions.ts`
- Test: `app/src/features/deck-options-editor/deckOptionsOptions.test.ts`

- [ ] **Step 1: 写失败测试**

创建 `app/src/features/deck-options-editor/deckOptionsOptions.test.ts`：

```ts
import { describe, it, expect } from 'vitest'
import zh from '../../shared/i18n/zh/deckOptionEditor'
import {
  typeOptions,
  factionOptions,
  slotOptions,
  usesOptions,
  deckSizeOptions,
  atLeastConditionOptions,
  detectSelection,
  selectionPatch,
  type I18nOption,
} from './deckOptionsOptions'

/** 按点路径解析 zh 文案；i18nKey 形如 'deckOptionEditor.xxx.yyy' */
function resolve(key: string): unknown {
  const path = key.replace(/^deckOptionEditor\./, '').split('.')
  return path.reduce<unknown>(
    (acc, k) => (acc && typeof acc === 'object' ? (acc as Record<string, unknown>)[k] : undefined),
    zh,
  )
}

const tables: [string, I18nOption[]][] = [
  ['typeOptions', typeOptions],
  ['factionOptions', factionOptions],
  ['slotOptions', slotOptions],
  ['usesOptions', usesOptions],
  ['deckSizeOptions', deckSizeOptions],
  ['atLeastConditionOptions', atLeastConditionOptions],
]

describe('码表', () => {
  it.each(tables)('%s 非空', (_name, table) => {
    expect(table.length).toBeGreaterThan(0)
  })
  it.each(tables)('%s 的 i18nKey 均能解析到 zh 文案', (_name, table) => {
    for (const o of table) {
      expect(resolve(o.i18nKey), o.i18nKey).toBeTruthy()
    }
  })
  it('deckSizeOptions 值为字符串', () => {
    for (const o of deckSizeOptions) expect(typeof o.value).toBe('string')
  })
})

describe('detectSelection', () => {
  it('按互斥键探测机制', () => {
    expect(detectSelection({})).toBe('none')
    expect(detectSelection({ faction_select: ['guardian'] })).toBe('faction')
    expect(detectSelection({ deck_size_select: ['30'] })).toBe('deckSize')
    expect(detectSelection({ option_select: [{ id: 'a', name: 'A' }] })).toBe('option')
  })
})

describe('selectionPatch', () => {
  it('切换机制：目标键置空数组、其余置 undefined', () => {
    expect(selectionPatch('faction')).toEqual({
      faction_select: [],
      deck_size_select: undefined,
      option_select: undefined,
    })
    expect(selectionPatch('none')).toEqual({
      faction_select: undefined,
      deck_size_select: undefined,
      option_select: undefined,
    })
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test -- deck-options-editor/deckOptionsOptions`
Expected: FAIL，报 `Failed to resolve import './deckOptionsOptions'`。

- [ ] **Step 3: 写最小实现**

创建 `app/src/features/deck-options-editor/deckOptionsOptions.ts`：

```ts
// 牌库选项编辑器码表（纯数据）与选择机制工具（纯函数）。
// 取值均为小写 i18n 码，与 deckOptionEditor 命名空间一致，亦即 arkham.build 消费的 ArkhamDB 原生码。
import type { DeckOption } from './deckOptions'

/** {value, i18nKey} 选项：组件映射为 antd {value, label:t(i18nKey)} */
export interface I18nOption {
  value: string
  i18nKey: string
}

/** 卡牌类型 */
export const typeOptions: I18nOption[] = [
  { value: 'asset', i18nKey: 'deckOptionEditor.cardTypes.asset' },
  { value: 'event', i18nKey: 'deckOptionEditor.cardTypes.event' },
  { value: 'skill', i18nKey: 'deckOptionEditor.cardTypes.skill' },
]

/** 职阶 */
export const factionOptions: I18nOption[] = [
  { value: 'guardian', i18nKey: 'deckOptionEditor.factions.guardian' },
  { value: 'seeker', i18nKey: 'deckOptionEditor.factions.seeker' },
  { value: 'rogue', i18nKey: 'deckOptionEditor.factions.rogue' },
  { value: 'mystic', i18nKey: 'deckOptionEditor.factions.mystic' },
  { value: 'survivor', i18nKey: 'deckOptionEditor.factions.survivor' },
  { value: 'neutral', i18nKey: 'deckOptionEditor.factions.neutral' },
]

/** 槽位 */
export const slotOptions: I18nOption[] = [
  { value: 'hand', i18nKey: 'deckOptionEditor.slotOptions.hand' },
  { value: 'arcane', i18nKey: 'deckOptionEditor.slotOptions.arcane' },
  { value: 'accessory', i18nKey: 'deckOptionEditor.slotOptions.accessory' },
  { value: 'body', i18nKey: 'deckOptionEditor.slotOptions.body' },
  { value: 'ally', i18nKey: 'deckOptionEditor.slotOptions.ally' },
  { value: 'tarot', i18nKey: 'deckOptionEditor.slotOptions.tarot' },
  { value: 'sanity', i18nKey: 'deckOptionEditor.slotOptions.sanity' },
  { value: 'health', i18nKey: 'deckOptionEditor.slotOptions.health' },
]

/** 使用标记 */
export const usesOptions: I18nOption[] = [
  { value: 'charge', i18nKey: 'deckOptionEditor.usesOptions.charge' },
  { value: 'ammo', i18nKey: 'deckOptionEditor.usesOptions.ammo' },
  { value: 'supply', i18nKey: 'deckOptionEditor.usesOptions.supply' },
  { value: 'secret', i18nKey: 'deckOptionEditor.usesOptions.secret' },
  { value: 'resource', i18nKey: 'deckOptionEditor.usesOptions.resource' },
  { value: 'evidence', i18nKey: 'deckOptionEditor.usesOptions.evidence' },
  { value: 'offering', i18nKey: 'deckOptionEditor.usesOptions.offering' },
]

/** 牌库大小（值为字符串，对齐 arkham.build deck_size_select: string[]） */
export const deckSizeOptions: I18nOption[] = [
  { value: '20', i18nKey: 'deckOptionEditor.deckSizes.20' },
  { value: '25', i18nKey: 'deckOptionEditor.deckSizes.25' },
  { value: '30', i18nKey: 'deckOptionEditor.deckSizes.30' },
  { value: '35', i18nKey: 'deckOptionEditor.deckSizes.35' },
  { value: '40', i18nKey: 'deckOptionEditor.deckSizes.40' },
  { value: '50', i18nKey: 'deckOptionEditor.deckSizes.50' },
]

/** atleast 条件类型计数项 */
export const atLeastConditionOptions: I18nOption[] = [
  { value: 'factions', i18nKey: 'deckOptionEditor.factionCount' },
  { value: 'types', i18nKey: 'deckOptionEditor.typeCount' },
  { value: 'traits', i18nKey: 'deckOptionEditor.traitCount' },
]

/** 选择机制种类 */
export type SelectionKind = 'none' | 'faction' | 'deckSize' | 'option'

/** 从选项探测当前选择机制（faction_select/deck_size_select/option_select 互斥） */
export function detectSelection(opt: DeckOption): SelectionKind {
  if (opt.faction_select) return 'faction'
  if (opt.deck_size_select) return 'deckSize'
  if (opt.option_select) return 'option'
  return 'none'
}

/** 切换机制：目标键置空数组、其余两键置 undefined（序列化时省略） */
export function selectionPatch(kind: SelectionKind): Partial<DeckOption> {
  return {
    faction_select: kind === 'faction' ? [] : undefined,
    deck_size_select: kind === 'deckSize' ? [] : undefined,
    option_select: kind === 'option' ? [] : undefined,
  }
}
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test -- deck-options-editor/deckOptionsOptions`
Expected: PASS。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/deck-options-editor/deckOptionsOptions.ts app/src/features/deck-options-editor/deckOptionsOptions.test.ts
git commit -m "新增牌库选项码表与选择机制工具 + 单测"
```

---

### Task 3: i18n 补键 —— deckOptionEditor 新键 + cardEditor.groups.deckOptions

**Files:**
- Modify: `app/src/shared/i18n/zh/deckOptionEditor.ts`
- Modify: `app/src/shared/i18n/en/deckOptionEditor.ts`
- Modify: `app/src/shared/i18n/zh/cardEditor.ts`
- Modify: `app/src/shared/i18n/en/cardEditor.ts`

- [ ] **Step 1: zh/deckOptionEditor.ts 补 baseLevel/permanent/traitCount**

在 `app/src/shared/i18n/zh/deckOptionEditor.ts` 中，把 `maxLevel: '最高等级',` 这行替换为：

```ts
  maxLevel: '最高等级',
  baseLevel: '基础等级范围',
  enableLevel: '启用等级范围',
  enableBaseLevel: '启用基础等级范围',
```

把 `limitPlaceholder: '最大选择数量',` 这行替换为：

```ts
  limitPlaceholder: '最大选择数量',
  permanent: '永久性',
  permanentAny: '不限',
  permanentRequired: '必须永久',
  permanentForbidden: '禁止永久',
```

把 `typeCount: '类型',` 这行替换为：

```ts
  typeCount: '类型',
  traitCount: '特性',
```

- [ ] **Step 2: en/deckOptionEditor.ts 补对应英文键**

在 `app/src/shared/i18n/en/deckOptionEditor.ts` 中，把 `maxLevel: 'Max level',` 替换为：

```ts
  maxLevel: 'Max level',
  baseLevel: 'Base level range',
  enableLevel: 'Enable level range',
  enableBaseLevel: 'Enable base level range',
```

把 `limitPlaceholder: 'Maximum selection count',` 替换为：

```ts
  limitPlaceholder: 'Maximum selection count',
  permanent: 'Permanent',
  permanentAny: 'Any',
  permanentRequired: 'Must be permanent',
  permanentForbidden: 'Cannot be permanent',
```

把 `typeCount: 'Type',` 替换为：

```ts
  typeCount: 'Type',
  traitCount: 'Trait',
```

- [ ] **Step 3: cardEditor.groups 补 deckOptions（zh + en）**

在 `app/src/shared/i18n/zh/cardEditor.ts` 中，把 `tts: '📢 TTS脚本',` 替换为：

```ts
    tts: '📢 TTS脚本',
    deckOptions: '🎯 牌组选项',
```

在 `app/src/shared/i18n/en/cardEditor.ts` 中，把 `tts: 'TTS Script',` 替换为：

```ts
    tts: 'TTS Script',
    deckOptions: 'Deck Options',
```

- [ ] **Step 4: 跑 Task 2 测试确认新键可解析**

Run: `pnpm test -- deck-options-editor/deckOptionsOptions`
Expected: PASS（码表 i18nKey 解析仍全绿；本步未引入新表键，但确认 zh 文件无语法错误）。

Run: `pnpm build`
Expected: tsc + vite 成功。

- [ ] **Step 5: 提交**

```bash
git add app/src/shared/i18n/zh/deckOptionEditor.ts app/src/shared/i18n/en/deckOptionEditor.ts app/src/shared/i18n/zh/cardEditor.ts app/src/shared/i18n/en/cardEditor.ts
git commit -m "补牌库选项 i18n 键（baseLevel/permanent/traitCount）与牌组选项分组标题"
```

---

### Task 4: BasicFilters 段 —— 类型/职阶/特性/槽位/使用标记

**Files:**
- Create: `app/src/features/deck-options-editor/sections/BasicFilters.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/sections/BasicFilters.tsx`：

```tsx
// 基础过滤段：type/faction/slot/uses 多选 + trait 标签输入；任一为空则省略对应键
import { Card, Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import { typeOptions, factionOptions, slotOptions, usesOptions } from '../deckOptionsOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function BasicFilters({ value, onChange }: Props) {
  const { t } = useTranslation()
  const typeOpts = typeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const factionOpts = factionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const slotOpts = slotOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const usesOpts = usesOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.basicFilters')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.cardType')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectCardTypes')}
            options={typeOpts}
            value={value.type ?? []}
            onChange={(v: string[]) => onChange({ type: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.faction')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectFactions')}
            options={factionOpts}
            value={value.faction ?? []}
            onChange={(v: string[]) => onChange({ faction: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.traits')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addTrait')}
            value={value.trait ?? []}
            onChange={(v: string[]) => onChange({ trait: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.slots')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectSlots')}
            options={slotOpts}
            value={value.slot ?? []}
            onChange={(v: string[]) => onChange({ slot: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.uses')} style={{ marginBottom: 8 }}>
          <Select
            mode="multiple"
            allowClear
            placeholder={t('deckOptionEditor.selectUses')}
            options={usesOpts}
            value={value.uses ?? []}
            onChange={(v: string[]) => onChange({ uses: v.length ? v : undefined })}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功（该组件此时未被引用，仅验证类型）。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/sections/BasicFilters.tsx
git commit -m "新增牌库选项 BasicFilters 段"
```

---

### Task 5: TextMatch 段 —— 文本包含 / 精确匹配（两独立数组）

**Files:**
- Create: `app/src/features/deck-options-editor/sections/TextMatch.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/sections/TextMatch.tsx`：

```tsx
// 文本匹配段：text[]（包含）与 text_exact[]（精确）两个独立数组，原样存储，不做编码
import { Card, Form, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function TextMatch({ value, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <Card size="small" title={t('deckOptionEditor.textMatch')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.textContains')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addText')}
            value={value.text ?? []}
            onChange={(v: string[]) => onChange({ text: v.length ? v : undefined })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.textExact')} style={{ marginBottom: 8 }}>
          <Select
            mode="tags"
            allowClear
            placeholder={t('deckOptionEditor.addExactText')}
            value={value.text_exact ?? []}
            onChange={(v: string[]) => onChange({ text_exact: v.length ? v : undefined })}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/sections/TextMatch.tsx
git commit -m "新增牌库选项 TextMatch 段"
```

---

### Task 6: LevelRange 段 —— level / base_level 各带启用开关

**Files:**
- Create: `app/src/features/deck-options-editor/sections/LevelRange.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/sections/LevelRange.tsx`：

```tsx
// 等级段：level 与 base_level 各由启用开关控制；关闭则省略键，开启默认 0-5
import { Card, Form, InputNumber, Space, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

type Range = { min: number; max: number }

export default function LevelRange({ value, onChange }: Props) {
  const { t } = useTranslation()

  const row = (label: string, range: Range | undefined, onSet: (r: Range | undefined) => void) => (
    <div style={{ marginBottom: 8 }}>
      <Form.Item label={label} style={{ marginBottom: 4 }}>
        <Switch checked={Boolean(range)} onChange={(on) => onSet(on ? { min: 0, max: 5 } : undefined)} />
      </Form.Item>
      {range && (
        <Space>
          <InputNumber
            min={0}
            max={10}
            addonBefore={t('deckOptionEditor.minLevel')}
            value={range.min}
            onChange={(v) => onSet({ min: v ?? 0, max: range.max })}
          />
          <InputNumber
            min={0}
            max={10}
            addonBefore={t('deckOptionEditor.maxLevel')}
            value={range.max}
            onChange={(v) => onSet({ min: range.min, max: v ?? 0 })}
          />
        </Space>
      )}
    </div>
  )

  return (
    <Card size="small" title={t('deckOptionEditor.levelSystem')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        {row(t('deckOptionEditor.enableLevel'), value.level, (r) => onChange({ level: r }))}
        {row(t('deckOptionEditor.enableBaseLevel'), value.base_level, (r) => onChange({ base_level: r }))}
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/sections/LevelRange.tsx
git commit -m "新增牌库选项 LevelRange 段"
```

---

### Task 7: QuantityLimit 段 —— 数量限制 + permanent 三态

**Files:**
- Create: `app/src/features/deck-options-editor/sections/QuantityLimit.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/sections/QuantityLimit.tsx`：

```tsx
// 数量段：limit（空则省略）+ permanent 三态（不限⇒省略 / 必须永久⇒true / 禁止永久⇒false）
import { Card, Form, InputNumber, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

/** permanent 布尔三态 ↔ select 字符串值 */
function permToValue(p: boolean | undefined): string {
  if (p === true) return 'required'
  if (p === false) return 'forbidden'
  return 'any'
}

export default function QuantityLimit({ value, onChange }: Props) {
  const { t } = useTranslation()
  const onPerm = (v: string) =>
    onChange({ permanent: v === 'required' ? true : v === 'forbidden' ? false : undefined })

  return (
    <Card size="small" title={t('deckOptionEditor.quantityLimit')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.limit')} style={{ marginBottom: 8 }}>
          <InputNumber
            min={0}
            style={{ width: 180 }}
            placeholder={t('deckOptionEditor.limitPlaceholder')}
            value={value.limit ?? null}
            onChange={(v) => onChange({ limit: v == null ? undefined : v })}
          />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.permanent')} style={{ marginBottom: 8 }}>
          <Select
            style={{ width: 200 }}
            value={permToValue(value.permanent)}
            onChange={onPerm}
            options={[
              { value: 'any', label: t('deckOptionEditor.permanentAny') },
              { value: 'required', label: t('deckOptionEditor.permanentRequired') },
              { value: 'forbidden', label: t('deckOptionEditor.permanentForbidden') },
            ]}
          />
        </Form.Item>
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/sections/QuantityLimit.tsx
git commit -m "新增牌库选项 QuantityLimit 段"
```

---

### Task 8: AdvancedRules 段 —— not + atleast{factions/types/traits, min}

**Files:**
- Create: `app/src/features/deck-options-editor/sections/AdvancedRules.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/sections/AdvancedRules.tsx`：

```tsx
// 高级规则段：not 开关（true 才写）+ atleast（启用后选条件类型计数 + min）
import { Card, Form, InputNumber, Select, Space, Switch } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import { atLeastConditionOptions } from '../deckOptionsOptions'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

type Atleast = NonNullable<DeckOption['atleast']>
type CountKey = 'factions' | 'types' | 'traits'

export default function AdvancedRules({ value, onChange }: Props) {
  const { t } = useTranslation()
  const atleast = value.atleast
  const activeTypes: CountKey[] = atleast
    ? (['factions', 'types', 'traits'] as CountKey[]).filter((k) => atleast[k] != null)
    : []

  const toggleAtleast = (on: boolean) =>
    onChange({ atleast: on ? { types: 1, min: 1 } : undefined })

  const setTypes = (keys: string[]) => {
    if (!atleast) return
    const next: Atleast = { min: atleast.min }
    if (keys.includes('factions')) next.factions = atleast.factions ?? 1
    if (keys.includes('types')) next.types = atleast.types ?? 1
    if (keys.includes('traits')) next.traits = atleast.traits ?? 1
    onChange({ atleast: next })
  }

  const setCount = (key: CountKey, v: number) => {
    if (!atleast) return
    const next: Atleast = { ...atleast }
    next[key] = v
    onChange({ atleast: next })
  }

  const setMin = (v: number) => {
    if (!atleast) return
    onChange({ atleast: { ...atleast, min: v } })
  }

  const condOpts = atLeastConditionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.advancedRules')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item label={t('deckOptionEditor.not')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(value.not)} onChange={(on) => onChange({ not: on ? true : undefined })} />
        </Form.Item>
        <Form.Item label={t('deckOptionEditor.atLeast')} style={{ marginBottom: 8 }}>
          <Switch checked={Boolean(atleast)} onChange={toggleAtleast} />
        </Form.Item>
        {atleast && (
          <>
            <Form.Item label={t('deckOptionEditor.conditionType')} style={{ marginBottom: 8 }}>
              <Select mode="multiple" value={activeTypes} onChange={setTypes} options={condOpts} />
            </Form.Item>
            <Space wrap>
              {atleast.factions != null && (
                <InputNumber
                  min={1}
                  addonBefore={t('deckOptionEditor.factionCount')}
                  value={atleast.factions}
                  onChange={(v) => setCount('factions', v ?? 1)}
                />
              )}
              {atleast.types != null && (
                <InputNumber
                  min={1}
                  addonBefore={t('deckOptionEditor.typeCount')}
                  value={atleast.types}
                  onChange={(v) => setCount('types', v ?? 1)}
                />
              )}
              {atleast.traits != null && (
                <InputNumber
                  min={1}
                  addonBefore={t('deckOptionEditor.traitCount')}
                  value={atleast.traits}
                  onChange={(v) => setCount('traits', v ?? 1)}
                />
              )}
              <InputNumber
                min={1}
                addonBefore={t('deckOptionEditor.minCount')}
                value={atleast.min}
                onChange={(v) => setMin(v ?? 1)}
              />
            </Space>
          </>
        )}
      </Form>
    </Card>
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/sections/AdvancedRules.tsx
git commit -m "新增牌库选项 AdvancedRules 段"
```

---

### Task 9: OptionalAttributes + SelectionMechanism 段

**Files:**
- Create: `app/src/features/deck-options-editor/sections/OptionalAttributes.tsx`
- Create: `app/src/features/deck-options-editor/sections/SelectionMechanism.tsx`

- [ ] **Step 1: 写 OptionalAttributes（option_select 子项列表）**

创建 `app/src/features/deck-options-editor/sections/OptionalAttributes.tsx`：

```tsx
// 高级属性选择子项列表：每项编辑 id/name/type/trait/size/level；可增删
import { Button, Card, Form, Input, InputNumber, Select, Space, Switch } from 'antd'
import { DeleteOutlined, PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { OptionSelectItem } from '../deckOptions'
import { typeOptions } from '../deckOptionsOptions'

interface Props {
  value: OptionSelectItem[]
  onChange: (items: OptionSelectItem[]) => void
}

export default function OptionalAttributes({ value, onChange }: Props) {
  const { t } = useTranslation()
  const items = value ?? []
  const typeOpts = typeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  const update = (idx: number, patch: Partial<OptionSelectItem>) =>
    onChange(items.map((it, i) => (i === idx ? { ...it, ...patch } : it)))
  const add = () => onChange([...items, { id: '', name: '' }])
  const remove = (idx: number) => onChange(items.filter((_, i) => i !== idx))

  return (
    <Card size="small" title={t('deckOptionEditor.optionalAttributes')} style={{ marginBottom: 12 }}>
      <Space direction="vertical" size={8} style={{ width: '100%' }}>
        {items.length === 0 && <span>{t('deckOptionEditor.noOptionalAttributes')}</span>}
        {items.map((it, idx) => (
          <Card
            key={idx}
            size="small"
            type="inner"
            extra={<Button danger size="small" icon={<DeleteOutlined />} onClick={() => remove(idx)} />}
          >
            <Form layout="vertical" size="small">
              <Space wrap align="end">
                <Form.Item label={t('deckOptionEditor.itemId')} style={{ marginBottom: 8 }}>
                  <Input style={{ width: 120 }} value={it.id} onChange={(e) => update(idx, { id: e.target.value })} />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.itemNameRequired')} style={{ marginBottom: 8 }}>
                  <Input style={{ width: 160 }} value={it.name} onChange={(e) => update(idx, { name: e.target.value })} />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.cardType')} style={{ marginBottom: 8 }}>
                  <Select
                    mode="multiple"
                    allowClear
                    style={{ minWidth: 160 }}
                    options={typeOpts}
                    value={it.type ?? []}
                    onChange={(v: string[]) => update(idx, { type: v.length ? v : undefined })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.traits')} style={{ marginBottom: 8 }}>
                  <Select
                    mode="tags"
                    allowClear
                    style={{ minWidth: 160 }}
                    value={it.trait ?? []}
                    onChange={(v: string[]) => update(idx, { trait: v.length ? v : undefined })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.deckSizeSelect')} style={{ marginBottom: 8 }}>
                  <InputNumber
                    min={0}
                    style={{ width: 100 }}
                    value={it.size ?? null}
                    onChange={(v) => update(idx, { size: v == null ? undefined : v })}
                  />
                </Form.Item>
                <Form.Item label={t('deckOptionEditor.levelRange')} style={{ marginBottom: 8 }}>
                  <Space>
                    <Switch
                      checked={Boolean(it.level)}
                      onChange={(on) => update(idx, { level: on ? { min: 0, max: 5 } : undefined })}
                    />
                    {it.level && (
                      <>
                        <InputNumber
                          min={0}
                          max={10}
                          style={{ width: 70 }}
                          value={it.level.min}
                          onChange={(v) => update(idx, { level: { min: v ?? 0, max: it.level!.max } })}
                        />
                        <InputNumber
                          min={0}
                          max={10}
                          style={{ width: 70 }}
                          value={it.level.max}
                          onChange={(v) => update(idx, { level: { min: it.level!.min, max: v ?? 0 } })}
                        />
                      </>
                    )}
                  </Space>
                </Form.Item>
              </Space>
            </Form>
          </Card>
        ))}
        <Button type="dashed" icon={<PlusOutlined />} onClick={add} block>
          {t('deckOptionEditor.addItemOption')}
        </Button>
      </Space>
    </Card>
  )
}
```

- [ ] **Step 2: 写 SelectionMechanism（互斥机制 + 分支）**

创建 `app/src/features/deck-options-editor/sections/SelectionMechanism.tsx`：

```tsx
// 选择机制段：单选 none/faction/deckSize/option，切换即清空其余键；option 分支内嵌 OptionalAttributes
import { Card, Form, Radio, Select } from 'antd'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'
import {
  factionOptions,
  deckSizeOptions,
  detectSelection,
  selectionPatch,
  type SelectionKind,
} from '../deckOptionsOptions'
import OptionalAttributes from './OptionalAttributes'

interface Props {
  value: DeckOption
  onChange: (patch: Partial<DeckOption>) => void
}

export default function SelectionMechanism({ value, onChange }: Props) {
  const { t } = useTranslation()
  const kind = detectSelection(value)
  const factionOpts = factionOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))
  const deckSizeOpts = deckSizeOptions.map((o) => ({ value: o.value, label: t(o.i18nKey) }))

  return (
    <Card size="small" title={t('deckOptionEditor.selectionMechanism')} style={{ marginBottom: 12 }}>
      <Form layout="vertical" size="small">
        <Form.Item style={{ marginBottom: 8 }}>
          <Radio.Group
            value={kind}
            onChange={(e) => onChange(selectionPatch(e.target.value as SelectionKind))}
          >
            <Radio value="none">{t('deckOptionEditor.noneSelection')}</Radio>
            <Radio value="faction">{t('deckOptionEditor.factionSelect')}</Radio>
            <Radio value="deckSize">{t('deckOptionEditor.deckSizeSelect')}</Radio>
            <Radio value="option">{t('deckOptionEditor.advancedSelect')}</Radio>
          </Radio.Group>
        </Form.Item>
        {kind === 'faction' && (
          <Form.Item label={t('deckOptionEditor.factionSelect')} style={{ marginBottom: 8 }}>
            <Select
              mode="multiple"
              allowClear
              placeholder={t('deckOptionEditor.selectFactionForSelection')}
              options={factionOpts}
              value={value.faction_select ?? []}
              onChange={(v: string[]) => onChange({ faction_select: v })}
            />
          </Form.Item>
        )}
        {kind === 'deckSize' && (
          <Form.Item label={t('deckOptionEditor.deckSizeSelect')} style={{ marginBottom: 8 }}>
            <Select
              mode="multiple"
              allowClear
              placeholder={t('deckOptionEditor.selectDeckSizes')}
              options={deckSizeOpts}
              value={value.deck_size_select ?? []}
              onChange={(v: string[]) => onChange({ deck_size_select: v })}
            />
          </Form.Item>
        )}
        {kind === 'option' && (
          <OptionalAttributes
            value={value.option_select ?? []}
            onChange={(items) => onChange({ option_select: items })}
          />
        )}
      </Form>
    </Card>
  )
}
```

- [ ] **Step 3: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/deck-options-editor/sections/OptionalAttributes.tsx app/src/features/deck-options-editor/sections/SelectionMechanism.tsx
git commit -m "新增牌库选项 OptionalAttributes 与 SelectionMechanism 段"
```

---

### Task 10: JsonPreview + OrderNote 段

**Files:**
- Create: `app/src/features/deck-options-editor/sections/JsonPreview.tsx`
- Create: `app/src/features/deck-options-editor/sections/OrderNote.tsx`

- [ ] **Step 1: 写 JsonPreview**

创建 `app/src/features/deck-options-editor/sections/JsonPreview.tsx`：

```tsx
// JSON 预览段：实时序列化 deck_options，提供复制（undefined 键序列化时自动省略）
import { App as AntApp, Button, Card } from 'antd'
import { CopyOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from '../deckOptions'

interface Props {
  options: DeckOption[]
}

export default function JsonPreview({ options }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const json = JSON.stringify(options, null, 2)

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(json)
      message.success(t('deckOptionEditor.messages.copySuccess'))
    } catch {
      message.error(t('deckOptionEditor.messages.copyError'))
    }
  }

  return (
    <Card
      size="small"
      title={t('deckOptionEditor.finalPreview')}
      style={{ marginBottom: 12 }}
      extra={
        <Button size="small" icon={<CopyOutlined />} onClick={copy}>
          {t('deckOptionEditor.copyJson')}
        </Button>
      }
    >
      <pre style={{ margin: 0, maxHeight: 240, overflow: 'auto', fontSize: 12 }}>{json}</pre>
    </Card>
  )
}
```

- [ ] **Step 2: 写 OrderNote**

创建 `app/src/features/deck-options-editor/sections/OrderNote.tsx`：

```tsx
// 静态顺序提示：调查员牌组构筑选项顺序影响卡池
import { Alert } from 'antd'
import { useTranslation } from 'react-i18next'

export default function OrderNote() {
  const { t } = useTranslation()
  return (
    <Alert
      type="warning"
      showIcon
      style={{ marginBottom: 12 }}
      message={t('deckOptionEditor.deckBuildingOrder.title')}
      description={t('deckOptionEditor.deckBuildingOrder.description')}
    />
  )
}
```

- [ ] **Step 3: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/deck-options-editor/sections/JsonPreview.tsx app/src/features/deck-options-editor/sections/OrderNote.tsx
git commit -m "新增牌库选项 JsonPreview 与 OrderNote 段"
```

---

### Task 11: OptionCard —— 单条选项折叠编辑器

**Files:**
- Create: `app/src/features/deck-options-editor/OptionCard.tsx`

- [ ] **Step 1: 写组件**

创建 `app/src/features/deck-options-editor/OptionCard.tsx`：

```tsx
// 单条牌库选项：Collapse 折叠面板，头显示名/ID + 上移/下移/删除，体组合各段
import { Button, Collapse, Form, Input, Space } from 'antd'
import { ArrowDownOutlined, ArrowUpOutlined, DeleteOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from './deckOptions'
import BasicFilters from './sections/BasicFilters'
import TextMatch from './sections/TextMatch'
import LevelRange from './sections/LevelRange'
import QuantityLimit from './sections/QuantityLimit'
import SelectionMechanism from './sections/SelectionMechanism'
import AdvancedRules from './sections/AdvancedRules'

interface Props {
  option: DeckOption
  index: number
  total: number
  onPatch: (patch: Partial<DeckOption>) => void
  onRemove: () => void
  onMove: (dir: -1 | 1) => void
}

export default function OptionCard({ option, index, total, onPatch, onRemove, onMove }: Props) {
  const { t } = useTranslation()
  const header =
    (option.name && option.name.trim()) || t('deckOptionEditor.newOptionItem', { index: index + 1 })

  // 停止冒泡，避免点操作按钮时误触折叠
  const extra = (
    <Space onClick={(e) => e.stopPropagation()}>
      <Button
        size="small"
        type="text"
        icon={<ArrowUpOutlined />}
        disabled={index === 0}
        onClick={() => onMove(-1)}
      />
      <Button
        size="small"
        type="text"
        icon={<ArrowDownOutlined />}
        disabled={index === total - 1}
        onClick={() => onMove(1)}
      />
      <Button size="small" type="text" danger icon={<DeleteOutlined />} onClick={onRemove} />
    </Space>
  )

  const body = (
    <>
      <Form layout="vertical" size="small">
        <Space wrap>
          <Form.Item label={t('deckOptionEditor.optionId')} style={{ marginBottom: 8 }}>
            <Input
              style={{ width: 160 }}
              placeholder={t('deckOptionEditor.optionIdPlaceholder')}
              value={option.id ?? ''}
              onChange={(e) => onPatch({ id: e.target.value || undefined })}
            />
          </Form.Item>
          <Form.Item label={t('deckOptionEditor.optionName')} style={{ marginBottom: 8 }}>
            <Input
              style={{ width: 200 }}
              placeholder={t('deckOptionEditor.optionNamePlaceholder')}
              value={option.name ?? ''}
              onChange={(e) => onPatch({ name: e.target.value || undefined })}
            />
          </Form.Item>
        </Space>
      </Form>
      <BasicFilters value={option} onChange={onPatch} />
      <TextMatch value={option} onChange={onPatch} />
      <LevelRange value={option} onChange={onPatch} />
      <QuantityLimit value={option} onChange={onPatch} />
      <SelectionMechanism value={option} onChange={onPatch} />
      <AdvancedRules value={option} onChange={onPatch} />
    </>
  )

  return (
    <Collapse
      style={{ marginBottom: 8 }}
      items={[{ key: 'opt', label: header, extra, children: body }]}
    />
  )
}
```

- [ ] **Step 2: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/deck-options-editor/OptionCard.tsx
git commit -m "新增牌库选项 OptionCard 折叠编辑器"
```

---

### Task 12: OptionList + DeckOptionsTab + index

**Files:**
- Create: `app/src/features/deck-options-editor/OptionList.tsx`
- Create: `app/src/features/deck-options-editor/DeckOptionsTab.tsx`
- Create: `app/src/features/deck-options-editor/index.ts`

- [ ] **Step 1: 写 OptionList**

创建 `app/src/features/deck-options-editor/OptionList.tsx`：

```tsx
// 选项列表：渲染 OptionCard + 底部「添加选项」；空态提示
import { Button, Empty } from 'antd'
import { PlusOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import type { DeckOption } from './deckOptions'
import { addOption, moveOption, patchOption, removeOption } from './deckOptions'
import OptionCard from './OptionCard'

interface Props {
  options: DeckOption[]
  onChange: (next: DeckOption[]) => void
}

export default function OptionList({ options, onChange }: Props) {
  const { t } = useTranslation()
  return (
    <div>
      {options.length === 0 && <Empty description={t('deckOptionEditor.noOptions')} />}
      {options.map((opt, idx) => (
        <OptionCard
          key={idx}
          option={opt}
          index={idx}
          total={options.length}
          onPatch={(patch) => onChange(patchOption(options, idx, patch))}
          onRemove={() => onChange(removeOption(options, idx))}
          onMove={(dir) => onChange(moveOption(options, idx, dir))}
        />
      ))}
      <Button type="dashed" icon={<PlusOutlined />} block onClick={() => onChange(addOption(options))}>
        {t('deckOptionEditor.addOption')}
      </Button>
    </div>
  )
}
```

- [ ] **Step 2: 写 DeckOptionsTab**

创建 `app/src/features/deck-options-editor/DeckOptionsTab.tsx`：

```tsx
// 牌组选项 Tab：读卡牌根级 deck_options，组合提示/列表/JSON 预览，整列表写回
import { Empty } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'
import { getDeckOptions } from './deckOptions'
import OrderNote from './sections/OrderNote'
import JsonPreview from './sections/JsonPreview'
import OptionList from './OptionList'

export default function DeckOptionsTab() {
  const { t } = useTranslation()
  const cardData = useWorkspaceStore((s) => s.cardData)
  const updateCard = useWorkspaceStore((s) => s.updateCard)

  if (!cardData) return <Empty description={t('deckOptionEditor.title', '🎯 牌库选项编辑器')} />

  const options = getDeckOptions(cardData)
  return (
    <div>
      <OrderNote />
      <OptionList options={options} onChange={(next) => updateCard({ deck_options: next })} />
      <JsonPreview options={options} />
    </div>
  )
}
```

- [ ] **Step 3: 写 index.ts**

创建 `app/src/features/deck-options-editor/index.ts`：

```ts
export { default as DeckOptionsTab } from './DeckOptionsTab'
```

- [ ] **Step 4: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/deck-options-editor/OptionList.tsx app/src/features/deck-options-editor/DeckOptionsTab.tsx app/src/features/deck-options-editor/index.ts
git commit -m "装配牌库选项 OptionList/DeckOptionsTab + 导出"
```

---

### Task 13: 接入 GroupedFieldTabs —— 仅调查员可见

**Files:**
- Modify: `app/src/features/card-form/GroupedFieldTabs.tsx`

- [ ] **Step 1: 加导入**

在 `app/src/features/card-form/GroupedFieldTabs.tsx` 中，把：

```tsx
import { TtsScriptTab } from '../tts-script-editor'
```

替换为：

```tsx
import { TtsScriptTab } from '../tts-script-editor'
import { DeckOptionsTab } from '../deck-options-editor'
```

- [ ] **Step 2: 条件挂入牌组选项 Tab**

在同文件中，把 TTS Tab 的 push 块（`items.push({ key: 'tts', ... })` 整段）替换为下面内容（在其后追加条件块）：

```tsx
  // 「TTS脚本」组恒置末尾（信息组之后）：所有卡型可见
  items.push({
    key: 'tts',
    label: t('cardEditor.groups.tts', '📢 TTS脚本'),
    children: <TtsScriptTab />,
  })

  // 「牌组选项」组：仅调查员卡可见（deck_options 为调查员专属构筑限制）
  if (String(sideData.type) === '调查员') {
    items.push({
      key: 'deckOptions',
      label: t('cardEditor.groups.deckOptions', '🎯 牌组选项'),
      children: <DeckOptionsTab />,
    })
  }
```

- [ ] **Step 3: 校验构建**

Run: `pnpm build`
Expected: 成功。

- [ ] **Step 4: 手动验证（开发模式）**

Run: `app/node_modules/.bin/tauri dev`（仅本地交互验证，确认调查员卡出现「🎯 牌组选项」Tab、非调查员卡不出现；添加/删除/上移/下移选项与 JSON 预览实时联动；切换机制时其余键清空）。验证后 Ctrl-C 退出。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/card-form/GroupedFieldTabs.tsx
git commit -m "接入牌组选项 Tab：仅调查员卡可见"
```

---

### Task 14: 阶段出口红线验证

**Files:** 无新增，仅运行门禁。

- [ ] **Step 1: 构建**

Run: `pnpm build`
Expected: tsc -b + vite 成功，无类型错误。

- [ ] **Step 2: 文件行数门禁**

Run: `pnpm lint:size`
Expected: 全绿，deck-options-editor 下每个文件 ≤300 行。

- [ ] **Step 3: 单测**

Run: `pnpm test`
Expected: 全绿，含 `deckOptions` 与 `deckOptionsOptions` 新增用例。

- [ ] **Step 4: eslint 无新增错误**

Run: `pnpm lint`
Expected: 错误数仍为基线 7 个；新建/触改文件（deck-options-editor/*、i18n、GroupedFieldTabs.tsx）无新增报错。若新增了 `react-hooks/set-state-in-effect` 之类错误，回查并修复（本特性无 effect 同步 setState，理应不触发）。

- [ ] **Step 5: 零渲染红线**

Run: `git diff --name-only master...HEAD`
Expected: 输出仅含 `app/src/features/deck-options-editor/`、`app/src/features/card-form/GroupedFieldTabs.tsx`、`app/src/shared/i18n/**`、`docs/superpowers/**`；**不含**任何 `.rs`、`src-tauri/`、`crates/`、字体文件。

- [ ] **Step 6: 收尾**

全部门禁绿后，按 superpowers:finishing-a-development-branch 处理分支（合回 master 本地 / 建 PR / 保留 / 丢弃 由用户选择）。

---

## 自审记录

**规格覆盖：**
- 数据契约 DeckOption/OptionSelectItem（spec §2）→ Task 1。
- helper get/add/remove/move/patch + 非破坏式往返不变量（spec §2）→ Task 1（含冷门字段往返测试）。
- 码表 + selection 互斥工具（spec §3 deckOptionsOptions）→ Task 2。
- i18n 补键（baseLevel/permanent/traitCount + groups.deckOptions，spec §5）→ Task 3。
- 各段行为映射（spec §4）：BasicFilters→T4、TextMatch（两数组，废 \b）→T5、LevelRange（level+base_level）→T6、QuantityLimit（limit+permanent 三态）→T7、AdvancedRules（not+atleast.traits）→T8、SelectionMechanism（互斥）+ OptionalAttributes（id/name/type/trait/level/size）→T9、JsonPreview+OrderNote→T10。
- 装配 OptionCard/OptionList/DeckOptionsTab（spec §5）→ T11、T12。
- 接入 GroupedFieldTabs 仅调查员（spec §5）→ T13。
- 测试与出口红线（spec §6）→ 各 Task 内联 + T14 汇总。

**占位符扫描：** 无 TBD/TODO；所有 code 步骤均为完整可运行代码（初版误留的 `const opt`/`void opt` 已在自审中删除）。

**类型一致性：** `DeckOption`/`OptionSelectItem` 字段名贯穿一致；helper 名 `getDeckOptions/addOption/removeOption/moveOption/patchOption` 在 Task 1/11/12 一致；`detectSelection/selectionPatch/SelectionKind` 在 Task 2/9 一致；i18nKey 字符串与 Task 3 补键、deckOptionEditor 既有键一致。
