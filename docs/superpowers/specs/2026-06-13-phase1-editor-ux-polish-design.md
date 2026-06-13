# 阶段一设计：编辑器高频体感优化（预览交互 + 控件瘦身 + 提示词）

> 日期：2026-06-13　|　状态：待用户审阅
> 本文是 arkham-workshop「UI/UX 优化与功能补全」总路线图的**第一份阶段 spec**。
> 每个阶段独立走 spec → 计划 → 实现循环。

## 一、背景与总路线图

arkham-workshop 是 arkham-homebrew（Vue + Flask + Pillow）的全平台 Rust 重构。
渲染引擎已达 154/154 逐卡 SSIM ≥ 0.98，功能移植（编辑器深度功能、导出链、内容包、
外部集成、桌面打包）阶段 A–E 基本收尾。当前焦点转向**编辑器交互/UI 的体感打磨与
原版交互的补全**。

经新版（`app/`，React 19 + Ant Design 6 + Zustand + i18next + Tauri 2）与原版
（`../arkham-homebrew/arkham-app/`，Vue 3 + Naive UI）逐块对照，确认的差距分为四类，
建议按下表分阶段推进（本 spec 只覆盖阶段一）：

| 阶段 | 主题 | 内容 | 工作量 | 影响 |
| --- | --- | --- | --- | --- |
| **一** | 高频体感优化 | 预览交互补全、生命/理智/费用/等级控件瘦身、提示词改气泡 | 中 | 高（纯前端） |
| 二 | 表单组织还原 | 属性字段分组 Tab（配置已存在仅缺接线）、表单内快速导航、卡牌信息页脚逐卡图标 | 中 | 中 |
| 三 | 缺失功能补全 | 每卡 TTS 脚本编辑器（阶段按钮/封印/签名卡/升级表/地点图标）、调查员牌组构筑选项编辑器 | 大 | 高（老用户依赖） |
| 四 | 移动端/触控适配 | 响应式三栏→移动布局、面板折叠、触控手势（复用阶段一的预览引擎） | 大 | 高（安卓目标） |

排序理由：阶段一全是日常一眼可见、且零后端依赖的体感项，改完立即见效；阶段四放最后，
因为它复用阶段一做出的缩放/平移引擎，先把桌面交互定稿再适配移动端最省返工。

## 二、阶段一目标与范围

**目标**：把编辑器三处最碍眼的体感问题改到位——预览面板补齐原版全部图像交互、
把过大的符文转盘瘦身、把平铺的字段提示收进气泡。

**已确认决策**：

1. 预览视图：**自建 transform 视图**（方案①），不引入缩放库。
2. 生命/理智/费用/等级控件：**候选 C（小转盘 32px + Popover 浮层）**，复用现有取值逻辑。
3. 字段提示：**标签旁 ⓘ 图标 + Popover**（容纳短提示与多行格式说明，触屏可点）。
4. 测试：**加轻量 vitest**，只覆盖纯逻辑函数；交互组件靠 build + lint + 手动冒烟。

**不在本阶段范围**（明确排除）：

- 触控手势（双指缩放/单指平移）→ 阶段四（但本阶段 `useImageViewer` 预留扩展口）。
- 字段分组 Tab、快速导航、页脚图标 → 阶段二。
- TTS 脚本编辑器、牌组构筑选项 → 阶段三。
- 渲染引擎、导出链、Rust 侧任何改动。

## 三、约束（硬性，违反不许合入）

遵循 `app/ARCHITECTURE.md`：

- features 切片，单文件 ≤ 300 行（`pnpm lint:size` 强制）；
- 视觉只从 `shared/theme/tokens` 取，组件内禁止硬编码色值/间距/字号；
- feature 之间禁止互相 import，跨 feature 经 `shared/store` 或上层装配传 props；
- 禁止 `any`；事件回调命名 `onXxx`、处理器 `handleXxx`；
- 阿卡姆主题：禁止裸用默认蓝 `#1677ff`、禁止紫色渐变、禁止彩虹 tag。

## 四、组件与文件架构

### 4.1 `features/card-preview/`（重构为多文件）

现状链路 `ImagePreviewPanel → BoxPositionOverlay → <img>`，图片用 CSS `maxWidth/maxHeight`
适应、坐标点按原图百分比叠在 `<img>` 上、无任何缩放/平移/复制。重构为：

- **`useImageViewer.ts`【新】**　视图变换 hook。
  - 状态：`scale`、`offsetX`、`offsetY`、`userControlled`。
  - 行为：`zoomIn/zoomOut`（±0.2）、`reset`（→100%）、`fit`（按容器算适应缩放并回自动态）、
    滚轮缩放（±0.1）、鼠标拖拽平移。
  - 自动适应：监听 `imageKey` 变化（见 §5.1）时重算 fit、清零 offset、`userControlled=false`；
    任何用户缩放/平移/按钮操作置 `userControlled=true`。
  - 缩放范围钳制 0.1–5。
  - 触控手势接口预留（`onTouchStart/Move/End` 占位，阶段四实现），本阶段不接线。
  - 纯数学（fit 计算、缩放钳制）抽成可单测的纯函数。
- **`PreviewToolbar.tsx`【新】**　放大 / 缩小 / 百分比(点击复位) / 适应窗口 / 复制到剪贴板。
  - 复制逻辑移植旧版 `copyImageToClipboard`：`fetch(dataURL) → blob`，JPG 自动转 PNG
    （`createImageBitmap` 优先、`<img>+canvas` 回退），再 `navigator.clipboard.write([ClipboardItem])`；
    按 `NotAllowedError` / 拉取失败 / 格式非法 / 通用 分别给中文提示。
  - Tauri webview 剪贴板回退见 §6 风险。
- **`PreviewViewer.tsx`【新】**　relative 容器，内部一层 `transform: scale() translate()`
  同时包住 `<img>` 与坐标点层，确保点随缩放/平移对齐。
- **`ImagePreviewPanel.tsx`【瘦身】**　仅装配：`PanelHeader` + 正背 `Segmented` + `PreviewViewer`
  + `PreviewToolbar` + 错误/空态/加载态。加载态保留但视觉收敛为阿卡姆风（替掉无意义的紫色玻璃，
  用简洁 spinner 或卡形骨架）。
- **`BoxPositionOverlay.tsx`【调整】**　去掉自带 `<img>`，改为接收 viewer 注入的原图 natural
  尺寸、只渲染坐标点层（点击复制坐标逻辑保留；新增拖拽阈值判定避免误触，见 §5.2）。

### 4.2 `features/card-form/`（控件 + 提示）

- **`controls/RuneDial.tsx`【重做呈现层】**
  - 收起态：32px 圆形 chip，身份色描边，居中显示 `displayValue(theme, value)`。
  - 展开态：点击触发 Ant `Popover`，内容为紧凑选值浮层——数字网格 + `无(-1)` /
    `X 或 ♾(-2，按 theme)` / `定制(level 的 -2)` + 自定义输入框（`theme !== 'level'` 才有）。
  - 选值即关闭 Popover；自定义输入 Enter 或失焦经 `clampInput(theme, raw)` 确认。
  - **复用** `runeDialConfig` 的 `dialButtons / displayValue / clampInput` 全部取值/范围/特殊值语义，
    仅替换呈现层；删除旧的 220px 大盘、`zIndex:100` 叠放、`document click` 监听、`DIAL_OPEN_EVENT`
    互斥逻辑（由 Popover 原生外部点击关闭替代）。
- **`controls/runeDialConfig.ts`【微调】**
  - 身份色收敛为低饱和阿卡姆版，新增到 `shared/theme/tokens` 的 `stat` 色组（暗/亮各一套），
    供 RuneDial 引用，不再在配置里裸写高饱和 `#3b6ea5` 等（避免违反禁裸蓝规范）。
    建议初值（实现时对主题微调）：暗色 health `#a85a4e` / sanity `#5a7a9c` / level `#b8923e` /
    cost `#6e8a52`；亮色对应压暗版。
  - 去掉 emoji（`➖♾️🧩✎`），改克制符号或文字标签（如 `—` / `∞` / `定制` / `自定义`）。
- **`shared/ui/FieldHelp.tsx`【新，通用展示件】**
  - 渲染 `label + ⓘ + Popover`；Popover 内容 `white-space: pre-wrap` 容纳多行 `bodyTip`；
    hover + click 双触发。
  - `FormEditPanel` 的 `Form.Item` 用它替掉 `help={f.helpText}` 平铺；仅当字段有 `helpText` 时显示 ⓘ。
  - 顺带统一 `controls/CardTagsEditor.tsx` 那条平铺的 `Typography.Paragraph` 说明（同款气泡）。

## 五、关键行为与边界

### 5.1 自动适应 vs 用户控制（最关键）

预览每编辑 500ms 防抖重渲一次（见 `usePreview.ts`），**绝不能每次重渲都把用户的缩放/平移弹回**。

- 定义 `imageKey = ${currentPath}:${side}`：同卡同面的反复重渲间**稳定不变**，只有切卡/切面才变。
- `imageKey` 变化 → 触发自动适应（重算 fit、清零 offset、`userControlled=false`）。
- 用户一旦滚轮/拖拽/点缩放按钮 → `userControlled=true`，后续重渲保持其视图。
- 「适应窗口」按钮 → 重算 fit 并回到自动态（`userControlled=false`），对等旧 `fitToContainer`。

### 5.2 坐标点交互

- 点放进 transform 容器内，按原图百分比定位，随缩放/平移对齐。
- 区分「点击复制坐标」与「在点上起手拖拽平移」：按下到抬起位移超过阈值（约 4px）视为拖拽、不复制。
- 背面（`side === 'back'`）不渲染坐标点（沿用现逻辑：box_position 仅来自正面升级卡渲染）。

### 5.3 符文控件值语义（零回归）

- 取值范围：health/sanity 数字 1–9 + 无 + ♾ + 自定义 1–99；cost 0–9 + 无 + X + 自定义 0–99；
  level 0–5 + 无 + 定制（无自定义输入）。全部由 `runeDialConfig` 既有函数决定，不改语义。
- 写回经 store 的 `updateSideField`，与现有保存/重渲链路一致。

### 5.4 状态与空态

- 无图 / 渲染错误 / 加载中三态保留；错误用现有 `Alert`，加载态视觉收敛。

## 六、风险与验证项

- **Tauri webview 剪贴板**：`navigator.clipboard.write(ClipboardItem)` 在 Tauri webview 下可能
  受安全上下文/权限限制。实现时**先实测**；若不可用，回退到 Tauri 剪贴板插件
  （`@tauri-apps/plugin-clipboard-manager` 的 `writeImage`）。设计上把复制实现封一层，便于切换。
- **坐标点对齐**：缩放/平移后逐一核对升级卡坐标点是否仍精确贴合（手动冒烟必查项）。

## 七、测试与门禁

- **既有门禁（必过）**：`pnpm build`（tsc 严格零错误）、`pnpm lint:size`（≤300 行）、
  `pnpm lint`（eslint、无 `any`）。
- **新增轻量单测（vitest）**：新增 `vitest` dev 依赖与最小配置；覆盖纯逻辑——
  `useImageViewer` 的 fit 计算与缩放钳制、`runeDialConfig` 的 `clampInput`。交互组件不强制组件测试。
- **红线**：阶段一纯前端、不碰 Rust 渲染，`tools/check_parity.sh` 应保持 154/154——阶段末仍跑一次确认。
- **手动冒烟清单**：
  1. 取一张带生命/理智/费用/等级的卡（如支援/调查员）：转盘 chip 点开浮层设值 → 写回 JSON、预览重渲、
     收起态显示正确；特殊值（无/X/♾/定制）与自定义输入都正常。
  2. 预览：放大/缩小/百分比复位/适应窗口/复制 全部可用；滚轮缩放、拖拽平移顺滑。
  3. 编辑字段触发重渲时，用户已设的缩放/平移**不被弹回**；切卡/切面则自动适应。
  4. 升级卡坐标点随缩放对齐、点击复制坐标、拖拽不误触。
  5. ⓘ 浮层正确显示字段提示，含多行 `bodyTip` 不局促。

## 八、成功标准（阶段出口）

- 上述门禁全绿 + 手动冒烟清单全过；
- 预览面板交互对齐原版（缩放/缩小/百分比/适应/复制/滚轮/拖拽），无遗漏；
- 生命/理智/费用/等级控件占地降到单行输入级（收起 32px），值语义零回归；
- 字段提示不再平铺，统一为 ⓘ + Popover；
- `check_parity.sh` 154/154 保持绿。

## 九、涉及文件清单

- 改：`app/src/features/card-preview/ImagePreviewPanel.tsx`、`BoxPositionOverlay.tsx`
- 新：`app/src/features/card-preview/useImageViewer.ts`、`PreviewToolbar.tsx`、`PreviewViewer.tsx`
- 改：`app/src/features/card-form/controls/RuneDial.tsx`、`runeDialConfig.ts`、`CardTagsEditor.tsx`、`FormEditPanel.tsx`
- 新：`app/src/shared/ui/FieldHelp.tsx`
- 改：`app/src/shared/theme/tokens.ts`（新增 `stat` 身份色组）
- 新：`app/`（vitest 配置 + 纯逻辑单测文件）
- 改：i18n 语言包（复制提示、字段提示触发等新增文案，zh/en 同步）
