# 阶段三-A：TTS 脚本编辑器 设计规格

> 路线图阶段三「缺失功能补全」拆分为两个独立子项目，本规格为**子项目 A：TTS 脚本编辑器**（先做）。子项目 B「牌组构筑选项（deck_options）」另立规格后做。

## 背景与现状

- **渲染/生成内核已就绪**：Rust `crates/arkham-core/src/tts/`（`mod.rs`/`gmnotes.rs`/`lua.rs`/`object.rs`）完整实现 GMNotes + LuaScript 生成，带 parity 测试（对等旧 `bin/tts_script_generator.py`）。Tauri 命令 `generate_tts_scripts` / `export_tts_object` 已暴露，前端封装 `app/src/shared/api/tts.ts` 已存在。
- **i18n 已铺好**：`app/src/shared/i18n/{zh,en}/ttsScriptEditor.ts` 文案齐全，且已在 i18n index 注册——但当前**无任何 UI 引用**（孤儿文件）。
- **绑定卡选择已具备**：`features/card-form/controls/BindCardField.tsx` 提供从工作区文件树选取单张 `.card` 的 TreeSelect 控件。
- **升级表坐标已具备**：`generate_card` 返回 `box_position`（升级卡复选框像素坐标，由 `last_render_list` 派生），已存入 store 的 `previewBoxPosition`（Phase 1 接入）。
- **根级写入已具备**：store 的 `updateCard(patch)` 做根级浅合并 `{...cardData, ...patch}`。

**结论：阶段三-A 是纯前端工作**——后端、i18n、绑定控件、坐标源、根级写入全部就绪，唯一缺失是 UI。本规格只新增前端文件 + 对 `cardEditor.ts` 加一个 Tab 标题文案，不触碰任何 `.rs`/`src-tauri`/`crates`/字体，故 TTS 渲染 parity 不受影响。

**范围决策**：用户选择「全量对齐（与原项目一致）」——覆盖所有卡型的全部配置段。

## tts_config 数据契约

编辑器写入卡牌**根级** `tts_config` 字段，后端逐字消费（下列形状与 `gmnotes.rs`/`lua.rs` 对齐）：

```ts
interface TtsConfig {
  version: 'v2'                          // 网关：非 v2 时后端回退旧 tts_script 字段
  script_id?: string
  gameStart?: { startsInPlay?: boolean; startsInHand?: boolean }
  entryTokens?: Array<{ type: string; token: string; count?: number; countPerInvestigator?: number }>
  investigator?: {
    willpowerIcons?: number; intellectIcons?: number; combatIcons?: number; agilityIcons?: number
    extraToken?: string[]
  }
  signatures?: Array<{ path: string; count: number } | { id: string; count: number }>
  enablePhaseButtons?: boolean
  phaseButtonConfig?: { buttons: Array<{ id: string; label: string; color: string }> }
  location?: { icons: string[]; connections: string[] }
  locationFront?: { icons: string[]; connections: string[] }
  locationBack?: { icons: string[]; connections: string[] }
  seal?: { enabled: boolean; allTokens?: boolean; tokens?: string[]; max?: number }
  upgrade?: { coordinates: number[][] }
  custom?: { bind: { path: string } }
  mini?: { bind: { path: string } }
}
```

后端消费要点（仅作背景，不在本规格实现）：
- 通用：`script_id`（缺省时由卡 id 派生 / uuid 兜底）、`gameStart`、`entryTokens`（非地点卡进 base uses）。
- 调查员：`investigator.*Icons`（默认 3/3/2/2）、`extraToken`、`signatures`（path 形式读卡取 script_id 聚合 / id 形式直接聚合）、`enablePhaseButtons` + `phaseButtonConfig.buttons` 驱动阶段按钮 Lua。
- 地点卡：`location`（单面）/`locationFront`/`locationBack`（双面）的 `icons`/`connections`；缺省回退卡面 `location_icon`/`location_link`。
- 封印：`seal.enabled` 时生成封印 Lua（后端额外限制：调查员/定制卡不生成）。
- 定制卡：`upgrade.coordinates` 驱动升级表 Lua；`custom.bind.path` 软链脚本 ID（+后缀 `-c`）。
- 调查员小卡：`mini.bind.path` 软链脚本 ID（+后缀 `-m`）。

## 架构与文件结构

新建独立 feature 模块 `app/src/features/tts-script-editor/`，遵循「纯逻辑可单测 + 组件薄装配 + 每文件 ≤300 行」。

```
features/tts-script-editor/
├── ttsConfig.ts            纯逻辑：读/写 tts_config（不可变 patch）、随机 script_id
├── ttsConfig.test.ts
├── ttsSections.ts          纯逻辑：卡型 → 可见配置段映射 + visibleSections()
├── ttsSections.test.ts
├── ttsOptions.ts           选项常量：阶段按钮标签/颜色/默认按钮、额外标记、令牌类型、封印标记、地点图标
├── ttsOptions.test.ts      断言默认阶段按钮与后端 lua.rs 默认逐字一致
├── useTtsScripts.ts        hook：debounce 调 generateTtsScripts，返回 {gmnotes, lua, loading, error}
├── TtsScriptTab.tsx        装配：读 store → 按 visibleSections 渲染各段 → updateCard({tts_config})
├── index.ts
└── sections/
    ├── ScriptIdField.tsx           脚本ID + 🎲随机（绑定后只读）
    ├── GameStartToggles.tsx        入场自动放置 / 加入手牌
    ├── EntryTokensEditor.tsx       入场标记列表（类型/令牌/数量，增删）
    ├── InvestigatorAttributes.tsx  意志/智力/战力/敏捷
    ├── ExtraTokenSelect.tsx        额外标记多选
    ├── PhaseButtonsEditor.tsx      启用开关 + 按钮列表（ID/标签/颜色）
    ├── SignatureCardsEditor.tsx    签名卡列表（BindCardField + 数量）
    ├── LocationIconsEditor.tsx     默认/高级模式 + 图标/连接 + 从卡面同步 + 应用到另一侧
    ├── SealEditor.tsx              启用 + 全部可封印 + 标记多选 + 上限
    ├── UpgradePanel.tsx            从 previewBoxPosition 采集升级表坐标（只读）
    ├── BindCardSection.tsx         定制卡/小卡绑定（复用 BindCardField）
    └── GmNotesPreview.tsx          GMNotes 实时预览 + 复制
```

**设计原则：**
- **数据绑定**：`tts_config` 是根级字段，统一经 `updateCard({ tts_config: next })` 写入（不用 `updateSideField`）。
- **段可见性数据驱动**：`ttsSections.ts` 用「卡型→段列表」表（仿 `cardFieldGroups`），新增/调整段只改配置表。
- **复用既有件**：`BindCardField`、`FieldHelp`、文本复制、`previewBoxPosition`、`shared/api/tts.ts`、`ttsScriptEditor.ts` i18n。
- **features 间不互相 import**：将 `BindCardField` 从 `card-form/controls/` **上移到 `shared/ui/`**（它本是通用工作区选卡件，无 card-form 私有依赖），`card-form` 与 `tts-script-editor` 均从 shared 取。同步更新原引用点。

## 纯逻辑层

### `ttsConfig.ts`
- `getTtsConfig(card: CardData): TtsConfig` —— 读 `card.tts_config`；缺省回 `{ version: 'v2' }`。
- `patchTtsConfig(config: TtsConfig, patch: Partial<TtsConfig>): TtsConfig` —— 浅合并返回**新对象**，始终带 `version: 'v2'`，不可变原 `config`。
- `randomScriptId(): string` —— 8 位大写十六进制串。

宿主 `TtsScriptTab` 持有 `config`，给每段子组件传 `value`（该段切片）+ `onPatch(patch)`；子组件只改自己那段，绝不拼整对象。`onPatch` → `updateCard({ tts_config: patchTtsConfig(config, patch) })`。

### `ttsSections.ts`
导出 `visibleSections(cardType: string): SectionKey[]`，对齐原项目 `supportsSealConfig`/`isLightScriptOnly`/`hasAdvancedConfig`：

| 卡型 | 段序 |
|---|---|
| 调查员 | scriptId · entryTokens · gameStart · investigator · preview |
| 支援卡 / 事件卡 | scriptId · entryTokens · gameStart · seal · preview |
| 地点卡 | scriptId · entryTokens · gameStart · location · seal · preview |
| 定制卡 | scriptId · customBind · upgradeAuto · preview |
| 调查员小卡 | scriptId · miniBind · preview |
| 其他（技能/敌人/诡计/故事/场景/密谋/冒险参考/卡背…） | scriptId · entryTokens · gameStart · seal · basicNotice · preview |

判定规则（精确）：
- `供封印 = 非调查员 且 非定制卡 且 非调查员小卡`。原 `supportsSealConfig` 仅排除调查员/定制卡，但其注释申明"小卡仅显示预览"——本规格取**意图**，额外排除小卡，避免小卡冒出封印段。
- `轻量（仅绑定+预览）= 调查员小卡 / 定制卡` → 隐藏 entryTokens/gameStart/seal。
- `investigator` 段内含：属性、额外标记、阶段按钮、签名卡（均仅调查员）。
- `location` 段含默认/高级模式与线索值只读展示（仅地点卡）。

`SectionKey = 'scriptId' | 'miniBind' | 'customBind' | 'entryTokens' | 'gameStart' | 'seal' | 'investigator' | 'location' | 'upgradeAuto' | 'basicNotice' | 'preview'`。

### `ttsOptions.ts`
选项常量集中：
- `buttonLabelOptions`（23 项，源自原 `config/ttsScriptGenerator.ts`）、`colorOptions`（10 色）、`defaultPhaseButtons`（Mythos/Investigation/Enemy/Upkeep，与 `lua.rs` 默认逐字一致）。
- `extraTokenOptions`、`tokenTypeOptions`、`resourceTypeOptions`、`fixedTokenTypes`（源自 `ttsScriptEditor.ts` 的 options 段）。
- `chaosTokens`（封印标记，源自 `seal.tokenNames` 键）。
- `locationIconOptions`（15 个地点图标，显示名↔值）。

## 各段子组件行为

每个子组件签名统一 `({ value, onPatch, ... })`。

| 组件 | 行为 |
|---|---|
| ScriptIdField | 文本框 + 🎲随机（`randomScriptId()`）。定制卡/小卡已绑定 → 只读 + "脚本ID 自动派生自绑定卡 +后缀 -c/-m" 提示 |
| GameStartToggles | 两开关：`startsInPlay` / `startsInHand` |
| EntryTokensEditor | 标记行列表（增删）：每行 `type`（资源/伤害/恐怖/厄运/线索）+ `token`（type=资源时显示子类型）+ `count`；原样存入 `entryTokens[]` |
| InvestigatorAttributes | 四数字框，默认 3/3/2/2 → `investigator.{willpower,intellect,combat,agility}Icons` |
| ExtraTokenSelect | 多选 → `investigator.extraToken[]` |
| PhaseButtonsEditor | `enablePhaseButtons` 开关；启用后按钮列表（增删）：ID 文本 + 标签下拉 + 颜色下拉；空列表用 `defaultPhaseButtons` 兜底 → `phaseButtonConfig.buttons[]` |
| SignatureCardsEditor | 签名卡列表（增删）：`BindCardField` + 数量 → `signatures[]`（path 形式） |
| LocationIconsEditor | 默认/高级模式。默认：只读展示卡面 `location_icon`/`location_link`（不写 config）。高级：图标多选 + 连接多选 + "从卡面同步一次"。按当前面写 `location`（单面）/`locationFront`/`locationBack`（双面）。双面卡提供"应用到另一侧"（复制当前面图标配置到另一面） |
| SealEditor | `seal.enabled` 开关；启用后：`allTokens` 开关、`tokens[]` 多选（`allTokens` 时禁用）、`max`（0/空=不限） |
| BindCardSection | 复用 `BindCardField`：定制卡写 `custom.bind.path`、小卡写 `mini.bind.path` + 绑定提示 |
| UpgradePanel | 只读：副作用把 `previewBoxPosition` 写入 `upgrade.coordinates`，展示"已采集 N 个升级复选框坐标"；无坐标时提示先预览一次卡面 |
| BasicNotice | 纯提示文案（`basicConfig.description`），无输入 |

## GMNotes 预览与装配

### `useTtsScripts(card)`
监听 `cardData` 变化，debounce ~300ms 调 `generateTtsScripts(cardData)`（后端读整卡 + `tts_config`），返回 `{ gmnotes, lua, loading, error }`。

### `GmNotesPreview`
- **实时**展示 GMNotes（只读文本域）+ 「复制」按钮（文本写剪贴板）。
- 采用实时 debounced 重生成，与 Phase 1 实时卡面预览一致，**不设手动刷新按钮**（相对原项目的简化）。生成出错显示中文错误。
- 只显示 GMNotes（`preview.label`='📋 GMNotes预览'）；LuaScript 由后端在 TTS 物品导出时消费，不在此面板展示。

### `TtsScriptTab.tsx`
- 直接从 `useWorkspaceStore` 取 `cardData / currentSide / previewBoxPosition`（自给自足，不把一堆 props 穿过 `GroupedFieldTabs`）。
- `config = getTtsConfig(cardData)`；段可见性按**当前面**卡型 `visibleSections(currentSideType)`（与表单其余部分一致跟随当前面）。
- 各段 `onPatch(patch)` → `updateCard({ tts_config: patchTtsConfig(config, patch) })`。
- 末尾固定挂 `GmNotesPreview`。

### 接入 `GroupedFieldTabs`（card-form，唯一改动点）
新增一个 `key:'tts'` 的 Tab item，`children` 渲染 `<TtsScriptTab />`（对所有卡型可见，`shouldShowTtsScript` 恒真）。约 5 行（import + push 一个 item）。

### i18n
- `ttsScriptEditor.ts`（zh/en）文案已就绪且已注册，无需改动。
- `cardEditor.ts` 的 `groups` 加 `tts` Tab 标题：zh `'📢 TTS脚本'` / en `'TTS Script'`。

## 测试策略

**单元测试（vitest，node env，不碰 DOM）：**
- `ttsConfig.test.ts`：`getTtsConfig`（缺省/已有）、`patchTtsConfig`（浅合并、始终带 `version:'v2'`、不可变原对象）、`randomScriptId`（8 位大写十六进制格式）。
- `ttsSections.test.ts`：`visibleSections` 对每种卡型返回正确段序（调查员/支援卡/事件卡/地点卡/定制卡/调查员小卡/其他/卡背）；重点断言 seal 排除规则（调查员/定制卡/小卡不含 seal）与 light-only 规则。
- `ttsOptions.test.ts`：`defaultPhaseButtons` 与 `lua.rs` 默认四阶段按钮逐字一致（ID + 颜色）。

**组件层**：vitest 为 node env 不测 DOM，组件正确性靠 build + 运行时验证（与 Phase 1/2 一致）。

## 出口红线

- `pnpm build`（tsc -b + vite）通过。
- `pnpm lint:size`（每文件 ≤300 行）通过。
- `pnpm test`（vitest）通过，新单测全绿。
- 触改文件**无新增** eslint 错误（基线已有 7 个历史错误在未触文件，不计）。
- **零渲染引擎影响**：`git diff --name-only master...HEAD` 不含任何 `.rs`/`src-tauri/`/`crates/`/字体文件。`check_parity.sh` 本机不可跑（依赖 Linux CI 的 `../render-parity-fixtures/`），靠纯前端 diff 证明 TTS parity 不受影响。
- 运行时 dev 自验：根目录 `app/node_modules/.bin/tauri dev`，逐一打开 调查员/支援卡/地点卡/定制卡/调查员小卡，确认各段按卡型渲染、编辑写入 `tts_config`、GMNotes 实时刷新、复制可用、无控制台报错（尤其无 `<form>` 嵌套告警）。
- parity 抽查：拿原 App 生成的一张已知调查员卡的 `tts_config`，对照本编辑器产出的字段结构核对一致。

## 不在本规格范围

- 子项目 B「牌组构筑选项（deck_options）」——另立规格。
- 整副牌组装配（原 `DeckBuilder.vue`/`DeckEditor.vue`）——非阶段三范围。
- TTS 物品导出 UI（`export_tts_object` 的图床/图集装配流程）——非本编辑器职责。
