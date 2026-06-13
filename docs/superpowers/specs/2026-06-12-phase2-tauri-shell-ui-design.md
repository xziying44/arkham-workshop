# 阶段二详设：Tauri 壳 + 工作区/文件管理 + React UI 骨架

> 对应整体蓝图（2026-06-12-arkham-tauri-rewrite-design.md）阶段二；
> 即 goal 使命书"阶段三：界面重构"的第一里程碑。
> 验收门：**打开工作区 → 编辑 → 预览全链路可用**（桌面优先）。

## 一、范围与不做清单

**做**：
- `crates/arkham-core`：工作区管理（文件树扫描/文件 CRUD/配置/最近项目）；
- `src-tauri`：Tauri 2 壳，命令面替代旧 Flask HTTP API（本阶段子集）；
- `app/`：React + TypeScript + Vite 前端骨架——Home 页、Workspace 三栏主编辑器
  （文件树 / 表单编辑 / 预览）、设置、关于；
- 预览链路：表单编辑 → debounce → `generate_card` 命令（调 arkham-render）→ base64 PNG。

**不做（后续阶段）**：
- 导出链（出血/PDF/PNP/TTS）→ 蓝图阶段三；
- ArkhamDB 导入、GitHub 图床、内容包/编号方案 → 蓝图阶段四；
- 移动端触控适配与打包 → 蓝图阶段五（本阶段仅保证响应式布局不写死桌面尺寸）；
- 牌库构建器（DeckBuilder）→ 本阶段出占位页，功能随导出链一起做
  （.deck 的消费端是导出）。【后注（2026-06-13）：DeckBuilder 牌库制作功能已移除，由内容包取代。】

## 二、技术选型（本阶段敲定）

| 项 | 选型 | 理由 |
|---|---|---|
| 组件库 | Ant Design 5 | 与旧 Naive UI 风格最接近（表单/树/分栏全覆盖）；同生态 antd-mobile 为阶段五留路 |
| 状态管理 | zustand | 轻量，三栏面板共享状态（当前文件/未保存缓存/预览）足够 |
| i18n | react-i18next | 旧 locales/*.json 结构可直接迁移 |
| 路由 | 无路由库 | 旧前端即本地状态切页（Home ↔ Workspace），保持一致 |
| Tauri 插件 | dialog、fs（仅 dialog 用于选目录；文件 IO 走 Rust 命令） | 路径校验须集中在 Rust 侧 |

## 三、arkham-core 设计

```
crates/arkham-core/src/
├── lib.rs
├── workspace.rs    # Workspace：根目录 + 文件树扫描 + CRUD（路径越界校验）
├── file_tree.rs    # FileNode { name, path(相对), is_dir, card_type?, children }
├── config.rs       # 全局配置（配置目录 JSON）+ 工作区配置（<root>/.arkham/config.json）
└── recent.rs       # 最近项目列表（全局配置目录 recent.json，去重置顶，上限 10）
```

- **路径安全**：所有命令收相对路径，`Workspace::resolve` 拼接根目录后
  `canonicalize` 并校验仍在根内，越界返回错误（对等旧 server.py 的工作区校验）。
- **文件树**：一次性同步扫描（旧版"快返+异步增量"是为大包优化的，YAGNI——
  Tauri 本地 IO 无 HTTP 开销，先同步；卡顿再优化）。`.card` 文件读 `type` 字段
  填 card_type（与旧 include_card_type=true 行为一致）。隐藏文件默认过滤。
- **配置目录**：`dirs::config_dir()/arkham-workshop/`（全局配置、最近项目）。

## 四、Tauri 命令面（本阶段）

统一返回 `Result<T, String>`（错误中文文案）；状态 `Mutex<AppState>` 持
`Option<Workspace>` + `FontManager/ImageManager`（渲染单例，与旧 wm 单例同语义，
文本盒缓存跨卡累积 + 启动加载种子语义不引入——生产渲染即旧栈"无种子冷启动"行为，
对等口径见蓝图 2.2；语料验收仍走 arkham-cli）。

| 命令 | 签名（参数 → 返回） | 对应旧 API |
|---|---|---|
| select_directory | () → Option<String> | /api/select-directory |
| get_recent_projects / remove_recent / clear_recent | … | /api/recent-directories |
| open_workspace | (dir) → WorkspaceInfo | /api/open-workspace |
| get_file_tree | (include_hidden) → FileNode | /api/file-tree |
| create_directory / create_file | (parent, name[, content]) → () | 同名 |
| rename_item / delete_item | … | 同名 |
| read_file / save_file | (path) → String / (path, content) → () | /api/file-content |
| read_image | (path) → String(base64 dataURL) | /api/image-content |
| get_file_info | (path) → FileInfo | /api/file-info |
| generate_card | (json_data) → { image, back_image?, box_position } | /api/generate-card |
| save_card | (json_data, filename, parent, format, quality) → [String] | /api/save-card |
| get_config / set_config | … | /api/config |

`generate_card`：进入 arkham-render `Pipeline`（V2 双面走双面管线），输出 PNG
base64 dataURL；`box_position` 为 last_render_list 派生的文本框定位（前端
点击预览图定位字段用，旧功能；首版可返回空数组，字段定位列入本阶段可选项）。

## 五、前端结构

```
app/src/
├── main.tsx / App.tsx        # 主题(亮/暗) + 页面状态(home|workspace)
├── api/                      # invoke 封装，与旧 api/ 服务同名同形
│   ├── workspace.ts  card.ts  config.ts  directory.ts
├── config/                   # cardTypeConfigs.ts 等从旧项目迁移（纯数据，改 import 即可）
├── locales/                  # zh.json / en.json 等迁移 + react-i18next 初始化
├── store/                    # zustand：workspace 状态（树/当前文件/脏缓存/预览）
├── pages/
│   ├── HomePage.tsx          # 最近项目 + 打开目录 + 语言欢迎弹窗
│   └── workspace/
│       ├── WorkspacePage.tsx # 侧边栏（主编辑器/牌库占位/设置/关于）
│       ├── WorkspaceMain.tsx # 三栏：FileTreePanel | FormEditPanel | ImagePreviewPanel
│       ├── Settings.tsx  About.tsx  DeckBuilderStub.tsx
└── components/
    ├── FileTreePanel.tsx     # antd Tree + 右键菜单（新建/重命名/删除）
    ├── FormEditPanel.tsx     # cardTypeConfigs 驱动动态表单（字段类型→控件映射）
    ├── ImagePreviewPanel.tsx # 预览图 + 正/背面切换 + 缩放
    └── ResizeSplitter.tsx    # 三栏拖拽分割（保留旧交互）
```

- **编辑→预览链路**：FormEditPanel onChange → store 更新卡 JSON（脏标记）→
  500ms debounce → generate_card → 预览更新；保存 = save_file 写 .card。
- **表单驱动**：旧 `cardTypeConfigs.ts` 按卡型定义字段（文本/数字/选择/图片/
  富文本…），逐类型映射 antd 控件；富文本正文先用多行文本 + 标签按钮
  （旧 BodyRichTextEditor 的完整还原列入本阶段末尾任务，不阻塞链路验收）。
- **UX 保持**：三栏布局/拖拽分割/文件树交互/暗色主题切换与旧版一致。

## 六、验收口径

1. `cargo test`（arkham-core 单测：路径越界/树扫描/CRUD/配置/最近项目）；
2. `tools/check_parity.sh` 保持 154/154（渲染引擎不回归）；
3. 全链路手测脚本化清单：启动 → 打开示例工作区（语料目录副本）→ 文件树点选
   `.card` → 表单显示对应字段 → 修改标题 → 预览图变化 → 保存 → 文件内容更新；
4. `cargo tauri build` 桌面产物可启动（打包细节归阶段五，此处仅冒烟）。

## 七、风险与对策

- **Tauri 2 移动端 API 变动**：本阶段不碰移动端，命令面无平台耦合；
- **大工作区树扫描卡顿**：同步扫描先行，>2s 再引入后台扫描（记录决策，YAGNI）；
- **cardTypeConfigs 与渲染字段错位**：以语料 154 张卡的字段集做冒烟校验
  （每卡型取一张，表单加载→generate_card 不报错）。
