# 阶段四：移动端 / 触控适配 设计

> 四阶段路线图最后一站。承接已合入 master 的阶段一/二/三-A/三-B。本阶段为**纯前端响应式 + 触控**改造：零渲染影响、不动 `src-tauri`，不初始化 Tauri 原生移动端。目标平台 = 响应式 Web + 触屏。

## 1. 背景与现状

编辑器现为桌面三栏横排（文件树 | 表单 | 预览），固定并列、无任何断点判断；外层还有可折叠侧边导航（200/56px）。在窄屏（手机/竖向平板）下三栏被挤爆，分割条仅听鼠标事件、触摸完全失效。

已核对的现状（探索结论）：

- `WorkspaceMain.tsx`：三栏水平 `Flex` + `ResizeSplitter`，宽度记 localStorage（`arkham-panel-left` / `arkham-panel-right`）。
- `WorkspacePage.tsx`：`Layout.Sider`（200/56 折叠）+ `Menu`（main/package/language/settings/about）+ `Layout.Content` 渲染对应区域。
- `ResizeSplitter.tsx`：只监听 `mousedown/mousemove/mouseup`，无触摸。
- 全仓**无** `@media` / `matchMedia` / touch 处理；`viewport` meta 已就位；`src-tauri/gen` 仅有 `schemas`，Tauri 移动端未初始化。

## 2. 设计原则（不可破）

1. **零渲染红线**：不改任何 `.rs` / `src-tauri/` / `crates/` / 字体文件。`git diff --name-only master...HEAD` 必须不含上述路径。
2. **桌面零回归**：所有改造点遵循 `if (isMobile) <移动端分支> else <现有桌面分支原样>`。≥768px 桌面布局逐字不变。
3. **断点单一信源**：唯一断点定义在 `useIsMobile`，不散落 `@media` 与组件内魔法数。
4. **复用而非重写**：三大面板（FileTreePanel / FormEditPanel / ImagePreviewPanel）原封不动复用，移动端只换外层容器。
5. **单文件 ≤300 行**；features 间不互相 import（共享走 shared/）；禁 `any`。

## 3. 断点机制

新建 `app/src/shared/hooks/useIsMobile.ts`：

- 常量 `MOBILE_QUERY = '(max-width: 767px)'`（< 768px 视为移动端）。
- `useIsMobile(): boolean` —— 用 React 19 `useSyncExternalStore` 订阅 `window.matchMedia(MOBILE_QUERY)` 的 `change` 事件。
  - `subscribe(cb)`：`mql.addEventListener('change', cb)`，返回 `removeEventListener`。
  - `getSnapshot()`：`mql.matches`。
  - `getServerSnapshot()`：返回 `false`（SSR/无 window 时按桌面处理；本工具为 CSR，仅作兜底）。
- 选用 `useSyncExternalStore` 而非 `useState`+`useEffect`，规避 React 19 的 `react-hooks/set-state-in-effect`，并保证订阅与快照一致。
- 不使用 AntD `Grid.useBreakpoint`（其断点语义与 token 体系耦合，且不便单点改阈值）。

```ts
import { useSyncExternalStore } from 'react'

/** 移动端断点：视口 < 768px。全应用唯一信源 */
export const MOBILE_QUERY = '(max-width: 767px)'

function subscribe(callback: () => void): () => void {
  const mql = window.matchMedia(MOBILE_QUERY)
  mql.addEventListener('change', callback)
  return () => mql.removeEventListener('change', callback)
}

function getSnapshot(): boolean {
  return window.matchMedia(MOBILE_QUERY).matches
}

function getServerSnapshot(): boolean {
  return false
}

/** 当前视口是否为移动端宽度 */
export function useIsMobile(): boolean {
  return useSyncExternalStore(subscribe, getSnapshot, getServerSnapshot)
}
```

## 4. 主编辑器外壳改造

### 4.1 外层导航（`WorkspacePage.tsx`）

桌面分支（`Layout.Sider` + `Menu`）原样保留。

新增：把当前内联在 Sider 里的菜单项**抽成单一 `navItems` 数组**（Sider 与移动端 Drawer 共用，避免两份漂移），复用现有 `workspace.sidebar.navItems.*` 文案，每项带 `mobileHidden?: boolean` 标记：

| key | 标签 | 移动端 |
|---|---|---|
| `main` | 主编辑器 | 显示 |
| `settings` | 设置 | 显示（本就单列轻页，天然适配） |
| `about` | 关于 | 显示（trivial） |
| `package` | 内容包 | `mobileHidden`（双栏 260px 列表 + 多 Tab/List/表单，窄屏割裂） |
| `language` | 语言 | `mobileHidden`（`Layout.Sider 220` + 字体/文本表格双栏） |

移动端分支：
- 隐藏 `Layout.Sider`。
- 顶栏左侧放 ☰ 按钮，点开 AntD `Drawer`（`placement="left"`），抽屉内装同一份 `Menu`，但菜单项为 `navItems.filter(i => !i.mobileHidden)`，并附「返回首页」与「主题切换」。
- 选中菜单项后自动关闭抽屉。
- **area 回落兜底**：`isMobile && 当前 area ∉ 移动可见集` 时，把 `area` 复位为 `'main'`，避免桌面停在「内容包/语言」后缩窗卡在隐藏页。

### 4.2 编辑区（`WorkspaceMain.tsx`）

```tsx
if (useIsMobile()) return <MobileWorkspace />
// 否则维持现有三栏 Flex + ResizeSplitter，逐字不变
```

### 4.3 三视图配置（`mobileViews.ts`，新建）

纯数据，描述底栏三视图（供 `MobileWorkspace` 渲染与单测）：

```ts
export type MobileViewId = 'file' | 'edit' | 'preview'

export interface MobileViewMeta {
  id: MobileViewId
  /** 底栏标签 i18n key */
  labelKey: string
  /** AntD 图标组件名（在 MobileWorkspace 内映射为实际图标） */
  icon: 'folder' | 'edit' | 'picture'
}

/** 底栏三视图，顺序即展示顺序：文件 → 编辑 → 预览 */
export const MOBILE_VIEWS: MobileViewMeta[] = [
  { id: 'file', labelKey: 'workspace.mobileTab.file', icon: 'folder' },
  { id: 'edit', labelKey: 'workspace.mobileTab.edit', icon: 'edit' },
  { id: 'preview', labelKey: 'workspace.mobileTab.preview', icon: 'picture' },
]
```

### 4.4 移动端工作区（`MobileWorkspace.tsx`，新建）

- 布局：单列整屏，纵向 `Flex`。主区按 `activeView` 渲染三大面板之一（占满宽高），底部固定 Tab 栏（`MOBILE_VIEWS` 映射为按钮，高亮 `activeView`）。
- 状态：`const [activeView, setActiveView] = useState<MobileViewId>('edit')`（默认进编辑）。
- **选卡自动切「编辑」**：在 `useEffect` 中订阅 zustand store 的「当前卡」变化；回调里 `if (有选中卡) setActiveView('edit')`。setState 发生在**订阅回调**中（非 effect 同步体），不触发 `react-hooks/set-state-in-effect`。effect 仅注册/注销订阅。
- 面板**直接复用** `FileTreePanel` / `FormEditPanel`（即 `CardFormPanel`）/ `ImagePreviewPanel`，不改其内部。
- 工具条取舍：保存/导出等操作**留在「编辑」视图内的现有工具条**（FormEditPanel/ExportButton 已含），不挤进底栏；底栏只承担三视图切换。

## 5. 触控分割条与首页打磨

### 5.1 `ResizeSplitter.tsx` 改 Pointer Events

现状只听鼠标事件。改为 Pointer Events（一套代码吃鼠标/触摸/触控笔）：

- `onPointerDown(e)`：`e.currentTarget.setPointerCapture(e.pointerId)`，记录起始 `clientX`，注册 `pointermove`（计算 delta 调用 `onDelta`）/`pointerup`（释放 capture、注销）。
- 容器加 `style={{ touchAction: 'none' }}`，避免拖动时页面滚动。
- 桌面拖拽行为不变（鼠标也走 pointer 事件）。移动端实际走 `MobileWorkspace`（无分割条），故此改动主要让**触屏笔电/平板的桌面布局**也能拖，顺手做掉。

### 5.2 `HomePage.tsx` 轻量响应式

- 操作按钮区 `Flex` 加 `wrap`，窄屏自动换行防溢出。
- 标题/间距收一档（相对单位）。
- 不加 `isMobile` 分支、不改结构，纯防溢出。

### 5.3 全局兜底

确保根容器不横向溢出、可纵向滚（仅在确有溢出处加 `maxWidth`/`overflow`，不大改）。

## 6. 文件结构

**新增**

| 文件 | 职责 |
|---|---|
| `app/src/shared/hooks/useIsMobile.ts` | `MOBILE_QUERY` + `useIsMobile()`，断点单一信源 |
| `app/src/features/workspace-shell/mobileViews.ts` | 底栏三视图配置（纯数据，可单测） |
| `app/src/features/workspace-shell/MobileWorkspace.tsx` | 单列 + 底栏三 Tab，选卡自动切编辑 |
| `app/src/features/workspace-shell/mobileViews.test.ts` | 三视图配置单测 |

**改动**

| 文件 | 改动 |
|---|---|
| `app/src/features/workspace-shell/WorkspacePage.tsx` | 抽 `navItems`（带 `mobileHidden`）；移动端隐 Sider、☰ + Drawer；area 回落兜底 |
| `app/src/features/workspace-shell/WorkspaceMain.tsx` | 移动端 `return <MobileWorkspace/>`，桌面分支原样 |
| `app/src/shared/ui/ResizeSplitter.tsx` | Pointer Events + `touchAction:none` |
| `app/src/features/home/HomePage.tsx` | Flex wrap 防溢出 |
| `app/src/shared/i18n/zh/workspace.ts` `en/workspace.ts` | **仅新增** `workspace.mobileTab.{file,edit,preview}`；抽屉菜单复用现有 `workspace.sidebar.navItems.*` 与 `workspace.sidebar.backToHome`，不新增 |

## 7. 测试

vitest（node 环境，纯逻辑）：

- `mobileViews.test.ts`：断言 `MOBILE_VIEWS` 的 id 集合 = `{file, edit, preview}`、顺序为 file→edit→preview、每项 `labelKey`/`icon` 非空。
- `useIsMobile`、`MobileWorkspace`、`ResizeSplitter` 依赖 `matchMedia` / DOM / Pointer 事件，node 环境不具备，**不写 DOM 测试**，靠 TypeScript 类型 + 手动验证（窄/宽视口切换、抽屉、底栏、触摸拖拽）。

## 8. 出口红线（全绿才合，与前几阶段一致）

1. `pnpm --dir app build` 通过（tsc -b + vite）。
2. `pnpm --dir app lint:size` 通过（所有触改文件 ≤300 行）。
3. `pnpm --dir app test` 通过（含新增 `mobileViews.test.ts`）。
4. 触改文件**无新增** eslint 错误（baseline 7 条不变）。
5. **零渲染红线**：`git diff --name-only master...HEAD` 不含 `.rs` / `src-tauri/` / `crates/` / 字体文件。

## 9. 非目标（YAGNI）

- 不初始化 Tauri 原生移动端（无 `src-tauri/gen/android|ios`）。
- 不为内容包/语言页做移动端专属布局（导航直接隐藏；resize 边界仅保证不横向溢出）。
- 不引入手势库、不做 swipe 切视图（底栏点按足够）。
- 不改三大面板内部实现。
