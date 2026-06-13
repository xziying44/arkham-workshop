# 阶段一实现计划：编辑器高频体感优化

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 补齐预览面板全部图像交互（缩放/平移/适应/复制），把过大的符文转盘瘦身为 32px chip + Popover，把平铺的字段提示改为标签旁 ⓘ + Popover。

**Architecture:** 纯前端改动（不碰 Rust 渲染）。预览自建 `transform: scale() translate()` 视图，`useImageViewer` hook 管变换/手势、`PreviewToolbar` 放控件、`PreviewViewer` 同层包住图片与坐标点。符文控件复用 `runeDialConfig` 取值逻辑仅换呈现层。新增轻量 vitest 只覆盖纯逻辑。

**Tech Stack:** React 19 + TypeScript + Ant Design 6 + Zustand + i18next + Tauri 2 + Vite 8；新增 vitest。包管理用 pnpm，工作目录 `app/`。

**规格来源：** `docs/superpowers/specs/2026-06-13-phase1-editor-ux-polish-design.md`

**全局约束（每个 UI 任务收尾必查）：** 单文件 ≤300 行（`pnpm lint:size`）、无 `any`（`pnpm lint`）、视觉只取 `shared/theme` 变量、feature 间不互相 import。所有提交信息用中文、动词开头、单任务单提交。

---

## Task 1: 接入 vitest 测试栈

**Files:**
- Modify: `app/package.json`
- Modify: `app/vite.config.ts`
- Create: `app/src/shared/__smoke__/runner.test.ts`

- [ ] **Step 1: 安装 vitest（项目本地 dev 依赖）**

Run（在 `app/` 目录）: `pnpm add -D vitest`
Expected: `package.json` devDependencies 出现 `vitest`，无报错。

- [ ] **Step 2: 写一个会失败的占位测试**

Create `app/src/shared/__smoke__/runner.test.ts`:

```ts
// 验证 vitest 运行器接通的占位测试
import { describe, it, expect } from 'vitest'

describe('vitest runner', () => {
  it('能做基本断言', () => {
    expect(1 + 1).toBe(3)
  })
})
```

- [ ] **Step 3: 配置 vite test 字段并加 test 脚本**

Modify `app/vite.config.ts` 为：

```ts
/// <reference types="vitest/config" />
import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// https://vite.dev/config/
export default defineConfig({
  plugins: [react()],
  test: {
    // 阶段一只测纯逻辑，无需 DOM 环境
    environment: 'node',
    include: ['src/**/*.test.ts'],
  },
})
```

Modify `app/package.json` 的 `scripts`，新增一行：

```json
    "test": "vitest run",
```

- [ ] **Step 4: 跑测试确认运行器工作且当前断言失败**

Run: `pnpm test`
Expected: 测试执行，`runner.test.ts` 报 1 个失败（`expected 2 to be 3`）——证明运行器接通。

- [ ] **Step 5: 修正占位断言为通过**

Modify `app/src/shared/__smoke__/runner.test.ts` 的断言为 `expect(1 + 1).toBe(2)`。

- [ ] **Step 6: 跑测试确认通过**

Run: `pnpm test`
Expected: 1 passed。

- [ ] **Step 7: 提交**

```bash
git add app/package.json app/vite.config.ts app/pnpm-lock.yaml app/src/shared/__smoke__/runner.test.ts
git commit -m "接入 vitest 测试栈（纯逻辑单测运行器）"
```

---

## Task 2: 新增符文身份色 token

把生命/理智/费用/等级的身份色收敛为低饱和阿卡姆版，落到主题唯一来源，供 RuneDial 引用。

**Files:**
- Modify: `app/src/shared/theme/tokens.ts`
- Modify: `app/src/shared/theme/global.css`

- [ ] **Step 1: 在 tokens.ts 的 dark 与 light 各加 stat 色组**

Modify `app/src/shared/theme/tokens.ts`：在 `dark` 对象 `borderSubtle` 之后加：

```ts
  // 数值控件身份色（低饱和，生命红/理智蓝/等级金/费用绿）
  statHealth: '#a85a4e',
  statSanity: '#5a7a9c',
  statLevel: '#b8923e',
  statCost: '#6e8a52',
```

在 `light` 对象 `borderSubtle` 之后加：

```ts
  statHealth: '#8f4439',
  statSanity: '#456284',
  statLevel: '#8a6a24',
  statCost: '#56723c',
```

- [ ] **Step 2: 在 global.css 同步 CSS 变量**

Modify `app/src/shared/theme/global.css`：在 `:root` 块 `--ak-border-subtle` 行后加：

```css
  --ak-stat-health: #a85a4e;
  --ak-stat-sanity: #5a7a9c;
  --ak-stat-level: #b8923e;
  --ak-stat-cost: #6e8a52;
```

在 `[data-theme='light']` 块 `--ak-border-subtle` 行后加：

```css
  --ak-stat-health: #8f4439;
  --ak-stat-sanity: #456284;
  --ak-stat-level: #8a6a24;
  --ak-stat-cost: #56723c;
```

- [ ] **Step 3: 构建确认无类型错误**

Run: `pnpm build`
Expected: tsc + vite 构建零错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/shared/theme/tokens.ts app/src/shared/theme/global.css
git commit -m "新增符文身份色 token（生命/理智/费用/等级低饱和阿卡姆版）"
```

---

## Task 3: runeDialConfig 去 emoji + clampInput 单测

保留全部取值/范围语义，仅把 emoji 文本换成克制符号，并补纯逻辑单测；身份色由硬编码改为引用 CSS 变量。

**Files:**
- Modify: `app/src/features/card-form/controls/runeDialConfig.ts`
- Create: `app/src/features/card-form/controls/runeDialConfig.test.ts`

- [ ] **Step 1: 写 clampInput / displayValue 的失败测试**

Create `app/src/features/card-form/controls/runeDialConfig.test.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { clampInput, displayValue } from './runeDialConfig'

describe('clampInput', () => {
  it('生命/理智自定义值钳制在 1-99', () => {
    expect(clampInput('health', 0)).toBe(1)
    expect(clampInput('health', 150)).toBe(99)
    expect(clampInput('sanity', 7)).toBe(7)
  })
  it('费用自定义值钳制在 0-99', () => {
    expect(clampInput('cost', -5)).toBe(0)
    expect(clampInput('cost', 200)).toBe(99)
  })
})

describe('displayValue（去 emoji 后的克制符号）', () => {
  it('-1 显示破折号', () => {
    expect(displayValue('health', -1)).toBe('–')
  })
  it('-2 按主题区分：费用 X / 等级 定 / 其余 ∞', () => {
    expect(displayValue('cost', -2)).toBe('X')
    expect(displayValue('level', -2)).toBe('定')
    expect(displayValue('sanity', -2)).toBe('∞')
  })
  it('普通数值原样', () => {
    expect(displayValue('health', 4)).toBe('4')
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test`
Expected: `displayValue` 相关断言失败（当前返回 emoji `➖/♾️/🧩`）。

- [ ] **Step 3: 修改 runeDialConfig：换符号 + 身份色改 CSS 变量**

Modify `app/src/features/card-form/controls/runeDialConfig.ts`：

将 `DIAL_COLORS` 整段替换为引用 CSS 变量的版本：

```ts
/** 主题辨识色：引用主题 CSS 变量（禁止硬编码色值，见 tokens.ts 的 stat 色组） */
export const DIAL_COLOR_VARS: Record<DialTheme, string> = {
  health: 'var(--ak-stat-health)',
  sanity: 'var(--ak-stat-sanity)',
  level: 'var(--ak-stat-level)',
  cost: 'var(--ak-stat-cost)',
}
```

将 `dialButtons` 中的 emoji 文本替换为克制文字（数字区不变）：

```ts
  switch (theme) {
    case 'health':
    case 'sanity':
      return [...digits(1, 9), { val: -1, txt: '无' }, { val: -2, txt: '∞' }, { val: 'edit', txt: '自定义' }]
    case 'cost':
      return [
        ...digits(1, 9),
        { val: 0, txt: '0' },
        { val: -1, txt: '无' },
        { val: -2, txt: 'X' },
        { val: 'edit', txt: '自定义' },
      ]
    case 'level':
      return [...digits(1, 5), { val: 0, txt: '0' }, { val: -1, txt: '无' }, { val: -2, txt: '定制' }]
  }
```

将 `displayValue` 替换为：

```ts
/** 核心区显示值（chip 紧凑显示，-1=破折号、-2 按主题区分） */
export function displayValue(theme: DialTheme, value: number): string {
  if (value === -1) return '–'
  if (value === -2) {
    if (theme === 'cost') return 'X'
    if (theme === 'level') return '定'
    return '∞'
  }
  return String(value)
}
```

删除文件顶部已不再使用的 `buttonPosition` 函数（新呈现层不用环形坐标）。

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test`
Expected: runeDialConfig.test.ts 全部 passed。

- [ ] **Step 5: 提交**

```bash
git add app/src/features/card-form/controls/runeDialConfig.ts app/src/features/card-form/controls/runeDialConfig.test.ts
git commit -m "符文配置去 emoji 改克制符号、身份色改引用 CSS 变量，并补纯逻辑单测"
```

---

## Task 4: RuneDial 重做为 chip + Popover

收起态 32px 圆形 chip，点击开 Ant Popover，浮层是紧凑选值网格 + 自定义输入。删除旧 220px 大盘与自管点击监听。

**Files:**
- Modify: `app/src/features/card-form/controls/RuneDial.tsx`（整文件重写）

- [ ] **Step 1: 整文件重写 RuneDial.tsx**

Replace `app/src/features/card-form/controls/RuneDial.tsx` 全文为：

```tsx
// 符文数值控件：32px chip 显示当前值，点击弹 Popover 选值（生命/理智/费用/等级）
import { useState } from 'react'
import { Input, Popover } from 'antd'
import {
  clampInput,
  dialButtons,
  displayValue,
  DIAL_COLOR_VARS,
  type DialButton,
  type DialTheme,
} from './runeDialConfig'

interface Props {
  value: number
  theme: DialTheme
  onChange: (value: number) => void
}

export default function RuneDial({ value, theme, onChange }: Props) {
  const [open, setOpen] = useState(false)
  const [draft, setDraft] = useState('')
  const color = DIAL_COLOR_VARS[theme]
  const buttons = dialButtons(theme)
  const hasInputMode = theme !== 'level'

  const pick = (btn: DialButton) => {
    if (btn.val === 'edit') return
    onChange(btn.val)
    setOpen(false)
  }

  const confirmDraft = () => {
    const raw = parseInt(draft, 10)
    if (!Number.isNaN(raw)) {
      onChange(clampInput(theme, raw))
      setOpen(false)
      setDraft('')
    }
  }

  const panel = (
    <div style={{ width: 168 }}>
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(4, 1fr)',
          gap: 6,
        }}
      >
        {buttons
          .filter((b) => b.val !== 'edit')
          .map((btn) => {
            const active = btn.val === value
            return (
              <button
                key={btn.txt}
                type="button"
                onClick={() => pick(btn)}
                style={{
                  height: 30,
                  borderRadius: 'var(--ak-radius, 3px)',
                  cursor: 'pointer',
                  fontSize: 13,
                  fontWeight: active ? 700 : 500,
                  color: active ? 'var(--ak-bg-base)' : color,
                  background: active ? color : 'var(--ak-bg-panel)',
                  border: `1px solid ${active ? color : 'var(--ak-border)'}`,
                }}
              >
                {btn.txt}
              </button>
            )
          })}
      </div>
      {hasInputMode && (
        <Input
          size="small"
          type="number"
          placeholder="自定义"
          value={draft}
          onChange={(e) => setDraft(e.target.value)}
          onPressEnter={confirmDraft}
          onBlur={confirmDraft}
          style={{ marginTop: 8 }}
        />
      )}
    </div>
  )

  return (
    <Popover
      open={open}
      onOpenChange={setOpen}
      trigger="click"
      content={panel}
      placement="bottomLeft"
    >
      <div
        role="button"
        tabIndex={0}
        style={{
          width: 32,
          height: 32,
          borderRadius: '50%',
          border: `2px solid ${color}`,
          background: 'var(--ak-bg-elevated)',
          color,
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          fontSize: 15,
          fontWeight: 700,
          cursor: 'pointer',
          userSelect: 'none',
        }}
      >
        {displayValue(theme, value)}
      </div>
    </Popover>
  )
}
```

- [ ] **Step 2: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 全部零错误；RuneDial.tsx 远小于 300 行。

- [ ] **Step 3: 手动冒烟**

Run: `pnpm dev`（或在已运行的 tauri dev 中）打开一张支援卡（含费用/等级）与一张调查员卡（含生命/理智）：
- chip 显示当前值，点击弹出浮层；
- 点数字/无/X/∞/定制 即选中并关闭；
- 自定义输入框（等级无此框）回车/失焦按 1-99（费用 0-99）钳制写回；
- 浮层外点击自动关闭；改值后预览重渲、JSON 脏标记出现。

Expected: 行为符合上述，占地为单行高度，无 220px 浮盘。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/card-form/controls/RuneDial.tsx
git commit -m "重做符文控件为 32px chip + Popover 选值浮层，瘦身占地"
```

---

## Task 5: FieldHelp 通用件 + 提示词改气泡

新增 `label + ⓘ + Popover` 复用件，替掉 FormEditPanel 的平铺 `help`，并统一 CardTagsEditor 的平铺说明。

**Files:**
- Create: `app/src/shared/ui/FieldHelp.tsx`
- Modify: `app/src/features/card-form/FormEditPanel.tsx:107-112`
- Modify: `app/src/features/card-form/controls/CardTagsEditor.tsx:38-40`

- [ ] **Step 1: 新增 FieldHelp 通用件**

Create `app/src/shared/ui/FieldHelp.tsx`:

```tsx
// 字段标签 + 信息图标气泡：把平铺的 helpText 收进 Popover（短提示与多行格式说明通吃）
import type { ReactNode } from 'react'
import { Popover } from 'antd'
import { QuestionCircleOutlined } from '@ant-design/icons'

interface Props {
  label: ReactNode
  help?: string
}

export default function FieldHelp({ label, help }: Props) {
  if (!help) return <>{label}</>
  return (
    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
      {label}
      <Popover
        trigger={['hover', 'click']}
        content={
          <div style={{ maxWidth: 280, whiteSpace: 'pre-wrap', fontSize: 12 }}>{help}</div>
        }
      >
        <QuestionCircleOutlined
          style={{ color: 'var(--ak-text-secondary)', cursor: 'help', fontSize: 13 }}
        />
      </Popover>
    </span>
  )
}
```

- [ ] **Step 2: FormEditPanel 用 FieldHelp 替掉平铺 help**

Modify `app/src/features/card-form/FormEditPanel.tsx`：先在文件顶部 import 区加：

```tsx
import FieldHelp from '../../shared/ui/FieldHelp'
```

把字段渲染的 `Form.Item`（当前 `label={f.name} help={f.helpText}`）改为：

```tsx
                <Form.Item
                  key={f.key}
                  label={<FieldHelp label={f.name} help={f.helpText} />}
                  style={{ marginBottom: 12 }}
                >
```

（删除 `help={f.helpText}` 这一属性。）

- [ ] **Step 3: CardTagsEditor 平铺说明改气泡**

Read `app/src/features/card-form/controls/CardTagsEditor.tsx` 确认第 38-40 行的 `Typography.Paragraph` 说明文本与其外层标题结构，然后把那条常驻的 `Typography.Paragraph`（`type="secondary"` 的说明）改为：标题旁挂一个 `FieldHelp`（import 同上路径），说明文字作为 `help` 传入，移除常驻段落。保持其余标签编辑逻辑不变。

- [ ] **Step 4: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误。

- [ ] **Step 5: 手动冒烟**

打开任一卡：带 `helpText` 的字段（如名称/正文/胜利点）标签旁出现 ⓘ，悬停/点击弹出提示；正文的多行格式说明 `bodyTip` 在气泡内换行完整、不局促；无 helpText 的字段不显示 ⓘ。

- [ ] **Step 6: 提交**

```bash
git add app/src/shared/ui/FieldHelp.tsx app/src/features/card-form/FormEditPanel.tsx app/src/features/card-form/controls/CardTagsEditor.tsx
git commit -m "字段提示由平铺改为标签旁 ⓘ + Popover 气泡"
```

---

## Task 6: useImageViewer hook（含纯函数单测）

预览视图变换核心：纯数学函数（适应缩放/缩放钳制）抽出可单测，hook 管状态与鼠标/滚轮手势，触控留扩展口。

**Files:**
- Create: `app/src/features/card-preview/imageViewerMath.ts`
- Create: `app/src/features/card-preview/imageViewerMath.test.ts`
- Create: `app/src/features/card-preview/useImageViewer.ts`

- [ ] **Step 1: 写纯数学函数的失败测试**

Create `app/src/features/card-preview/imageViewerMath.test.ts`:

```ts
import { describe, it, expect } from 'vitest'
import { computeFitScale, clampScale, ZOOM_MIN, ZOOM_MAX } from './imageViewerMath'

describe('computeFitScale', () => {
  it('图大于容器时取较小比例缩到完整可见', () => {
    // 容器 200x200（减边距后 168x136），图 400x400 → 取 min 比例
    const s = computeFitScale({ w: 200, h: 200 }, { w: 400, h: 400 })
    expect(s).toBeCloseTo(136 / 400, 5)
  })
  it('图小于容器时不放大，封顶 1', () => {
    expect(computeFitScale({ w: 800, h: 800 }, { w: 100, h: 100 })).toBe(1)
  })
  it('非法尺寸返回 1 兜底', () => {
    expect(computeFitScale({ w: 0, h: 0 }, { w: 100, h: 100 })).toBe(1)
    expect(computeFitScale({ w: 200, h: 200 }, { w: 0, h: 0 })).toBe(1)
  })
})

describe('clampScale', () => {
  it('钳制到 [ZOOM_MIN, ZOOM_MAX]', () => {
    expect(clampScale(99)).toBe(ZOOM_MAX)
    expect(clampScale(0)).toBe(ZOOM_MIN)
    expect(clampScale(1.5)).toBe(1.5)
  })
})
```

- [ ] **Step 2: 跑测试确认失败**

Run: `pnpm test`
Expected: 找不到模块 `./imageViewerMath` 导致失败。

- [ ] **Step 3: 实现纯数学函数**

Create `app/src/features/card-preview/imageViewerMath.ts`:

```ts
// 预览视图纯数学：缩放范围与适应计算（无副作用，可单测）

export const ZOOM_MIN = 0.1
export const ZOOM_MAX = 5
export const ZOOM_STEP_WHEEL = 0.1
export const ZOOM_STEP_BUTTON = 0.2

interface Size {
  w: number
  h: number
}

/** 把缩放钳制在合法范围 */
export function clampScale(scale: number): number {
  return Math.min(ZOOM_MAX, Math.max(ZOOM_MIN, scale))
}

/**
 * 计算图片适应容器的缩放比例：取宽高比例较小者保证完整可见，封顶 1（不放大）。
 * margin 预留工具栏/边距占用的空间。
 */
export function computeFitScale(
  container: Size,
  natural: Size,
  margin: Size = { w: 32, h: 64 },
): number {
  const cw = container.w - margin.w
  const ch = container.h - margin.h
  if (cw <= 0 || ch <= 0 || natural.w <= 0 || natural.h <= 0) return 1
  return Math.min(cw / natural.w, ch / natural.h, 1)
}
```

- [ ] **Step 4: 跑测试确认通过**

Run: `pnpm test`
Expected: imageViewerMath.test.ts 全部 passed。

- [ ] **Step 5: 实现 useImageViewer hook**

Create `app/src/features/card-preview/useImageViewer.ts`:

```ts
// 预览视图变换 hook：缩放/平移状态 + 滚轮/拖拽手势 + 按 imageKey 自动适应
import { useCallback, useEffect, useRef, useState } from 'react'
import {
  clampScale,
  computeFitScale,
  ZOOM_STEP_BUTTON,
  ZOOM_STEP_WHEEL,
} from './imageViewerMath'

export interface ViewerState {
  scale: number
  offsetX: number
  offsetY: number
}

const INITIAL: ViewerState = { scale: 1, offsetX: 0, offsetY: 0 }

/**
 * @param imageKey 同卡同面稳定、切卡/切面才变——仅其变化时自动适应，避免编辑重渲弹回视图
 */
export function useImageViewer(imageKey: string) {
  const [state, setState] = useState<ViewerState>(INITIAL)
  // 容器与原图尺寸（fit 计算用）；用户是否已手动控制视图
  const containerRef = useRef<HTMLDivElement>(null)
  const naturalRef = useRef<{ w: number; h: number } | null>(null)
  const userControlled = useRef(false)
  const dragging = useRef<{ x: number; y: number; ox: number; oy: number } | null>(null)

  const applyFit = useCallback(() => {
    const el = containerRef.current
    const nat = naturalRef.current
    if (!el || !nat) return
    const scale = computeFitScale(
      { w: el.clientWidth, h: el.clientHeight },
      nat,
    )
    setState({ scale, offsetX: 0, offsetY: 0 })
  }, [])

  // 切卡/切面：重置为自动适应态
  useEffect(() => {
    userControlled.current = false
    naturalRef.current = null
    setState(INITIAL)
  }, [imageKey])

  const onImageLoad = useCallback(
    (natural: { w: number; h: number }) => {
      naturalRef.current = natural
      if (!userControlled.current) applyFit()
    },
    [applyFit],
  )

  const zoomBy = useCallback((delta: number) => {
    userControlled.current = true
    setState((s) => ({ ...s, scale: clampScale(s.scale + delta) }))
  }, [])

  const zoomIn = useCallback(() => zoomBy(ZOOM_STEP_BUTTON), [zoomBy])
  const zoomOut = useCallback(() => zoomBy(-ZOOM_STEP_BUTTON), [zoomBy])

  const reset = useCallback(() => {
    userControlled.current = true
    setState({ scale: 1, offsetX: 0, offsetY: 0 })
  }, [])

  const fit = useCallback(() => {
    userControlled.current = false
    applyFit()
  }, [applyFit])

  const onWheel = useCallback(
    (e: React.WheelEvent) => {
      e.preventDefault()
      zoomBy(e.deltaY > 0 ? -ZOOM_STEP_WHEEL : ZOOM_STEP_WHEEL)
    },
    [zoomBy],
  )

  const onMouseDown = useCallback(
    (e: React.MouseEvent) => {
      userControlled.current = true
      dragging.current = { x: e.clientX, y: e.clientY, ox: state.offsetX, oy: state.offsetY }
      const onMove = (ev: MouseEvent) => {
        const d = dragging.current
        if (!d) return
        setState((s) => ({ ...s, offsetX: d.ox + (ev.clientX - d.x), offsetY: d.oy + (ev.clientY - d.y) }))
      }
      const onUp = () => {
        dragging.current = null
        document.removeEventListener('mousemove', onMove)
        document.removeEventListener('mouseup', onUp)
      }
      document.addEventListener('mousemove', onMove)
      document.addEventListener('mouseup', onUp)
    },
    [state.offsetX, state.offsetY],
  )

  return { state, containerRef, onImageLoad, onWheel, onMouseDown, zoomIn, zoomOut, reset, fit }
}
```

- [ ] **Step 6: 构建 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误（hook 尚未被引用，下一任务接线）。

- [ ] **Step 7: 提交**

```bash
git add app/src/features/card-preview/imageViewerMath.ts app/src/features/card-preview/imageViewerMath.test.ts app/src/features/card-preview/useImageViewer.ts
git commit -m "新增预览视图变换 hook 与纯数学单测（缩放/平移/自动适应）"
```

---

## Task 7: 复制到剪贴板工具

封一层复制实现，主路径走 Web Clipboard API（移植旧逻辑：JPG→PNG），错误分类中文提示；留 Tauri 插件回退接缝。

**Files:**
- Create: `app/src/features/card-preview/copyImage.ts`

- [ ] **Step 1: 实现 copyImage 工具**

Create `app/src/features/card-preview/copyImage.ts`:

```ts
// 复制预览图到剪贴板：JPG 自动转 PNG（解决部分 webview 复制 JPG 限制）
// 主路径用 Web Clipboard API；若 Tauri webview 受限，可在此封装内切到 Tauri 剪贴板插件。

export type CopyResult =
  | { ok: true }
  | { ok: false; reason: 'unsupported' | 'permission' | 'fetch' | 'format' | 'unknown' }

async function toPngBlob(blob: Blob): Promise<Blob> {
  if (!/^image\/jpe?g$/i.test(blob.type)) return blob
  const bitmap = await createImageBitmap(blob)
  const canvas = document.createElement('canvas')
  canvas.width = bitmap.width
  canvas.height = bitmap.height
  const ctx = canvas.getContext('2d')
  if (!ctx) return blob
  ctx.drawImage(bitmap, 0, 0)
  return await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob((b) => (b ? resolve(b) : reject(new Error('png'))), 'image/png'),
  )
}

export async function copyImageToClipboard(dataUrl: string): Promise<CopyResult> {
  if (!navigator.clipboard || !('write' in navigator.clipboard)) {
    return { ok: false, reason: 'unsupported' }
  }
  try {
    const resp = await fetch(dataUrl)
    if (!resp.ok) return { ok: false, reason: 'fetch' }
    const blob = await resp.blob()
    if (!blob.type.startsWith('image/')) return { ok: false, reason: 'format' }
    const png = await toPngBlob(blob)
    await navigator.clipboard.write([new ClipboardItem({ [png.type]: png })])
    return { ok: true }
  } catch (e) {
    if (e instanceof Error && e.name === 'NotAllowedError') {
      return { ok: false, reason: 'permission' }
    }
    return { ok: false, reason: 'unknown' }
  }
}
```

- [ ] **Step 2: 构建 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/card-preview/copyImage.ts
git commit -m "新增预览图复制到剪贴板工具（JPG→PNG，错误分类）"
```

---

## Task 8: 新增预览 i18n 文案

为工具栏与复制结果加中英文案。

**Files:**
- Modify: `app/src/shared/i18n/zh/cardEditor.ts`
- Modify: `app/src/shared/i18n/en/cardEditor.ts`

- [ ] **Step 1: zh 加 preview 文案**

Modify `app/src/shared/i18n/zh/cardEditor.ts`：在导出对象顶层（与 `field`/`panel` 同级）加：

```ts
  preview: {
    zoomIn: '放大',
    zoomOut: '缩小',
    fit: '适应窗口',
    reset: '复位',
    copy: '复制图片',
    copySuccess: '已复制到剪贴板',
    copyUnsupported: '当前环境不支持复制图片到剪贴板',
    copyPermission: '剪贴板权限被拒绝',
    copyFetch: '获取图片失败',
    copyFormat: '不是有效的图片格式',
    copyFailed: '复制失败',
  },
```

- [ ] **Step 2: en 加对应文案**

Modify `app/src/shared/i18n/en/cardEditor.ts`：在同级位置加：

```ts
  preview: {
    zoomIn: 'Zoom in',
    zoomOut: 'Zoom out',
    fit: 'Fit',
    reset: 'Reset',
    copy: 'Copy image',
    copySuccess: 'Copied to clipboard',
    copyUnsupported: 'Copying images is not supported here',
    copyPermission: 'Clipboard permission denied',
    copyFetch: 'Failed to fetch image',
    copyFormat: 'Not a valid image format',
    copyFailed: 'Copy failed',
  },
```

- [ ] **Step 3: 构建确认 key 类型一致**

Run: `pnpm build`
Expected: 零错误（zh/en 结构对称）。

- [ ] **Step 4: 提交**

```bash
git add app/src/shared/i18n/zh/cardEditor.ts app/src/shared/i18n/en/cardEditor.ts
git commit -m "新增预览工具栏与复制结果的中英文案"
```

---

## Task 9: PreviewToolbar 控件

放大/缩小/百分比(点击复位)/适应/复制按钮条。

**Files:**
- Create: `app/src/features/card-preview/PreviewToolbar.tsx`

- [ ] **Step 1: 实现 PreviewToolbar**

Create `app/src/features/card-preview/PreviewToolbar.tsx`:

```tsx
// 预览工具栏：放大/缩小/百分比(点击复位)/适应窗口/复制
import { useState } from 'react'
import { App as AntApp, Button, Space } from 'antd'
import {
  CopyOutlined,
  ExpandOutlined,
  MinusOutlined,
  PlusOutlined,
} from '@ant-design/icons'
import { useTranslation } from 'react-i18next'
import { copyImageToClipboard, type CopyResult } from './copyImage'

interface Props {
  scalePercent: number
  imageSrc: string | null
  onZoomIn: () => void
  onZoomOut: () => void
  onReset: () => void
  onFit: () => void
}

const REASON_KEY: Record<Exclude<CopyResult, { ok: true }>['reason'], string> = {
  unsupported: 'cardEditor.preview.copyUnsupported',
  permission: 'cardEditor.preview.copyPermission',
  fetch: 'cardEditor.preview.copyFetch',
  format: 'cardEditor.preview.copyFormat',
  unknown: 'cardEditor.preview.copyFailed',
}

export default function PreviewToolbar({
  scalePercent,
  imageSrc,
  onZoomIn,
  onZoomOut,
  onReset,
  onFit,
}: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const [copying, setCopying] = useState(false)

  const handleCopy = async () => {
    if (!imageSrc || copying) return
    setCopying(true)
    const r = await copyImageToClipboard(imageSrc)
    if (r.ok) message.success(t('cardEditor.preview.copySuccess'))
    else message.error(t(REASON_KEY[r.reason]))
    setCopying(false)
  }

  return (
    <Space.Compact size="small">
      <Button icon={<MinusOutlined />} title={t('cardEditor.preview.zoomOut')} onClick={onZoomOut} />
      <Button onClick={onReset} title={t('cardEditor.preview.reset')} style={{ minWidth: 56 }}>
        {Math.round(scalePercent)}%
      </Button>
      <Button icon={<PlusOutlined />} title={t('cardEditor.preview.zoomIn')} onClick={onZoomIn} />
      <Button icon={<ExpandOutlined />} title={t('cardEditor.preview.fit')} onClick={onFit} />
      <Button
        icon={<CopyOutlined />}
        loading={copying}
        title={t('cardEditor.preview.copy')}
        onClick={handleCopy}
      />
    </Space.Compact>
  )
}
```

- [ ] **Step 2: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误。

- [ ] **Step 3: 提交**

```bash
git add app/src/features/card-preview/PreviewToolbar.tsx
git commit -m "新增预览工具栏（缩放/百分比复位/适应/复制）"
```

---

## Task 10: PreviewViewer + BoxPositionOverlay 调整

把图片与坐标点包进同一 transform 容器，坐标点随缩放对齐、拖拽不误触复制。

**Files:**
- Modify: `app/src/features/card-preview/BoxPositionOverlay.tsx`（整文件重写）
- Create: `app/src/features/card-preview/PreviewViewer.tsx`

- [ ] **Step 1: 重写 BoxPositionOverlay 为纯点层**

Replace `app/src/features/card-preview/BoxPositionOverlay.tsx` 全文为：

```tsx
// 升级卡坐标点层：按原图百分比定位，放在 transform 容器内随缩放对齐；点击复制坐标（拖拽不误触）
import { useRef } from 'react'
import { App as AntApp } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore } from '../../shared/store/workspace'

interface Props {
  /** 原图像素尺寸（由 viewer 在图片加载后注入） */
  natural: { w: number; h: number } | null
}

const DRAG_THRESHOLD = 4

export default function BoxPositionOverlay({ natural }: Props) {
  const { t } = useTranslation()
  const { message } = AntApp.useApp()
  const boxPosition = useWorkspaceStore((s) => s.previewBoxPosition)
  const side = useWorkspaceStore((s) => s.currentSide)
  const down = useRef<{ x: number; y: number } | null>(null)

  // 坐标点仅来自正面（升级卡）渲染
  const points = side === 'front' && natural ? boxPosition : []

  const copy = async (x: number, y: number) => {
    await navigator.clipboard.writeText(`[${x}, ${y}]`)
    message.success(t('cardEditor.boxPositionCopied', '已复制坐标') + ` [${x}, ${y}]`)
  }

  return (
    <>
      {points.map(([x, y], i) => (
        <div
          key={i}
          title={`[${x}, ${y}]`}
          onMouseDown={(e) => {
            down.current = { x: e.clientX, y: e.clientY }
          }}
          onClick={(e) => {
            const d = down.current
            if (!d) return
            const moved = Math.hypot(e.clientX - d.x, e.clientY - d.y)
            if (moved <= DRAG_THRESHOLD) copy(x, y)
          }}
          style={{
            position: 'absolute',
            left: `${(x / natural!.w) * 100}%`,
            top: `${(y / natural!.h) * 100}%`,
            width: 14,
            height: 14,
            transform: 'translate(-50%, -50%)',
            borderRadius: '50%',
            border: '2px solid var(--ak-accent)',
            background: 'rgba(184, 146, 62, 0.25)',
            cursor: 'pointer',
          }}
        />
      ))}
    </>
  )
}
```

- [ ] **Step 2: 新增 PreviewViewer**

Create `app/src/features/card-preview/PreviewViewer.tsx`:

```tsx
// 预览视图：transform 容器同时包住图片与坐标点层，统一缩放/平移
import { useState } from 'react'
import BoxPositionOverlay from './BoxPositionOverlay'
import type { ViewerState } from './useImageViewer'

interface Props {
  src: string
  state: ViewerState
  containerRef: React.RefObject<HTMLDivElement | null>
  onImageLoad: (natural: { w: number; h: number }) => void
  onWheel: (e: React.WheelEvent) => void
  onMouseDown: (e: React.MouseEvent) => void
}

export default function PreviewViewer({
  src,
  state,
  containerRef,
  onImageLoad,
  onWheel,
  onMouseDown,
}: Props) {
  const [natural, setNatural] = useState<{ w: number; h: number } | null>(null)

  return (
    <div
      ref={containerRef}
      onWheel={onWheel}
      onMouseDown={onMouseDown}
      style={{
        flex: 1,
        width: '100%',
        overflow: 'hidden',
        display: 'flex',
        alignItems: 'center',
        justifyContent: 'center',
        cursor: 'grab',
      }}
    >
      <div
        style={{
          position: 'relative',
          transform: `scale(${state.scale}) translate(${state.offsetX}px, ${state.offsetY}px)`,
          transformOrigin: 'center center',
          lineHeight: 0,
        }}
      >
        <img
          src={src}
          alt="card preview"
          draggable={false}
          onLoad={(e) => {
            const nat = { w: e.currentTarget.naturalWidth, h: e.currentTarget.naturalHeight }
            setNatural(nat)
            onImageLoad(nat)
          }}
          style={{
            display: 'block',
            boxShadow: '0 4px 16px rgba(0,0,0,0.4)',
            borderRadius: 6,
            userSelect: 'none',
          }}
        />
        <BoxPositionOverlay natural={natural} />
      </div>
    </div>
  )
}
```

- [ ] **Step 3: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/card-preview/BoxPositionOverlay.tsx app/src/features/card-preview/PreviewViewer.tsx
git commit -m "新增预览 transform 视图层，坐标点随缩放对齐且拖拽不误触"
```

---

## Task 11: ImagePreviewPanel 装配瘦身

把 viewer、toolbar、正背切换、状态态装配起来，接通 imageKey 自动适应。

**Files:**
- Modify: `app/src/features/card-preview/ImagePreviewPanel.tsx`（整文件重写）

- [ ] **Step 1: 重写 ImagePreviewPanel**

Replace `app/src/features/card-preview/ImagePreviewPanel.tsx` 全文为：

```tsx
// 图像预览面板：正背切换 + 缩放/平移视图 + 工具栏（渲染逻辑在 usePreview）
import { Alert, Empty, Flex, Segmented, Spin } from 'antd'
import { useTranslation } from 'react-i18next'
import { useWorkspaceStore, type CardSide } from '../../shared/store/workspace'
import PanelHeader from '../../shared/ui/PanelHeader'
import PreviewToolbar from './PreviewToolbar'
import PreviewViewer from './PreviewViewer'
import { useImageViewer } from './useImageViewer'
import { usePreview } from './usePreview'

export default function ImagePreviewPanel() {
  const { t } = useTranslation()
  const { cardData, previewImage, previewBackImage, previewError, loading } = usePreview()
  const side = useWorkspaceStore((s) => s.currentSide)
  const setSide = useWorkspaceStore((s) => s.setSide)
  const currentPath = useWorkspaceStore((s) => s.currentPath)

  // imageKey 同卡同面稳定，仅切卡/切面变化 → 仅此时自动适应（编辑重渲不弹回视图）
  const viewer = useImageViewer(`${currentPath ?? ''}:${side}`)

  if (!cardData) {
    return (
      <Flex align="center" justify="center" style={{ height: '100%' }}>
        <Empty description={t('workspaceMain.layout.imagePreview')} />
      </Flex>
    )
  }

  const img = side === 'back' && previewBackImage ? previewBackImage : previewImage

  return (
    <Flex vertical style={{ height: '100%', background: 'var(--ak-bg-panel)' }}>
      <PanelHeader
        title={t('workspaceMain.layout.imagePreview')}
        extra={
          <Flex gap={8} align="center">
            {img && (
              <PreviewToolbar
                scalePercent={viewer.state.scale * 100}
                imageSrc={img}
                onZoomIn={viewer.zoomIn}
                onZoomOut={viewer.zoomOut}
                onReset={viewer.reset}
                onFit={viewer.fit}
              />
            )}
            {previewBackImage && (
              <Segmented
                size="small"
                value={side}
                onChange={(v) => setSide(v as CardSide)}
                options={[
                  { value: 'front', label: t('cardEditor.panel.frontSide', '正面') },
                  { value: 'back', label: t('cardEditor.panel.backSide', '反面') },
                ]}
              />
            )}
          </Flex>
        }
      />
      {previewError && (
        <Alert type="error" message={previewError} showIcon style={{ margin: 8 }} />
      )}
      <Spin spinning={loading} wrapperClassName="ak-preview-spin" style={{ flex: 1 }}>
        {img ? (
          <PreviewViewer
            src={img}
            state={viewer.state}
            containerRef={viewer.containerRef}
            onImageLoad={viewer.onImageLoad}
            onWheel={viewer.onWheel}
            onMouseDown={viewer.onMouseDown}
          />
        ) : (
          !previewError && (
            <Flex align="center" justify="center" style={{ height: '100%' }}>
              <Empty />
            </Flex>
          )
        )}
      </Spin>
    </Flex>
  )
}
```

注：`Spin` 包裹需要内容撑满高度。若 `wrapperClassName` 高度不撑满，改用 `<Spin>` 仅在 loading 时浮层覆盖、容器用 `<Flex vertical style={{flex:1, position:'relative'}}>` 包 viewer，loading 时叠一层 `Spin`。实现时以 viewer 能占满预览区为准。

- [ ] **Step 2: 构建 + 行数 + lint**

Run: `pnpm build && pnpm lint:size && pnpm lint`
Expected: 零错误。

- [ ] **Step 3: 手动冒烟（预览交互全套）**

`pnpm dev` 或 tauri dev 中打开一张升级卡 + 一张普通卡：
1. 放大/缩小/百分比复位/适应窗口 都生效；
2. 滚轮缩放、按住拖拽平移顺滑；
3. 复制按钮：成功提示「已复制到剪贴板」并能粘贴到外部；若 webview 不支持，给出对应中文错误（记录现象，见 §风险）；
4. 编辑字段触发 500ms 重渲时，已设缩放/平移**不被弹回**；切卡或切正背面则自动适应；
5. 升级卡坐标点随缩放/平移对齐、点击复制坐标、拖拽不误触。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/card-preview/ImagePreviewPanel.tsx
git commit -m "预览面板装配缩放视图与工具栏，接通 imageKey 自动适应"
```

---

## Task 12: 阶段出口验证

**Files:** 无（仅验证与收尾）

- [ ] **Step 1: 前端全门禁**

Run（在 `app/`）: `pnpm build && pnpm lint:size && pnpm lint && pnpm test`
Expected: 全部零错误 / 全 passed。

- [ ] **Step 2: 渲染对等红线（不许回归）**

Run（在仓库根 `arkham-workshop/`）: `tools/check_parity.sh`
Expected: 退出码 0，154/154。阶段一纯前端不应影响——若不绿先排查是否误改到渲染相关产物。

- [ ] **Step 3: 手动冒烟总清单复跑**

逐条确认规格 §7 的 5 条冒烟项全过（符文控件、预览交互、自动适应/不弹回、坐标点对齐、ⓘ 提示气泡）。

- [ ] **Step 4: 风险项实测记录（Tauri 剪贴板）**

在 `cargo tauri dev` 真实 webview 内点「复制图片」：
- 若成功 → 记录通过；
- 若失败（webview 限制 `clipboard.write`）→ 在本计划末尾追加「已知问题」一行，说明现象，并标注后续需独立小任务接入 Tauri 剪贴板插件（`@tauri-apps/plugin-clipboard-manager` + src-tauri 能力配置，属后端改动，不在阶段一）。**不得伪报通过。**

- [ ] **Step 5: 阶段标记提交**

```bash
git add -A
git commit -m "阶段一完成：编辑器高频体感优化（预览交互/控件瘦身/提示词气泡）"
```

---

## 自审记录（规格覆盖核对）

- 预览缩放/缩小/百分比/适应/复制/滚轮/拖拽 → Task 6/7/9/10/11 全覆盖；
- 自动适应 vs 用户控制（imageKey 稳定键） → Task 6（hook）+ Task 11（键拼装）；
- 坐标点随缩放对齐 + 拖拽不误触 → Task 10；
- 符文控件 C 方案瘦身、值语义零回归、去 emoji、身份色入 token → Task 2/3/4；
- 字段提示 ⓘ + Popover、统一 CardTagsEditor → Task 5；
- 测试加 vitest 盖纯逻辑 → Task 1/3/6；
- 红线 check_parity 154/154 → Task 12；
- Tauri 剪贴板风险实测与回退接缝 → Task 7（封装）+ Task 12 Step 4（实测记录）。

类型一致性：`ViewerState`、`useImageViewer` 返回字段（state/containerRef/onImageLoad/onWheel/onMouseDown/zoomIn/zoomOut/reset/fit）在 Task 6 定义、Task 11 消费，命名一致；`copyImageToClipboard`/`CopyResult` 在 Task 7 定义、Task 9 消费，一致；`DIAL_COLOR_VARS`/`displayValue`/`dialButtons`/`clampInput` 在 Task 3 定义、Task 4 消费，一致；`BoxPositionOverlay` 由 Task 10 改为接 `natural` props、Task 10 的 PreviewViewer 注入，一致。

---

## 阶段出口验证记录（2026-06-13）

- **Step 1 自动门禁**：`pnpm build`（tsc -b + vite）零错误；`pnpm lint:size` ≤300 行通过；`pnpm test` 3 文件 10 用例全过。`pnpm lint` 余 7 错误**全部位于本阶段未改动文件**（`config/cardTypeConfigs.ts` any×2、`card-form/FieldControl.tsx` react-refresh、`file-tree/NameModal.tsx`、`illustration-editor/useLayoutInteraction.ts`、`language-config/useLanguageConfig.ts`、`package-editor/usePackages.ts` 的 hooks 报错），均为既有问题；本阶段 22 个改动文件零新增 lint 错误。
- **Step 2 渲染红线**：`tools/check_parity.sh` 在本机（macOS）无法运行——缺 `../render-parity-fixtures/`（corpus/golden），且 macOS 渲染本就与 Linux golden 非逐像素一致。本阶段为纯前端改动，`git diff --name-only master...HEAD` 确认**零 Rust/渲染/字体文件触碰**，渲染对等逻辑上不受影响。**未伪报 154/154**；Linux CI 上的红线仍应保持绿。
- **Step 3 手动冒烟**：5 项已做代码层静态核对全通过（符文控件、预览交互、自动适应不弹回、坐标点对齐、ⓘ 浮层）。⚠️ 滚轮 `preventDefault` 在 React 被动监听下可能告警（缩放仍生效），列为运行时观察点。**运行时点验由人工在 `cargo tauri dev` / `pnpm dev` 内完成（待办）**。
- **Step 4 Tauri 剪贴板**：经与用户确认采用「先提交、运行时后验」——`navigator.clipboard.write([ClipboardItem])` 在 Tauri webview 内的可用性**尚待人工实测**。若失败，按计划追加「已知问题」并新建独立小任务接入 `@tauri-apps/plugin-clipboard-manager`（含 src-tauri 能力配置，属后端改动，不在阶段一）。
