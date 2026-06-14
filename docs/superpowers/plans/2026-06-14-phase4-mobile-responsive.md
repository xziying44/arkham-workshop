# 阶段四：移动端 / 触控适配 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 让桌面三栏编辑器在窄屏（手机/竖向平板）下可用——纯前端响应式 + 触控，零渲染影响、桌面布局逐字不变。

**Architecture:** 唯一断点信源 `useIsMobile`（`useSyncExternalStore` 订阅 matchMedia）；`WorkspaceMain` 移动端切到新 `MobileWorkspace`（单列 + 底栏三视图）；`WorkspacePage` 移动端把侧栏导航收进 ☰ 抽屉并裁剪不适配项；`ResizeSplitter` 升级 Pointer Events 获得触摸能力；`HomePage` 加 `wrap` 防溢出。所有改造点 `if (isMobile) <移动端分支> else <现有桌面分支原样>`。

**Tech Stack:** React 19 + TypeScript + Ant Design 6 + Zustand + i18next + Vite + vitest（node 环境）。

---

## 前置：建分支

不使用 worktree，沿用前几阶段模式——在主检出新建 feature 分支后再实现。

```bash
cd /Users/xziying/project/arkham/arkham-workshop
git checkout master
git checkout -b feat/phase4-mobile-responsive
```

## 门禁（每个任务的验证命令前缀）

脚本位于 `app/package.json`，根目录无 `package.json`，统一用 `pnpm --dir app <script>`：

- `pnpm --dir app build`（tsc -b + vite build）
- `pnpm --dir app test`（vitest run，仅 `src/**/*.test.ts`，node 环境）
- `pnpm --dir app lint:size`（src 下单文件 ≤300 行）

最终出口红线见 Task 9。

---

## Task 1: 补移动端底栏 i18n 文案

先加文案，避免后续 `mobileViews` 测试解析 key 时报错（前几阶段曾因 i18n 滞后于引用它的测试而失败）。

**Files:**
- Modify: `app/src/shared/i18n/zh/workspace.ts`
- Modify: `app/src/shared/i18n/en/workspace.ts`

- [ ] **Step 1: zh 增 `mobileTab` 块**

在 `app/src/shared/i18n/zh/workspace.ts` 的 `main` 块之后（对象内）增加 `mobileTab`：

```ts
export default {
  sidebar: {
    title: '工作空间',
    navItems: {
      workspace: '工作区',
      contentPackage: '内容包管理',
      languageConfig: '多语言卡牌支持',
      settings: '设置',
      about: '关于'
    },
    backToHome: '返回首页'
  },
  main: {
    title: '工作空间',
    welcome: '欢迎使用阿卡姆印牌姬工作空间'
  },
  // 移动端底部三视图切换标签
  mobileTab: {
    file: '文件',
    edit: '编辑',
    preview: '预览'
  },
}
```

- [ ] **Step 2: en 增 `mobileTab` 块**

在 `app/src/shared/i18n/en/workspace.ts` 的 `main` 块之后增加：

```ts
  main: {
    title: 'Workspace',
    welcome: 'Welcome to Arkham Card Maker Workspace'
  },
  // 移动端底部三视图切换标签
  mobileTab: {
    file: 'Files',
    edit: 'Edit',
    preview: 'Preview'
  }
}
```

注意：en 文件原 `main` 块后无逗号，新增 `mobileTab` 时给 `main` 块补尾逗号。

- [ ] **Step 3: 构建校验**

Run: `pnpm --dir app build`
Expected: 成功，无 TS 错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/shared/i18n/zh/workspace.ts app/src/shared/i18n/en/workspace.ts
git commit -m "补移动端底栏三视图 i18n 文案"
```

---

## Task 2: 断点单一信源 useIsMobile

**Files:**
- Create: `app/src/shared/hooks/useIsMobile.ts`

无单测：node 环境无 `window.matchMedia`，依规格不写 DOM 测试，靠 tsc 类型 + 手测。

- [ ] **Step 1: 创建 hook**

创建 `app/src/shared/hooks/useIsMobile.ts`：

```ts
// 移动端断点：视口 < 768px。全应用唯一信源，规避散落的 @media
import { useSyncExternalStore } from 'react'

/** 移动端断点媒体查询；< 768px 视为移动端 */
export const MOBILE_QUERY = '(max-width: 767px)'

/** 订阅媒体查询变化，回调在断点跨越时触发 */
function subscribe(callback: () => void): () => void {
  const mql = window.matchMedia(MOBILE_QUERY)
  mql.addEventListener('change', callback)
  return () => mql.removeEventListener('change', callback)
}

/** 读取当前是否命中移动端断点 */
function getSnapshot(): boolean {
  return window.matchMedia(MOBILE_QUERY).matches
}

/** SSR / 无 window 兜底，按桌面处理（本工具为 CSR，仅防御） */
function getServerSnapshot(): boolean {
  return false
}

/** 当前视口是否为移动端宽度（响应式，断点跨越时自动重渲染） */
export function useIsMobile(): boolean {
  return useSyncExternalStore(subscribe, getSnapshot, getServerSnapshot)
}
```

- [ ] **Step 2: 构建校验**

Run: `pnpm --dir app build`
Expected: 成功。

- [ ] **Step 3: 提交**

```bash
git add app/src/shared/hooks/useIsMobile.ts
git commit -m "新增 useIsMobile 移动端断点单信源"
```

---

## Task 3: 底栏三视图配置 mobileViews（TDD）

**Files:**
- Create: `app/src/features/workspace-shell/mobileViews.ts`
- Test: `app/src/features/workspace-shell/mobileViews.test.ts`

- [ ] **Step 1: 写失败测试**

创建 `app/src/features/workspace-shell/mobileViews.test.ts`：

```ts
import { describe, it, expect } from 'vitest'
import zh from '../../shared/i18n/zh/workspace'
import { MOBILE_VIEWS } from './mobileViews'

/** 按点路径解析 zh 文案；key 形如 'workspace.mobileTab.file' */
function resolve(key: string): unknown {
  const path = key.replace(/^workspace\./, '').split('.')
  return path.reduce<unknown>(
    (acc, k) => (acc && typeof acc === 'object' ? (acc as Record<string, unknown>)[k] : undefined),
    zh,
  )
}

describe('MOBILE_VIEWS', () => {
  it('按 文件→编辑→预览 顺序定义三视图', () => {
    expect(MOBILE_VIEWS.map((v) => v.id)).toEqual(['file', 'edit', 'preview'])
  })

  it('每个视图的 labelKey 在 zh 文案中可解析为字符串', () => {
    for (const v of MOBILE_VIEWS) {
      expect(typeof resolve(v.labelKey)).toBe('string')
    }
  })

  it('每个视图的 icon 在允许集合内', () => {
    const allowed = ['folder', 'edit', 'picture']
    for (const v of MOBILE_VIEWS) {
      expect(allowed).toContain(v.icon)
    }
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm --dir app test -- mobileViews`
Expected: FAIL（`Cannot find module './mobileViews'`）。

- [ ] **Step 3: 实现配置**

创建 `app/src/features/workspace-shell/mobileViews.ts`：

```ts
// 移动端底部三视图配置（纯数据，供 MobileWorkspace 渲染与单测）
export type MobileViewId = 'file' | 'edit' | 'preview'

export interface MobileViewMeta {
  id: MobileViewId
  /** 底栏标签 i18n key */
  labelKey: string
  /** 图标标识，在 MobileWorkspace 内映射为实际 AntD 图标 */
  icon: 'folder' | 'edit' | 'picture'
}

/** 底栏三视图，顺序即展示顺序：文件 → 编辑 → 预览 */
export const MOBILE_VIEWS: MobileViewMeta[] = [
  { id: 'file', labelKey: 'workspace.mobileTab.file', icon: 'folder' },
  { id: 'edit', labelKey: 'workspace.mobileTab.edit', icon: 'edit' },
  { id: 'preview', labelKey: 'workspace.mobileTab.preview', icon: 'picture' },
]
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm --dir app test -- mobileViews`
Expected: PASS（3 个用例）。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/workspace-shell/mobileViews.ts app/src/features/workspace-shell/mobileViews.test.ts
git commit -m "新增移动端底栏三视图配置 + 单测"
```

---

## Task 4: 移动端工作区 MobileWorkspace

单列整屏 + 底栏三视图切换；选卡后自动切「编辑」视图（经 store 订阅，setState 在订阅回调中，不触发 `react-hooks/set-state-in-effect`）。三大面板原封不动复用。

**Files:**
- Create: `app/src/features/workspace-shell/MobileWorkspace.tsx`

- [ ] **Step 1: 创建组件**

创建 `app/src/features/workspace-shell/MobileWorkspace.tsx`：

```tsx
// 移动端工作区：单列整屏 + 底部三视图切换（文件 / 编辑 / 预览）
import { useEffect, useState, type ReactNode } from 'react'
import { Flex } from 'antd'
import { EditOutlined, FolderOutlined, PictureOutlined } from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { FileTreePanel } from '../file-tree'
import { CardFormPanel as FormEditPanel } from '../card-form'
import { CardPreviewPanel as ImagePreviewPanel } from '../card-preview'
import { useWorkspaceStore } from '../../shared/store/workspace'
import { MOBILE_VIEWS, type MobileViewId, type MobileViewMeta } from './mobileViews'

/** 图标标识 → AntD 图标 */
const ICONS: Record<MobileViewMeta['icon'], ReactNode> = {
  folder: <FolderOutlined />,
  edit: <EditOutlined />,
  picture: <PictureOutlined />,
}

export default function MobileWorkspace() {
  const { t } = useTranslation()
  const [activeView, setActiveView] = useState<MobileViewId>('edit')

  // 选中新卡后自动切到「编辑」视图；订阅回调中 setState，不在 effect 同步体
  useEffect(() => {
    return useWorkspaceStore.subscribe((state, prev) => {
      if (state.currentPath && state.currentPath !== prev.currentPath) {
        setActiveView('edit')
      }
    })
  }, [])

  return (
    <Flex vertical style={{ height: '100%' }}>
      {/* 主区：按当前视图渲染对应面板，占满剩余空间 */}
      <div style={{ flex: 1, minHeight: 0, overflow: 'auto' }}>
        {activeView === 'file' && <FileTreePanel />}
        {activeView === 'edit' && <FormEditPanel />}
        {activeView === 'preview' && <ImagePreviewPanel />}
      </div>

      {/* 底栏：三视图切换 */}
      <Flex style={{ borderTop: '1px solid var(--ak-border-subtle)', flexShrink: 0 }}>
        {MOBILE_VIEWS.map((v) => {
          const active = v.id === activeView
          return (
            <button
              key={v.id}
              type="button"
              onClick={() => setActiveView(v.id)}
              style={{
                flex: 1,
                display: 'flex',
                flexDirection: 'column',
                alignItems: 'center',
                gap: 2,
                padding: '8px 0',
                border: 'none',
                cursor: 'pointer',
                background: active ? 'var(--ak-bg-panel)' : 'transparent',
                color: active ? 'var(--ak-accent)' : 'inherit',
                fontSize: 12,
              }}
            >
              <span style={{ fontSize: 18 }}>{ICONS[v.icon]}</span>
              {t(v.labelKey)}
            </button>
          )
        })}
      </Flex>
    </Flex>
  )
}
```

- [ ] **Step 2: 构建 + 行数校验**

Run: `pnpm --dir app build && pnpm --dir app lint:size`
Expected: 均通过（文件 < 300 行）。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/workspace-shell/MobileWorkspace.tsx
git commit -m "新增移动端单列底栏三视图工作区"
```

---

## Task 5: WorkspaceMain 移动端分支

**Files:**
- Modify: `app/src/features/workspace-shell/WorkspaceMain.tsx:1-12`

- [ ] **Step 1: 加移动端早返回**

在 `WorkspaceMain.tsx` 顶部导入 `useIsMobile` 与 `MobileWorkspace`，并在函数体最前面加分支。改动后文件头部与函数开头如下（其余三栏代码逐字不动）：

```tsx
// 主编辑器三栏：文件树 | 表单编辑 | 图像预览（对等旧 WorkspaceMain.vue 桌面布局）
import { useState } from 'react'
import { Flex } from 'antd'
import { FileTreePanel } from '../file-tree'
import { CardFormPanel as FormEditPanel } from '../card-form'
import { CardPreviewPanel as ImagePreviewPanel } from '../card-preview'
import ResizeSplitter from '../../shared/ui/ResizeSplitter'
import { useIsMobile } from '../../shared/hooks/useIsMobile'
import MobileWorkspace from './MobileWorkspace'

const LEFT_KEY = 'arkham-panel-left'
const RIGHT_KEY = 'arkham-panel-right'

export default function WorkspaceMain() {
  const isMobile = useIsMobile()

  // 面板宽度（px），持久化复刻旧交互
  const [leftWidth, setLeftWidth] = useState(() =>
    Number(localStorage.getItem(LEFT_KEY)) || 260,
  )
  const [rightWidth, setRightWidth] = useState(() =>
    Number(localStorage.getItem(RIGHT_KEY)) || 420,
  )

  // 移动端：单列底栏三视图；桌面：维持三栏分割布局
  if (isMobile) return <MobileWorkspace />

  return (
    <Flex style={{ height: '100%' }}>
      {/* …以下三栏代码保持不变… */}
```

> 注意：`useState` 两个 hook 必须在 `if (isMobile)` 早返回之前声明（React Hooks 规则：hook 不可在条件后调用）。本改动已把 `useIsMobile()` 与两个 `useState` 都放在早返回之前，符合规则。

- [ ] **Step 2: 构建 + lint 校验**

Run: `pnpm --dir app build && pnpm --dir app lint:size`
Expected: 通过。

- [ ] **Step 3: 触改文件 eslint 校验**

Run: `pnpm --dir app exec eslint src/features/workspace-shell/WorkspaceMain.tsx`
Expected: 无新增错误（该文件原本无 baseline 错误，应 0 报错）。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/workspace-shell/WorkspaceMain.tsx
git commit -m "WorkspaceMain 移动端切到 MobileWorkspace"
```

---

## Task 6: WorkspacePage 移动端 ☰ 抽屉导航 + 裁剪 + area 回落

桌面 `Layout.Sider` 分支保留；移动端隐藏 Sider，顶栏 ☰ 唤出 `Drawer` 装同一份（裁剪后的）导航。导航项抽成单一 `navItems`，桌面/抽屉共用。area 用派生 `effectiveArea` 回落，避免桌面停在隐藏页后缩窗卡死。

**Files:**
- Modify: `app/src/features/workspace-shell/WorkspacePage.tsx`（整文件重写）

- [ ] **Step 1: 重写组件**

将 `app/src/features/workspace-shell/WorkspacePage.tsx` 整体替换为：

```tsx
// 工作区容器：侧边栏导航（主编辑器/内容包/语言/设置/关于），对等旧 WorkspacePage.vue
// 移动端：隐藏侧栏，顶栏 ☰ 唤出抽屉装裁剪后的导航
import { useState, type ReactNode } from 'react'
import { Layout, Menu, Button, Drawer, Flex, Typography } from 'antd'
import {
  ArrowLeftOutlined,
  AppstoreOutlined,
  EditOutlined,
  InfoCircleOutlined,
  MenuOutlined,
  MoonOutlined,
  SettingOutlined,
  SunOutlined,
  TranslationOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import WorkspaceMain from './WorkspaceMain'
import { PackageEditorPage } from '../package-editor'
import { LanguageConfigPage } from '../language-config'
import { SettingsPage as Settings } from '../settings'
import About from './About'
import { useIsMobile } from '../../shared/hooks/useIsMobile'

interface Props {
  mode: 'file' | 'folder'
  projectPath: string
  projectName: string
  dark: boolean
  onToggleTheme: () => void
  onNavigateToHome: () => void
}

type AreaKey = 'main' | 'package' | 'language' | 'settings' | 'about'

interface NavItem {
  key: AreaKey
  icon: ReactNode
  labelKey: string
  /** 移动端隐藏（重布局/双栏，不适配窄屏） */
  mobileHidden?: boolean
}

// 导航项单一信源：桌面 Sider 与移动端 Drawer 共用
const NAV_ITEMS: NavItem[] = [
  { key: 'main', icon: <EditOutlined />, labelKey: 'workspace.sidebar.navItems.workspace' },
  { key: 'package', icon: <AppstoreOutlined />, labelKey: 'workspace.sidebar.navItems.contentPackage', mobileHidden: true },
  { key: 'language', icon: <TranslationOutlined />, labelKey: 'workspace.sidebar.navItems.languageConfig', mobileHidden: true },
  { key: 'settings', icon: <SettingOutlined />, labelKey: 'workspace.sidebar.navItems.settings' },
  { key: 'about', icon: <InfoCircleOutlined />, labelKey: 'workspace.sidebar.navItems.about' },
]

export default function WorkspacePage(props: Props) {
  const { t } = useTranslation()
  const isMobile = useIsMobile()
  const [area, setArea] = useState<AreaKey>('main')
  const [drawerOpen, setDrawerOpen] = useState(false)

  // 移动端可见的导航项与 area；停在隐藏页时回落到主编辑器
  const visibleItems = isMobile ? NAV_ITEMS.filter((n) => !n.mobileHidden) : NAV_ITEMS
  const effectiveArea: AreaKey =
    isMobile && !visibleItems.some((n) => n.key === area) ? 'main' : area

  const handleSelect = (key: AreaKey) => {
    setArea(key)
    setDrawerOpen(false)
  }

  // 导航菜单（桌面/抽屉共用）
  const navMenu = (
    <Menu
      mode="inline"
      selectedKeys={[effectiveArea]}
      onClick={({ key }) => handleSelect(key as AreaKey)}
      items={visibleItems.map((n) => ({ key: n.key, icon: n.icon, label: t(n.labelKey) }))}
      style={{ flex: 1, borderInlineEnd: 'none' }}
    />
  )

  // 侧栏/抽屉主体：返回首页 + 项目名 + 导航 + 主题切换
  const sidebarBody = (
    <Flex vertical style={{ height: '100%' }}>
      <Button
        type="text"
        icon={<ArrowLeftOutlined />}
        style={{ margin: 8, textAlign: 'left' }}
        onClick={props.onNavigateToHome}
      >
        {t('workspace.sidebar.backToHome')}
      </Button>
      <Typography.Text
        ellipsis
        className="ak-display"
        type="secondary"
        style={{ padding: '0 16px 8px' }}
        title={props.projectPath}
      >
        {props.projectName}
      </Typography.Text>
      {navMenu}
      <Button
        type="text"
        icon={props.dark ? <SunOutlined /> : <MoonOutlined />}
        style={{ margin: 8 }}
        onClick={props.onToggleTheme}
      />
    </Flex>
  )

  const content = (
    <Layout.Content style={{ height: '100%', overflow: 'hidden' }}>
      {effectiveArea === 'main' && <WorkspaceMain />}
      {effectiveArea === 'package' && <PackageEditorPage />}
      {effectiveArea === 'language' && <LanguageConfigPage />}
      {effectiveArea === 'settings' && <Settings />}
      {effectiveArea === 'about' && <About />}
    </Layout.Content>
  )

  // 移动端：顶栏 ☰ + 抽屉，无固定侧栏
  if (isMobile) {
    return (
      <Layout style={{ height: '100%' }}>
        <Flex
          align="center"
          gap={8}
          style={{ padding: 8, borderBottom: '1px solid var(--ak-border-subtle)', flexShrink: 0 }}
        >
          <Button type="text" icon={<MenuOutlined />} onClick={() => setDrawerOpen(true)} />
          <Typography.Text ellipsis className="ak-display" type="secondary">
            {props.projectName}
          </Typography.Text>
        </Flex>
        <Drawer
          placement="left"
          open={drawerOpen}
          onClose={() => setDrawerOpen(false)}
          width={240}
          styles={{ body: { padding: 0 } }}
        >
          {sidebarBody}
        </Drawer>
        {content}
      </Layout>
    )
  }

  // 桌面：固定可折叠侧栏（逐字保留原布局）
  return (
    <Layout style={{ height: '100%' }}>
      <Layout.Sider
        width={200}
        collapsible
        collapsedWidth={56}
        style={{ borderRight: '1px solid var(--ak-border-subtle)' }}
      >
        {sidebarBody}
      </Layout.Sider>
      {content}
    </Layout>
  )
}
```

> 说明：桌面分支视觉等价于原实现——侧栏内容（返回首页/项目名/Menu/主题按钮）一字未改，只是抽成 `sidebarBody` 复用；`Menu` 原 `style={{ flex: 1 }}` 增补 `borderInlineEnd:'none'` 仅去掉 Menu 自带右边框（侧栏已有 `borderRight`），不影响布局。

- [ ] **Step 2: 构建 + 行数校验**

Run: `pnpm --dir app build && pnpm --dir app lint:size`
Expected: 通过（文件 < 300 行）。

- [ ] **Step 3: 触改文件 eslint 校验**

Run: `pnpm --dir app exec eslint src/features/workspace-shell/WorkspacePage.tsx`
Expected: 无新增错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/workspace-shell/WorkspacePage.tsx
git commit -m "WorkspacePage 移动端 ☰ 抽屉导航 + 裁剪 + area 回落"
```

---

## Task 7: ResizeSplitter 改 Pointer Events

一套 Pointer Events 同时吃鼠标/触摸/触控笔；`touchAction:none` 阻止拖动时页面滚动。桌面鼠标拖拽行为不变。

**Files:**
- Modify: `app/src/shared/ui/ResizeSplitter.tsx`（整文件重写）

- [ ] **Step 1: 重写组件**

将 `app/src/shared/ui/ResizeSplitter.tsx` 整体替换为：

```tsx
// 面板拖拽分割条（复刻旧 ResizeSplitter.vue 交互）；Pointer Events 兼容鼠标/触摸/触控笔
import { useRef } from 'react'

interface Props {
  onDelta: (dx: number) => void
}

export default function ResizeSplitter({ onDelta }: Props) {
  const lastX = useRef(0)

  const onPointerDown = (e: React.PointerEvent) => {
    const el = e.currentTarget
    el.setPointerCapture(e.pointerId)
    lastX.current = e.clientX
    const move = (ev: PointerEvent) => {
      onDelta(ev.clientX - lastX.current)
      lastX.current = ev.clientX
    }
    const up = (ev: PointerEvent) => {
      el.releasePointerCapture(ev.pointerId)
      el.removeEventListener('pointermove', move)
      el.removeEventListener('pointerup', up)
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
    }
    el.addEventListener('pointermove', move)
    el.addEventListener('pointerup', up)
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
  }

  return (
    <div
      onPointerDown={onPointerDown}
      style={{
        width: 5,
        cursor: 'col-resize',
        background: 'rgba(128,128,128,0.15)',
        flexShrink: 0,
        touchAction: 'none',
      }}
    />
  )
}
```

> 说明：`setPointerCapture` 后 `pointermove/pointerup` 会持续派发到捕获元素 `el`，故监听挂在 `el` 上即可；松手 `releasePointerCapture` 并注销。鼠标也走 pointer 事件，桌面拖拽阈值/手感不变。

- [ ] **Step 2: 构建 + lint 校验**

Run: `pnpm --dir app build && pnpm --dir app lint:size`
Expected: 通过。

- [ ] **Step 3: 触改文件 eslint 校验**

Run: `pnpm --dir app exec eslint src/shared/ui/ResizeSplitter.tsx`
Expected: 无新增错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/shared/ui/ResizeSplitter.tsx
git commit -m "ResizeSplitter 改 Pointer Events 支持触摸拖拽"
```

---

## Task 8: HomePage 防溢出

两列分栏加 `wrap` + 子项 `minWidth`：桌面宽屏单行不换行、布局逐字不变；窄屏宽度不足时换行堆叠、不横向溢出。**不加 isMobile 分支、不改结构**。

**Files:**
- Modify: `app/src/features/home/HomePage.tsx:50`、`:54-63`、`:92-93`

- [ ] **Step 1: 外层 Flex 加 wrap**

把 `HomePage.tsx` 的外层（第 50 行）：

```tsx
    <Flex style={{ height: '100%' }}>
```

改为：

```tsx
    <Flex wrap style={{ height: '100%' }}>
```

- [ ] **Step 2: 品牌区加 minWidth**

把品牌区 `Flex`（第 54-63 行）的 `style`：

```tsx
        style={{
          flex: '0 0 42%',
          padding: '0 56px',
          background: 'var(--ak-bg-panel)',
          borderRight: '1px solid var(--ak-border-subtle)',
        }}
```

改为（仅加 `minWidth`，其余不动）：

```tsx
        style={{
          flex: '0 0 42%',
          minWidth: 300,
          padding: '0 56px',
          background: 'var(--ak-bg-panel)',
          borderRight: '1px solid var(--ak-border-subtle)',
        }}
```

- [ ] **Step 3: 操作区加 minWidth**

把操作区 `Flex`（第 93 行）：

```tsx
      <Flex vertical style={{ flex: 1, padding: '48px 56px', overflow: 'auto' }}>
```

改为：

```tsx
      <Flex vertical style={{ flex: 1, minWidth: 300, padding: '48px 56px', overflow: 'auto' }}>
```

> 说明：桌面宽屏下两列均远宽于 300px，`wrap` 不触发、`minWidth` 不绑定，布局与原版逐字一致；窄屏（< ~600px）两列无法并排时 `wrap` 使其纵向堆叠，避免横向挤压/溢出。

- [ ] **Step 4: 构建 + lint 校验**

Run: `pnpm --dir app build && pnpm --dir app lint:size`
Expected: 通过。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/home/HomePage.tsx
git commit -m "HomePage 加 wrap+minWidth 防窄屏横向溢出"
```

---

## Task 9: 出口红线验证

全部门禁绿 + 零渲染红线，方可进入收尾。

- [ ] **Step 1: 构建**

Run: `pnpm --dir app build`
Expected: 成功（tsc -b + vite build 无错）。

- [ ] **Step 2: 行数检查**

Run: `pnpm --dir app lint:size`
Expected: `文件行数检查通过（≤300 行）`。

- [ ] **Step 3: 单测**

Run: `pnpm --dir app test`
Expected: 全部通过（含新增 `mobileViews` 3 用例）。

- [ ] **Step 4: 触改文件无新增 eslint 错误**

Run:
```bash
pnpm --dir app exec eslint \
  src/shared/hooks/useIsMobile.ts \
  src/features/workspace-shell/mobileViews.ts \
  src/features/workspace-shell/MobileWorkspace.tsx \
  src/features/workspace-shell/WorkspaceMain.tsx \
  src/features/workspace-shell/WorkspacePage.tsx \
  src/shared/ui/ResizeSplitter.tsx \
  src/features/home/HomePage.tsx \
  src/shared/i18n/zh/workspace.ts \
  src/shared/i18n/en/workspace.ts
```
Expected: 0 error（这些文件均非 baseline 7 条之列）。

- [ ] **Step 5: 零渲染红线**

Run: `git diff --name-only master...HEAD`
Expected: 仅含 `app/src/**` 与 `docs/superpowers/**`；**不含** `.rs` / `src-tauri/` / `crates/` / 字体文件。

- [ ] **Step 6: 手动验证清单（非阻塞，记录结果）**

在浏览器/窄视口手测（开发者工具响应式模式切到 375px 宽）：
1. 视口 < 768px：编辑器变单列，底栏出现「文件/编辑/预览」，点按可切；默认在「编辑」。
2. 在「文件」视图选中一张卡 → 自动跳到「编辑」视图。
3. 顶栏 ☰ 唤出抽屉，菜单只有「主编辑器/设置/关于」（无内容包/语言）；选中后抽屉关闭。
4. 桌面停在「内容包」→ 缩窗到移动端 → 自动回落到主编辑器，不卡空白。
5. 视口 ≥ 768px：恢复三栏，分割条鼠标可拖；触屏设备上手指可拖分割条。
6. 首页窄屏：品牌区与操作区纵向堆叠，无横向滚动条。

---

## 收尾

全部任务完成且 Task 9 出口红线全绿后：

- announce：使用 superpowers:finishing-a-development-branch 收尾。
- 默认沿用前几阶段：合回 master（本地 `--no-ff`），在合并结果上复跑 `pnpm --dir app test` 确认绿，删除 feature 分支。**不 push**（依 CLAUDE.md 需用户确认）。
