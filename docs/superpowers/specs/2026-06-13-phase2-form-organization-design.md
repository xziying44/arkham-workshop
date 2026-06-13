# 阶段二设计规格：编辑器表单组织优化

> 隶属 arkham-workshop 编辑器 UI/UX 优化四阶段路线图。阶段一（预览交互/控件瘦身/提示词气泡）已完成并合入 `master`。

## 一、四阶段路线图（定位）

| 阶段 | 主题 | 状态 |
|---|---|---|
| 一 | 高频体感：预览交互 + 控件瘦身 + 提示词气泡 | ✅ 已完成（合入 master） |
| **二** | **表单组织：字段分组 Tab + 快速导航 + 卡牌信息补全** | **本规格** |
| 三 | 缺失功能：TTS 脚本编辑器 + 牌组构筑选项 | 待启动 |
| 四 | 移动端 / 触控适配 | 待启动 |

## 二、问题与目标

现状：`FormEditPanel` 把 `cardTypeConfigs[type].fields` 一股脑竖排在单个扁平 `<Form>` 里，长列表滚动、无分组无导航；且渲染引擎实际支持的一整组「卡牌信息」元数据（绘师/版权/卡号/遭遇组号/页脚图标/页脚字体/调查员页脚样式/数量）在表单里**完全没有暴露**——这是原版有、重构版漏掉的功能缺口。

目标：
1. 把扁平表单重组为**顶部 Tab 分组**，Tab 条兼作快速导航；
2. **补齐整组卡牌信息**元数据字段，纳入新的「信息」Tab；
3. 值语义零回归——分组与补字段不改任何已有读写路径与 JSON 形状。

## 三、关键决策（已与用户确认）

1. **范围**：补齐整组卡牌信息（不只页脚图标）。
2. **布局形态**：顶部 Tab（候选 A）。理由：直接对应「分组 Tab」，Tab 条即快速导航，仅渲染当前组（省 DOM、更快），对阶段四移动端最友好。
3. **分组划分**：6 个 Tab——基础 / 属性 / 文本 / 地点 / 美术 / 信息（前 5 组顺序依 `cardFieldGroups` 定义，「信息」恒置末尾）；空组（该卡型无可见字段）自动隐藏。
4. **共享区归属**：文本边界编辑器并入「文本」Tab；CardTags 并入「信息」Tab。
5. **分组机制**：方案①渲染期分组——`cardTypeConfigs` 与 `cardFieldGroups` 都不改结构，渲染时归组、未归组兜底进「基础」。放弃给每个 FormField 加 `group` 字段的方案②（改 1500+ 行、违反 DRY/YAGNI）。
6. **测试**：沿用阶段一轻量 vitest，只覆盖纯逻辑 `groupFields`。

## 四、约束（硬性，违反不许合入）

遵循 `app/ARCHITECTURE.md`：

- features 切片，单文件 ≤ 300 行（`pnpm lint:size` 强制）；
- 视觉只从 `shared/theme/tokens` 取，组件内禁硬编码色值/间距/字号；
- feature 之间禁止互相 import，跨 feature 经 `shared/store` 或上层装配传 props；
- 禁止 `any`；事件回调命名 `onXxx`、处理器 `handleXxx`；
- 阿卡姆主题：禁裸用默认蓝 `#1677ff`、禁紫色渐变、禁彩虹 tag。

## 五、组件与文件架构

### 5.1 `config/cardInfoFields.ts`【新】

导出 `cardInfoFields: FormField[]`，与卡型无关的通用元数据字段（所有卡型在「信息」Tab 恒显）。复用现有 `FormField` 接口与 `FieldControl` 控件映射。

`page_number` **不在此列**——它已是某卡型的 FormField 且在 `cardFieldGroups.basic` 中，会经分组进「基础」Tab，避免重复。

| key | type | 标签 i18n | 备注 |
|---|---|---|---|
| `illustrator` | text | `panel.illustrator` | 绘师 |
| `footer_copyright` | text | `panel.copyright` | 版权 |
| `card_number` | text | `panel.cardNumber` | 卡号 |
| `encounter_group_number` | text | `panel.encounterGroupNumber` | 遭遇组号（区别于 `encounter_group` 选择器） |
| `footer_icon_path` | text | `panel.footerIcon` | 路径，`maxlength` 不设；占位 `panel.footerIconPlaceholder`，建议 allowClear。PNG 选择器留作后续增强 |
| `footer_icon_font` | text | 新增 `groups`/`panel` 标签键 | 页脚图标字体 |
| `investigator_footer_type` | select | `panel.investigatorFooterType` | options：`investigatorFooterTypeNormal` / `investigatorFooterTypeBigArt`，值 `normal` / `bigart`；`showCondition` 仅调查员卡显示，判定不准则回退恒显 |
| `quantity` | number | `panel.cardQuantity` | `min: 0` |

### 5.2 `features/card-form/formGroups.ts`【新·纯逻辑】

```ts
import type { FormField } from '../../config/cardTypeConfigs'
import { cardFieldGroups } from '../../config/cardFieldGroups'

export interface RenderedGroup {
  key: string          // i18n: cardEditor.groups.<key>
  fields: FormField[]
}

/**
 * 把已过滤可见性的字段按 cardFieldGroups 归组：
 * - 保持组定义顺序与组内字段在 cardFieldGroups.fields 的顺序；
 * - 未归入任何组的字段兜底追加到 'basic' 组末尾（绝不丢字段）；
 * - 丢弃归组后为空的组。
 * 返回供 Tab 渲染的有序非空组列表。
 */
export function groupFields(visibleFields: FormField[]): RenderedGroup[] { /* 纯函数 */ }
```

纯函数，不依赖 store / React，可单测。

### 5.3 `features/card-form/GroupedFieldTabs.tsx`【新】

- props：`fields: FormField[]`（已过滤可见性的类型字段）、`sideData`、`onFieldChange`。
- 内部：`const groups = groupFields(fields)`；用 Ant `Tabs`，items = 类型字段组 + 固定追加的「信息」Tab（`cardInfoFields` + `CardTagsEditor`）+ 把 `TextBoundaryEditor` 并入「文本」组末尾。
- 每个 Tab 内用 `<Form layout="vertical" size="small">` 渲染该组字段，复用现有 `Form.Item` + `FieldHelp`（标签 + ⓘ 气泡，阶段一成果）+ `FieldControl` 装配（从 `FormEditPanel` 抽出复用）。
- Tab 切换为受控；切卡/切面后若当前 active key 在新集合中不存在，回落到第一个可用 Tab。

### 5.4 `features/card-form/FormEditPanel.tsx`【改·瘦身】

- 移除扁平 `<Form>` 直渲与共享区直挂；改为：保留 `PanelHeader`（路径 + 保存/导出/转 V2 按钮）、保留正/反面 `Radio.Group`（在 Tabs 之上），把字段渲染交给 `<GroupedFieldTabs>`。
- 卡型选择（`Select`）仍置于 Tabs 之上（它决定有哪些字段/组）。
- 瘦身后仍须 ≤300 行。

### 5.5 i18n

- Tab 标题统一取 `cardEditor.groups.*`：现有 `basic/stats/text/location/art`，**补 `info`**（中「信息」/英「Card Info」）。`encounter`/`other` 暂不使用（保留键）。
- 信息字段标签复用现有 `cardEditor.panel.*`；缺的补（`footer_icon_font` 标签）。
- 中英（zh/en）同步；保持既有键不动。

### 5.6 主题 / tokens

无新增；分组与控件复用既有 token 与阶段一控件。

## 六、数据流（值语义零回归）

- 分组只改「字段在哪个 Tab 显示」，**不改读写路径**：所有字段（含信息组 8 字段）写走 `updateSideField(key, value)`、读自 `sideData[key]`，与扁平表单完全一致。
- JSON 形状、键序、双面卡正/back 读写规则均不变（`FieldControl` 已按当前面区分读写）。
- `groupFields` 不触碰 store，纯输入→输出。

## 七、测试与门禁

- **既有门禁**：`pnpm build`（tsc 严格零错误）、`pnpm lint:size`（≤300 行）、`pnpm lint`（不新增错误；既有 7 项在未改动文件内，不作清洁基线）。
- **新增轻量单测（vitest）**：`formGroups.test.ts`——归组正确、未归组兜底进 `basic`、空组被丢弃、组内保序、信息组恒在。交互不强制组件测试。
- **红线**：阶段二纯前端、不碰 Rust 渲染，`tools/check_parity.sh` 逻辑上不受影响；本机缺 fixtures 不可跑，靠 `git diff --name-only` 证明零渲染文件触碰，红线交 Linux CI。
- **手动冒烟清单**：
  1. 取调查员/支援/事件等多种卡：表单呈 6 Tab（空组不出现），Tab 切换流畅，Tab 条可作导航。
  2. 每个字段都出现在**某一个** Tab、**无重复**、无遗漏（兜底生效）。
  3. 「信息」Tab：8 个字段可编辑并写回 JSON；`investigator_footer_type` 仅调查员卡出现（或回退恒显）。
  4. 文本边界在「文本」Tab、CardTags 在「信息」Tab，读写正常。
  5. 双面卡正/反切换后，各 Tab 字段按当前面正确读写；切卡保持/回落 Tab 合理。
  6. 值语义零回归：分组前后对同一组编辑操作，保存出的 JSON 一致。

## 八、成功标准（阶段出口）

- 门禁全绿 + 手动冒烟清单全过；
- 长扁平表单重组为 6 Tab 分组，Tab 兼快速导航，空组自动隐藏；
- 渲染端支持的卡牌信息 meta 字段全部可在表单编辑、写回正确（信息组 8 字段 + 已在基础组的 `page_number`）；
- 值语义零回归；
- `check_parity.sh` 在 Linux CI 保持绿。

## 九、不在本阶段范围（明确排除）

- TTS 脚本编辑器、牌组构筑选项 → 阶段三。
- 移动端触控、Tab 横向溢出的触控滚动优化 → 阶段四。
- 页脚图标的工作区 PNG 选择器（本阶段用文本路径输入）→ 后续增强。
- 渲染引擎、导出链、Rust 侧任何改动。
