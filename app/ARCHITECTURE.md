# 前端架构规范

> 本规范是硬约束。旧前端单文件几千行的教训是本次重构的直接动机之一，
> 任何违反此规范的代码不允许合入。

## 一、目录分层（features 切片）

```
app/src/
├── main.tsx / App.tsx          # 仅装配：Provider + 页面切换，不写业务
├── shared/                     # 跨 feature 共享层（向下依赖，禁止 import features）
│   ├── api/                    # Tauri 命令封装（typed invoke），按领域一文件
│   ├── store/                  # zustand store，按领域一文件
│   ├── theme/                  # design tokens + antd 主题定制（视觉唯一来源）
│   ├── ui/                     # 通用展示组件（与业务无关：分割条/空态/面板框）
│   └── i18n/                   # 语言包与初始化
├── features/                   # 业务切片：每个目录自洽（组件+hooks+局部类型）
│   ├── home/                   # 首页（最近项目/打开工作区/语言欢迎）
│   ├── workspace-shell/        # 工作区外壳（侧边栏导航/区域切换）
│   ├── file-tree/              # 文件树面板（树/右键菜单/增删改名）
│   ├── card-form/              # 卡牌表单（配置驱动字段渲染，控件按类型拆文件）
│   ├── card-preview/           # 预览面板（debounce 渲染/正背切换/缩放）
│   └── settings/               # 设置页
└── config/                     # 卡型配置等纯数据（从旧前端迁移，只许数据）
```

依赖方向：`features → shared → (无)`；feature 之间互不 import，
跨 feature 协作一律经 shared/store 或上层装配传 props。

## 二、文件与组件约束

1. **单文件 ≤ 300 行**（含空行注释）。逼近就拆：子组件、hooks、工具函数各自成文件。
2. 组件只做展示与本地交互状态；数据获取/副作用写进同目录 `useXxx.ts` hooks。
3. 每个 feature 暴露 `index.ts` 显式导出面，外部只许 import 该入口。
4. 禁止在组件里硬编码颜色/间距/字号——一律从 `shared/theme/tokens` 取。
5. 禁止 `any`（旧配置文件的历史 any 除外）；事件回调命名 `onXxx`，处理器 `handleXxx`。

## 三、视觉设计原则（去"AI 味"）

主题：**阿卡姆神秘学**（1920 年代调查档案质感），统一由 shared/theme 输出。

- 色板：炭墨底（#1c1a17 系）+ 古金强调（#b8923e）+ 羊皮纸亮色模式（#efe7d6 系）；
  禁止默认蓝 #1677ff 裸用、禁止紫色渐变、禁止彩虹 tag。
- 字形：标题/卡名用衬线（Noto Serif SC 栈），正文/控件用无衬线；标题可加少量字距。
- 形状：圆角 2-4px（克制，不做胶囊大圆角）；边框 1px 低对比；阴影只用于浮层。
- 密度：编辑器区域紧凑（IDE 工具感），首页留白克制；不滥用 emoji 与图标堆砌。
- 动效：150ms 内的透明度/位移过渡即可，不做花哨入场动画。

## 四、校验

- `pnpm build`（tsc 严格模式）必须零错误；
- 文件行数检查：`pnpm lint:size`（scripts/check-file-size.mjs，>300 行报错）。
