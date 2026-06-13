# 阶段二实现计划：编辑器表单组织优化

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 把扁平的卡牌编辑表单重组为顶部 6 Tab 分组（Tab 兼快速导航），并补齐渲染引擎已支持但旧表单未暴露的整组「卡牌信息」元数据字段。

**Architecture:** 纯前端改动（不碰 Rust）。渲染期分组——`cardTypeConfigs` 与 `cardFieldGroups` 都不改结构，新增纯函数 `groupFields` 把可见字段按 `cardFieldGroups` 归组、未归组兜底进 basic、丢弃空组；新增 `GroupedFieldTabs` 用 Ant Tabs 渲染各组，并固定追加「信息」Tab（新增的通用配置 `cardInfoFields` + CardTags），文本边界并入「文本」Tab。`FormEditPanel` 瘦身为装配。

**Tech Stack:** React 19 + TypeScript + Ant Design 6（Tabs）+ Zustand + i18next + Vite 8；沿用 vitest 纯逻辑单测。包管理 pnpm，工作目录 `app/`。

**规格来源：** `docs/superpowers/specs/2026-06-13-phase2-form-organization-design.md`

**全局约束（每个 UI 任务收尾必查）：** 单文件 ≤300 行（`pnpm lint:size`）、无 `any`（`pnpm lint` 不新增错误）、视觉只取 `shared/theme` 变量、feature 间不互相 import。提交信息用中文、动词开头、单任务单提交。

**关键实现事实（实现前必读）：**
- 动态表单的字段 `name` 与 select 的 option `label` 都是**原文中文串**（FieldControl 直接渲染、不过 `t()`）。故 `cardInfoFields` 的 `name`/`options.label` 用原文串；仅 **Tab 标题**用 `cardEditor.groups.*`（双语）。
- 卡型值是中文串，调查员 = `'调查员'`，存于 `sideData.type`；`isFieldVisible(field, data)` 支持 `showCondition`。
- `page_number` 已是某卡型 FormField 且在 `cardFieldGroups.basic`，**不**放进 `cardInfoFields`，避免重复。
- 每个任务结束时 build 均应为绿（无中间破构建态）。

---

## Task 1: 新增「信息」分组的 Tab 标题 i18n

**Files:**
- Modify: `app/src/shared/i18n/zh/cardEditor.ts`
- Modify: `app/src/shared/i18n/en/cardEditor.ts`

- [ ] **Step 1: zh 增加 groups.info**

Modify `app/src/shared/i18n/zh/cardEditor.ts`：把 `groups` 块中的

```ts
    art: '插画与素材',
    other: '其他'
```

改为

```ts
    art: '插画与素材',
    info: '卡牌信息',
    other: '其他'
```

- [ ] **Step 2: en 增加 groups.info**

Modify `app/src/shared/i18n/en/cardEditor.ts`：把 `groups` 块中的

```ts
    art: 'Art & Assets',
    other: 'Other'
```

改为

```ts
    art: 'Art & Assets',
    info: 'Card Info',
    other: 'Other'
```

- [ ] **Step 3: 构建确认无错**

Run（在 `app/`）: `pnpm build`
Expected: tsc + vite 零错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/shared/i18n/zh/cardEditor.ts app/src/shared/i18n/en/cardEditor.ts
git commit -m "新增「卡牌信息」分组的 Tab 标题中英文案"
```

---

## Task 2: 新增通用卡牌信息字段配置 cardInfoFields

补齐渲染引擎支持但旧表单未暴露的 8 个元数据字段，作为与卡型无关的共享配置。

**Files:**
- Create: `app/src/config/cardInfoFields.ts`
- Create: `app/src/config/cardInfoFields.test.ts`

- [ ] **Step 1: 写失败测试（约束字段契约）**

Create `app/src/config/cardInfoFields.test.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { cardInfoFields } from './cardInfoFields'

describe('cardInfoFields（通用卡牌信息元数据）', () => {
  it('恰好 8 个字段且键序固定', () => {
    expect(cardInfoFields.map((f) => f.key)).toEqual([
      'illustrator',
      'footer_copyright',
      'card_number',
      'encounter_group_number',
      'footer_icon_path',
      'footer_icon_font',
      'investigator_footer_type',
      'quantity',
    ])
  })
  it('不含已在基础组的 page_number', () => {
    expect(cardInfoFields.some((f) => f.key === 'page_number')).toBe(false)
  })
  it('调查员页脚样式为 select、仅调查员卡可见、含 normal/bigart', () => {
    const f = cardInfoFields.find((x) => x.key === 'investigator_footer_type')!
    expect(f.type).toBe('select')
    expect(f.showCondition).toEqual({ field: 'type', value: '调查员', operator: 'equals' })
    expect(f.options?.map((o) => o.value)).toEqual(['normal', 'bigart'])
  })
  it('数量为 number 且最小 0', () => {
    const q = cardInfoFields.find((x) => x.key === 'quantity')!
    expect(q.type).toBe('number')
    expect(q.min).toBe(0)
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test`
Expected: 失败（`cardInfoFields` 模块不存在）。

- [ ] **Step 3: 写配置**

Create `app/src/config/cardInfoFields.ts`:

```ts
import type { FormField } from './cardTypeConfigs'

// 通用卡牌信息元数据字段（与卡型无关）：渲染引擎已支持但旧表单未暴露。
// name/options.label 用原文中文串（与 cardTypeConfigs 字段约定一致，FieldControl 不过 t()）。
// page_number 不在此列——它已是某卡型字段并归入 basic 组，避免重复。
export const cardInfoFields: FormField[] = [
  { key: 'illustrator', name: '🎨 插画作者', type: 'text' },
  { key: 'footer_copyright', name: '版权信息', type: 'text' },
  { key: 'card_number', name: '📋 卡牌序号', type: 'text' },
  { key: 'encounter_group_number', name: '📋 遭遇组序号', type: 'text' },
  {
    key: 'footer_icon_path',
    name: '底部图标',
    type: 'text',
    helpText: '可选：填写工作区根目录下的 PNG 路径作为页脚图标（优先级高于工作区设置）',
  },
  { key: 'footer_icon_font', name: '页脚图标字体', type: 'text' },
  {
    key: 'investigator_footer_type',
    name: '调查员页脚样式',
    type: 'select',
    showCondition: { field: 'type', value: '调查员', operator: 'equals' },
    options: [
      { label: '普通', value: 'normal' },
      { label: '大画特效', value: 'bigart' },
    ],
  },
  { key: 'quantity', name: '卡牌数量', type: 'number', min: 0 },
]
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test`
Expected: cardInfoFields.test.ts 全部 passed。

- [ ] **Step 5: 提交**

```bash
git add app/src/config/cardInfoFields.ts app/src/config/cardInfoFields.test.ts
git commit -m "新增通用卡牌信息字段配置（8 个渲染端 meta 字段）"
```

---

## Task 3: 新增渲染期分组纯函数 groupFields

**Files:**
- Create: `app/src/features/card-form/formGroups.ts`
- Create: `app/src/features/card-form/formGroups.test.ts`

- [ ] **Step 1: 写失败测试**

Create `app/src/features/card-form/formGroups.test.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { groupFields } from './formGroups'
import type { FormField } from '../../config/cardTypeConfigs'

const f = (key: string): FormField => ({ key, name: key, type: 'text' })

describe('groupFields', () => {
  it('按组归类并丢弃空组', () => {
    const groups = groupFields([f('name'), f('cost')])
    expect(groups.map((g) => g.key)).toEqual(['basic', 'stats'])
    expect(groups[0].fields.map((x) => x.key)).toEqual(['name'])
    expect(groups[1].fields.map((x) => x.key)).toEqual(['cost'])
  })

  it('未归组字段兜底进 basic 末尾', () => {
    const groups = groupFields([f('name'), f('mystery_field')])
    const basic = groups.find((g) => g.key === 'basic')!
    expect(basic.fields.map((x) => x.key)).toEqual(['name', 'mystery_field'])
  })

  it('组内顺序依 cardFieldGroups 定义而非输入顺序', () => {
    // cardFieldGroups.basic 中 name 在 class 之前
    const groups = groupFields([f('class'), f('name')])
    const basic = groups.find((g) => g.key === 'basic')!
    expect(basic.fields.map((x) => x.key)).toEqual(['name', 'class'])
  })

  it('全部未归组时仅返回 basic', () => {
    const groups = groupFields([f('foo'), f('bar')])
    expect(groups.map((g) => g.key)).toEqual(['basic'])
    expect(groups[0].fields.map((x) => x.key)).toEqual(['foo', 'bar'])
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test`
Expected: 失败（`groupFields` 不存在）。

- [ ] **Step 3: 写实现**

Create `app/src/features/card-form/formGroups.ts`:

```ts
import type { FormField } from '../../config/cardTypeConfigs'
import { cardFieldGroups } from '../../config/cardFieldGroups'

export interface RenderedGroup {
  /** i18n: cardEditor.groups.<key> */
  key: string
  fields: FormField[]
}

/**
 * 把已过滤可见性的字段按 cardFieldGroups 归组：
 * - 组顺序依 cardFieldGroups.default；组内顺序依各组 fields 定义；
 * - 未归入任何组的字段兜底追加到 basic 组末尾（绝不丢字段）；
 * - 丢弃归组后为空的组。
 */
export function groupFields(visibleFields: FormField[]): RenderedGroup[] {
  const byKey = new Map(visibleFields.map((field) => [field.key, field]))
  const used = new Set<string>()
  const groups: RenderedGroup[] = cardFieldGroups.default.map((g) => {
    const fields: FormField[] = []
    for (const key of g.fields) {
      const field = byKey.get(key)
      if (field && !used.has(key)) {
        fields.push(field)
        used.add(key)
      }
    }
    return { key: g.key, fields }
  })
  // 未归组字段兜底进 basic 末尾（保持输入出现顺序）
  const leftover = visibleFields.filter((field) => !used.has(field.key))
  if (leftover.length) {
    const basic = groups.find((g) => g.key === 'basic')
    if (basic) basic.fields.push(...leftover)
    else groups.unshift({ key: 'basic', fields: leftover })
  }
  return groups.filter((g) => g.fields.length > 0)
}
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test`
Expected: formGroups.test.ts 全部 passed。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/card-form/formGroups.ts app/src/features/card-form/formGroups.test.ts
git commit -m "新增渲染期字段分组纯函数 groupFields（兜底+丢空组，含单测）"
```

---

## Task 4: 新增 GroupedFieldTabs 装配组件

用 Ant Tabs 渲染分组：5 个类型字段组 + 固定「信息」组。文本边界并入「文本」组、CardTags 并入「信息」组。

**Files:**
- Create: `app/src/features/card-form/GroupedFieldTabs.tsx`

- [ ] **Step 1: 写组件**

Create `app/src/features/card-form/GroupedFieldTabs.tsx`:

```tsx
// 卡牌表单分组 Tab：类型字段按 cardFieldGroups 归组渲染 + 固定「信息」组（通用元数据 + 标签）
import { useMemo, useState } from 'react'
import { Form, Tabs } from 'antd'
import { useTranslation } from 'react-i18next'
import type { FormField } from '../../config/cardTypeConfigs'
import { cardInfoFields } from '../../config/cardInfoFields'
import type { CardData } from '../../shared/store/workspace'
import FieldHelp from '../../shared/ui/FieldHelp'
import FieldControl, { isFieldVisible } from './FieldControl'
import TextBoundaryEditor, { type TextBoundary } from './TextBoundaryEditor'
import CardTagsEditor from './controls/CardTagsEditor'
import { groupFields } from './formGroups'

interface Props {
  /** 当前卡型的全部字段（未过滤可见性） */
  fields: FormField[]
  sideData: CardData
  onFieldChange: (key: string, value: unknown) => void
}

export default function GroupedFieldTabs({ fields, sideData, onFieldChange }: Props) {
  const { t } = useTranslation()
  const [active, setActive] = useState('basic')

  const groups = useMemo(
    () => groupFields(fields.filter((field) => isFieldVisible(field, sideData))),
    [fields, sideData],
  )
  const visibleInfo = useMemo(
    () => cardInfoFields.filter((field) => isFieldVisible(field, sideData)),
    [sideData],
  )

  const renderField = (field: FormField) => (
    <Form.Item
      key={field.key}
      label={<FieldHelp label={field.name} help={field.helpText} />}
      style={{ marginBottom: 12 }}
    >
      <FieldControl
        field={field}
        value={sideData[field.key]}
        onChange={(v) => onFieldChange(field.key, v)}
      />
    </Form.Item>
  )

  const items = groups.map((g) => ({
    key: g.key,
    label: t(`cardEditor.groups.${g.key}`, g.key),
    children: (
      <Form layout="vertical" size="small">
        {g.fields.map(renderField)}
        {g.key === 'text' && (
          <TextBoundaryEditor
            value={sideData.text_boundary as Partial<TextBoundary> | undefined}
            onChange={(v) => onFieldChange('text_boundary', v)}
          />
        )}
      </Form>
    ),
  }))

  // 「信息」组恒置末尾：通用元数据字段 + 卡牌标签
  items.push({
    key: 'info',
    label: t('cardEditor.groups.info', '卡牌信息'),
    children: (
      <Form layout="vertical" size="small">
        {visibleInfo.map(renderField)}
        <CardTagsEditor
          data={sideData}
          onChange={(tags) => Object.entries(tags).forEach(([k, v]) => onFieldChange(k, v))}
        />
      </Form>
    ),
  })

  // active 不在当前可用集合时回落到第一个 Tab
  const keys = items.map((i) => i.key)
  const activeKey = keys.includes(active) ? active : keys[0]

  return <Tabs size="small" activeKey={activeKey} onChange={setActive} items={items} />
}
```

- [ ] **Step 2: 构建 + 行数 + lint 确认**

Run: `pnpm build && pnpm lint:size`
Expected: tsc/vite 零错误；行数通过（该文件 ≤300 行）。

Run: `pnpm exec eslint src/features/card-form/GroupedFieldTabs.tsx`
Expected: exit 0（无 lint 错误）。

> 说明：此步 GroupedFieldTabs 尚未被任何文件 import，构建仍应为绿（TS 不报未引用模块）。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/card-form/GroupedFieldTabs.tsx
git commit -m "新增 GroupedFieldTabs：用 Tabs 渲染字段分组并接出卡牌信息组"
```

---

## Task 5: FormEditPanel 改挂分组 Tab（瘦身）

去掉扁平字段渲染与共享区直挂，改为装配 `GroupedFieldTabs`；保留 PanelHeader、正/反切换、卡型选择。

**Files:**
- Modify: `app/src/features/card-form/FormEditPanel.tsx`（整文件替换）

- [ ] **Step 1: 整文件替换 FormEditPanel.tsx**

Replace `app/src/features/card-form/FormEditPanel.tsx` 全文为：

```tsx
// 表单编辑面板：卡型选择 + 分组 Tab（GroupedFieldTabs），双面卡支持正背切换
import { useCallback } from 'react'
import { Button, Empty, Flex, Form, Radio, Select, Typography, App as AntApp } from 'antd'
import { SaveOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { cardTypeConfigs, cardTypeOptions } from '../../config/cardTypeConfigs'
import { saveFileContent } from '../../shared/api/workspace'
import { useWorkspaceStore, type CardData, type CardSide } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import ConvertToV2Button from './ConvertToV2Button'
import ExportButton from './ExportButton'
import GroupedFieldTabs from './GroupedFieldTabs'

/** back 缺失时的稳定空对象（避免每次渲染生成新引用） */
const EMPTY_SIDE: CardData = {}

export default function FormEditPanel() {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const currentPath = useWorkspaceStore((s) => s.currentPath)
  const cardData = useWorkspaceStore((s) => s.cardData)
  const side = useWorkspaceStore((s) => s.currentSide)
  const dirty = useWorkspaceStore((s) => s.dirty)
  const setSide = useWorkspaceStore((s) => s.setSide)
  const updateSideField = useWorkspaceStore((s) => s.updateSideField)
  const markSaved = useWorkspaceStore((s) => s.markSaved)

  const save = useCallback(async () => {
    if (!currentPath || !cardData) return
    try {
      await saveFileContent(currentPath, JSON.stringify(cardData, null, 2))
      markSaved()
      message.success(t('common.saveSuccess', '保存成功'))
    } catch (e) {
      message.error(String(e))
    }
  }, [currentPath, cardData, markSaved, message, t])

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.fileTree.emptyText')} />
      </Flex>
    )
  }

  const isDoubleSided = cardData.version === '2.0'
  const sideData =
    isDoubleSided && side === 'back' ? ((cardData.back as CardData) ?? EMPTY_SIDE) : cardData
  const cardType = String(sideData.type ?? '')
  const config = cardTypeConfigs[cardType]

  return (
    <Flex vertical style={{ height: '100%' }}>
      <PanelHeader
        title={
          <Typography.Text style={{ fontFamily: 'var(--ak-font-mono)', fontSize: 12 }}>
            {currentPath}
            {dirty ? ' *' : ''}
          </Typography.Text>
        }
        extra={
          <Flex gap={8}>
            <ExportButton />
            <ConvertToV2Button />
            <Button
              type="primary"
              size="small"
              icon={<SaveOutlined />}
              disabled={!dirty}
              onClick={save}
            >
              {t('common.save', '保存')}
            </Button>
          </Flex>
        }
      />
      <div style={{ flex: 1, overflow: 'auto', padding: 16 }}>
        {isDoubleSided && (
          <Flex justify="center" style={{ marginBottom: 12 }}>
            <Radio.Group
              value={side}
              buttonStyle="solid"
              size="small"
              onChange={(e) => setSide(e.target.value as CardSide)}
            >
              <Radio.Button value="front">{t('cardEditor.panel.frontSide', '正面')}</Radio.Button>
              <Radio.Button value="back">{t('cardEditor.panel.backSide', '反面')}</Radio.Button>
            </Radio.Group>
          </Flex>
        )}
        <Form layout="vertical" size="small">
          <Form.Item label={t('cardEditor.cardType', '卡牌类型')}>
            <Select
              value={cardType}
              options={cardTypeOptions}
              onChange={(v) => updateSideField('type', v)}
              showSearch
            />
          </Form.Item>
        </Form>
        {config ? (
          <GroupedFieldTabs
            fields={config.fields}
            sideData={sideData}
            onFieldChange={updateSideField}
          />
        ) : (
          <Empty description={`未知卡型: ${cardType}`} />
        )}
      </div>
    </Flex>
  )
}
```

- [ ] **Step 2: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size`
Expected: 零错误；行数通过。

Run: `pnpm exec eslint src/features/card-form/FormEditPanel.tsx src/features/card-form/GroupedFieldTabs.tsx`
Expected: exit 0。

- [ ] **Step 3: 跑测试确认无回归**

Run: `pnpm test`
Expected: 全部 passed（cardInfoFields + formGroups + 既有阶段一单测）。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/card-form/FormEditPanel.tsx
git commit -m "表单改为分组 Tab：FormEditPanel 瘦身装配 GroupedFieldTabs"
```

---

## Task 6: 阶段出口验证

**Files:** 无（仅验证与收尾）

- [ ] **Step 1: 前端全门禁**

Run（在 `app/`）: `pnpm build && pnpm lint:size && pnpm test`
Expected: 全部零错误 / 全 passed。

Run: `pnpm lint`
Expected: 仅余既有 7 项错误（均在未改动文件：`config/cardTypeConfigs.ts`、`card-form/FieldControl.tsx`、`file-tree/NameModal.tsx`、`illustration-editor/useLayoutInteraction.ts`、`language-config/useLanguageConfig.ts`、`package-editor/usePackages.ts`）。本阶段改动文件**零新增** lint 错误——逐一核对错误文件名确认。

- [ ] **Step 2: 渲染对等红线（不许回归）**

阶段二纯前端、不碰 Rust。
Run: `git diff --name-only master...HEAD`
Expected: 仅 `app/src/**` 与 `docs/**`，无任何 `.rs` / `src-tauri` / `crates` / 字体文件。据此佐证渲染对等逻辑不受影响（本机缺 `../render-parity-fixtures/` 无法跑 `tools/check_parity.sh`，红线交 Linux CI）。

- [ ] **Step 3: 手动冒烟总清单复跑（在 `cargo tauri dev` 或 `pnpm dev`）**

逐条确认规格 §7 的 6 条：
1. 多种卡（调查员/支援/事件/故事…）表单呈 6 Tab，空组不出现，Tab 切换流畅、兼作导航。
2. 每个字段都出现在某一个 Tab、无重复、无遗漏（兜底生效）。
3. 「信息」Tab：8 字段可编辑并写回 JSON；`investigator_footer_type` 仅调查员卡出现。
4. 文本边界在「文本」Tab、CardTags 在「信息」Tab，读写正常。
5. 双面卡正/反切换后各 Tab 按当前面正确读写；切卡时 Tab 保持或合理回落。
6. 值语义零回归：分组前后对同一编辑操作保存出的 JSON 一致。

- [ ] **Step 4: 阶段标记提交**

```bash
git add -A
git commit -m "阶段二完成：编辑器表单分组 Tab + 卡牌信息补全"
```

---

## 自审记录（规格覆盖核对）

规格覆盖：
- 顶部 Tab 分组 → Task 4（GroupedFieldTabs）+ Task 5（装配）；
- 6 组划分 + 空组隐藏 + 未归组兜底 → Task 3（groupFields）+ Task 4；
- 卡牌信息补全（8 字段）→ Task 2（cardInfoFields）+ Task 4（信息 Tab）；
- 文本边界入文本、CardTags 入信息 → Task 4；
- Tab 标题 i18n（补 info）→ Task 1；
- 值语义零回归（读写仍走 updateSideField/sideData）→ Task 4/5 设计；
- 纯逻辑单测 → Task 2（配置契约）+ Task 3（groupFields）；
- 红线零渲染触碰 → Task 6 Step 2。

实现事实偏差（相对规格 §5.1“标签用 i18n panel.*”的澄清）：动态表单字段名按既有约定用**原文中文串**而非 i18n key（FieldControl 不过 `t()`），故 `cardInfoFields` 用原文串、仅 Tab 标题用 `groups.*` i18n。此偏差使新字段与既有字段呈现一致，不引入半翻译表单。

类型一致性：`RenderedGroup`（key/fields）在 Task 3 定义、Task 4 消费；`groupFields(visibleFields)` 签名一致；`cardInfoFields: FormField[]` 在 Task 2 定义、Task 4 消费；`GroupedFieldTabs` props（fields/sideData/onFieldChange）在 Task 4 定义、Task 5 传入（`onFieldChange = updateSideField`，签名 `(key, value) => void` 一致）；复用既有 `FieldControl`/`isFieldVisible`/`FieldHelp`/`TextBoundaryEditor`/`CardTagsEditor` 接口未改。

风险：`TextBoundaryEditor` 仅在「文本」组非空时随该 Tab 出现——对无文本字段的极少数卡型会不显示边界编辑器（原为 config 存在即显示）。属可接受的边界行为，冒烟项 4 会覆盖常见卡。

---

## 阶段出口验证记录（2026-06-13）

- **Step 1 自动门禁**：`pnpm build`（tsc -b + vite）零错误；`pnpm lint:size` ≤300 行通过；`pnpm test` 5 文件 18 用例全过。`pnpm lint` 余 7 错误**全在本阶段未改动文件**（`config/cardTypeConfigs.ts`、`card-form/FieldControl.tsx`、`file-tree/NameModal.tsx`、`illustration-editor/useLayoutInteraction.ts`、`language-config/useLanguageConfig.ts`、`package-editor/usePackages.ts`），均为既有问题；本阶段 8 个改动文件零新增 lint 错误。
- **Step 2 渲染红线**：`git diff --name-only master...HEAD` 仅 `app/src/**`（config/card-form/i18n），**零 Rust/渲染/字体文件触碰**，渲染对等逻辑不受影响。本机缺 `../render-parity-fixtures/` 不可跑 `tools/check_parity.sh`，红线交 Linux CI。
- **Step 3 手动冒烟**：6 项需人工在 `cargo tauri dev` / `pnpm dev` 内点验（分组 6 Tab/空组隐藏/无遗漏无重复/信息组 8 字段写回/调查员页脚样式仅调查员卡/双面读写/值语义零回归）——**运行时由人工核验（待办）**，未伪报通过。
- **Step 4 阶段标记提交**：自动门禁全绿后落本提交。
