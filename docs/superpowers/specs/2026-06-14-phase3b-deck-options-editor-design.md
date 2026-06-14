# 阶段三-B：牌库构筑选项（deck_options）编辑器 设计

> 子项目隶属四阶段路线图。承接已合入 master 的阶段三-A（TTS 脚本编辑器）。本子项目为**纯前端**，接入 `GroupedFieldTabs`，仅调查员卡可见。

## 1. 背景与契约核对

`deck_options` 是 ArkhamDB 牌组构筑限制，挂在调查员卡根级，本工具导出后由消费方 **arkham.build** 解析消费。后端渲染流程**不消费**该字段（`crates/arkham-render/src/resources.rs` 仅有关键字翻译 `deck_options ↔ 牌库构筑选项`，无结构化生成命令），因此编辑器直接产出 ArkhamDB 原生格式。

设计前已核对 arkham.build 的权威 schema 与实际消费逻辑，作为字段契约的事实来源：

- 类型定义：`arkham.build/shared/src/schemas/card.schema.ts:125`（`DeckOptionSchema`）、`:108`（`OptionSelectSchema`）、`:101`（`AtLeastSchema`）。
- 消费逻辑：`arkham.build/frontend/src/store/lib/filtering.ts:916`（`makeOptionFilter`）、`:987`（`parseOption`）。

核对结论（修订了早期设计的若干假设）：

| 字段 | 早期假设 | 契约真实 | 处置 |
|---|---|---|---|
| `deck_size_select` | `number[]` | `string \| string[]`（"30"/"40"） | 改为 `string[]` |
| 精确文本 | 单 `text[]` 用 `\b…\b` 编码 | `text[]`（包含）与 `text_exact[]`（精确）**两个独立字段** | 拆为两数组，废除 `\b` 编码 |
| `atleast` | `{factions,types,min}` | `{factions,types,traits,min}` | 增 `traits` |
| `base_level` | 无 | `{min,max}`，消费 `base_level ?? level` | 增（与 `level` 并存） |
| `permanent` | 无 | `boolean`（true=必须永久 / false=禁止永久） | 增（三态） |
| `option_select` 项 | `{id,name}` | `{id,name,type[],trait[],level{min,max},size,buildql_query}` | 扩展 |
| `tag` / `buildql_query` / `virtual` / `error` | 无 | 冷门/运行时字段 | 不做 UI，编辑时原样保留 |

## 2. 数据契约（DeckOption 接口）

```ts
/** 单条牌库构筑选项；对齐 arkham.build DeckOptionSchema */
export interface DeckOption {
  id?: string
  name?: string
  // 基础过滤
  type?: string[]          // asset | event | skill
  faction?: string[]       // guardian | seeker | rogue | mystic | survivor | neutral
  trait?: string[]
  slot?: string[]          // hand | arcane | accessory | body | ally | tarot | sanity | health
  uses?: string[]          // charge | ammo | supply | secret | resource | evidence | offering
  // 文本匹配（两个独立数组）
  text?: string[]          // 包含匹配
  text_exact?: string[]    // 精确匹配
  // 等级
  level?: { min: number; max: number }
  base_level?: { min: number; max: number }
  // 数量 / 永久性
  limit?: number
  not?: boolean
  permanent?: boolean      // true=必须永久；false=禁止永久；缺省=不限
  // 高级规则
  atleast?: { factions?: number; types?: number; traits?: number; min: number }
  // 选择机制（互斥三选一）
  faction_select?: string[]
  deck_size_select?: string[]
  option_select?: OptionSelectItem[]
  // 冷门字段：无 UI，patch 时原样保留，不丢失
  tag?: string[]
  buildql_query?: string
  virtual?: boolean
  error?: string
}

/** option_select 单项 */
export interface OptionSelectItem {
  id: string
  name: string
  type?: string[]
  trait?: string[]
  level?: { min: number; max: number }
  size?: number
  buildql_query?: string
}
```

**取值约定**：`type/faction/slot/uses/deck_size` 均用小写 i18n 码（与 `deckOptionEditor` 命名空间码表一致；arkham.build 消费的是 ArkhamDB 原生小写码）。`deck_size_select` 存字符串（"20".."50"）。

**纯函数 helper（不可变 + 非破坏式往返硬不变量）**：

```ts
export function getDeckOptions(card: CardData): DeckOption[]   // 无字段返回 []
export function addOption(list: DeckOption[]): DeckOption[]    // 追加空白 {}
export function removeOption(list: DeckOption[], idx: number): DeckOption[]
export function moveOption(list: DeckOption[], idx: number, dir: -1 | 1): DeckOption[]
export function patchOption(list: DeckOption[], idx: number, patch: Partial<DeckOption>): DeckOption[]
```

> **硬不变量**：增删改一律 `{ ...existing, ...patch }` 浅合并，**永不从零重建选项对象**。这样 `tag/buildql_query/virtual/error` 等无 UI 的冷门字段在编辑时天然原样往返、不丢失。`addOption` 追加 `{}` 空对象；`moveOption`/`removeOption` 整体搬移对象、保留全部字段。

## 3. 文件结构

新建 `app/src/features/deck-options-editor/`，每文件 ≤300 行，feature 间不互 import（仅依赖 `shared/`）：

```
deck-options-editor/
  deckOptions.ts            // DeckOption/OptionSelectItem 类型 + helper（get/add/remove/move/patch）
  deckOptions.test.ts       // helper 纯逻辑单测
  deckOptionsOptions.ts     // 码表（factions/types/slots/uses/deckSizes）+ selection 类型工具
  deckOptionsOptions.test.ts// 码表与 i18n 键对齐、selection 互斥切换单测
  sections/
    BasicFilters.tsx        // type/faction/slot/uses 多选 + trait 标签
    TextMatch.tsx           // text[] 包含 + text_exact[] 精确（两组 TagInput）
    LevelRange.tsx          // level + base_level，各带启用开关
    QuantityLimit.tsx       // limit 数值 + permanent 三态
    SelectionMechanism.tsx  // 互斥：none | faction_select | deck_size_select | option_select
    AdvancedRules.tsx       // not 开关 + atleast{factions,types,traits,min}
    OptionalAttributes.tsx  // option_select 子项列表编辑（id/name/type/trait/level/size）；由 SelectionMechanism 在「高级属性选择」分支内渲染，非 OptionCard 顶层段
    JsonPreview.tsx         // 实时 JSON 预览 + 复制
    OrderNote.tsx           // 静态顺序提示 Alert
  OptionCard.tsx            // 单条选项编辑器（Collapse）
  OptionList.tsx            // 列表 + 添加选项
  DeckOptionsTab.tsx        // 装配：读 store → OrderNote + OptionList + JsonPreview → updateCard
  index.ts                  // 导出 DeckOptionsTab
```

约 14 个源文件 + 2 个测试文件。

## 4. 段行为映射（空/禁用 ⇒ 省略键）

每段为纯受控组件 `{ value, onChange }`，空值或禁用时**省略对应键**（不写空数组/空对象）：

- **BasicFilters** → `type` / `faction` / `slot` / `uses` 多选（Select multiple，options 取自码表），`trait` 用可输入标签（Select mode="tags"）。任一为空则省略该键。
- **TextMatch** → `text`（包含）与 `text_exact`（精确）两组独立标签输入。原样存储，**不做 `\b` 编码**。
- **LevelRange** → `level:{min,max}` 与 `base_level:{min,max}`，各由一个启用开关控制；关闭则省略该键。InputNumber min/max（0–5 常见，但不硬限）。
- **QuantityLimit** → `limit`（InputNumber，空则省略）+ `permanent` 三态 Select（不限⇒省略 / 必须永久⇒`true` / 禁止永久⇒`false`）。
- **SelectionMechanism** → 单选机制（Radio：无 / 职阶选择 / 牌库大小 / 高级属性选择），**互斥**：切换机制时清空其余两个键。
  - 职阶选择 → `faction_select: string[]`
  - 牌库大小 → `deck_size_select: string[]`（值为 "20".."50" 字符串）
  - 高级属性选择 → `option_select`（交由 OptionalAttributes 编辑）
- **AdvancedRules** → `not`（开关，true 才写）+ `atleast`（启用开关；启用后选条件类型计数 `factions`/`types`/`traits` 之一或多个 + `min`）。
- **OptionalAttributes** → `option_select` 子项列表，每项编辑 `id`(必填)/`name`(必填)/`type[]`/`trait[]`/`level{min,max}`/`size`；可增删。`buildql_query` 子项字段无 UI 但 patch 保留。
- **JsonPreview** → 实时 `JSON.stringify(deck_options, null, 2)`，复制走 `navigator.clipboard.writeText` + message 提示。只读。
- **OrderNote** → 静态 Alert，引 `deckOptionEditor.deckBuildingOrder` 文案，提示「选项顺序影响卡池，按正确顺序排列」。

## 5. 装配、列表交互与接入

- **OptionList**：`getDeckOptions(card).map` → 每项一个 `OptionCard`；底部「添加选项」按钮（`addOption`）；空态显示 `noOptions`。
- **OptionCard**（Collapse 折叠面板）：
  - 头：选项名（空则 `newOptionItem` "选项 N"）+ ID 摘要；右侧操作 删除 / 上移 / 下移（`moveOption`；首项禁上移、末项禁下移）。
  - 体：顶部「选项ID / 选项名称」输入，下接 `BasicFilters → TextMatch → LevelRange → QuantityLimit → SelectionMechanism → AdvancedRules`；每段 `onChange` 回切片，由 OptionCard 包成 `patchOption(idx, patch)`。
- **DeckOptionsTab**：读 `cardData` → `getDeckOptions` → 渲染 `OrderNote` + `OptionList` + `JsonPreview`；任何改动 → 新列表 → `updateCard({ deck_options: newList })`（根级写入，卡牌级「保存」落盘）。
- **接入 GroupedFieldTabs**：在 TTS Tab 之后**条件 push**，仅当 `String(sideData.type) === '调查员'` 时加入 `{ key:'deckOptions', label: t('cardEditor.groups.deckOptions','🎯 牌组选项'), children: <DeckOptionsTab/> }`。非调查员卡不出现该 Tab。
- **i18n**：在 `cardEditor.groups` 加 `deckOptions`（zh `🎯 牌组选项` / en `Deck Options`），与阶段三-A 加 `tts` 同法。需向 `deckOptionEditor` 命名空间补少量缺键：`baseLevel` 范围标签、`permanent` 三态文案、`atleast` 的 `traits` 计数项。

**数据流**：段组件纯受控 → OptionCard 聚合 `patchOption` → DeckOptionsTab 整列表 `updateCard`。无后端调用、无渲染影响。

## 6. 测试与出口红线

**单元测试（vitest，node env，仅 `src/**/*.test.ts` 纯逻辑）**：

- `deckOptions.test.ts`：
  - `getDeckOptions` 无字段返回 `[]`；已有数组原样返回（不可变）。
  - `addOption`/`removeOption` 长度增减、返回新数组、不改原数组。
  - `moveOption` 上移/下移交换、首项上移与末项下移为 no-op。
  - `patchOption` 仅目标项浅合并、其余项引用不变、空 patch 不报错。
  - **非破坏式往返**：含 `tag`/`buildql_query` 的选项经 `patchOption` 后冷门字段仍在。
- `deckOptionsOptions.test.ts`：码表（factions/types/slots/uses/deckSizes）非空且键与 i18n 对齐；selection 机制互斥切换清空其余键。
- 不测 React 组件（沿用本仓约定）。

**出口门禁（与阶段三-A 一致）**：

1. `pnpm build`（tsc -b + vite）绿。
2. `pnpm lint:size` 绿——每个新文件 ≤300 行。
3. `pnpm test` 绿——含上述新增用例。
4. `pnpm lint`：触改文件**无新增** eslint 错误（基线 7 个预存错误不动）；本特性无 effect 同步 setState，天然规避 `react-hooks/set-state-in-effect`。
5. **零渲染红线**：`git diff --name-only master...HEAD` 不含任何 `.rs` / `src-tauri/` / `crates/` / 字体文件——证明纯前端、不影响渲染产物（本地无法跑 `tools/check_parity.sh`，以此 diff 为证）。

**架构红线**：不跨 feature import（deck-options-editor 只依赖 `shared/`）；段组件纯受控；`updateCard` 是唯一写入口；helper 永不从零重建选项对象。
