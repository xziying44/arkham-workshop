# 阶段二实施计划：Tauri 壳 + 工作区 + React UI 骨架

> **For agentic workers:** 本计划在会话内顺序执行（用户已指定不用子代理模式）。
> 步骤使用 checkbox（`- [ ]`）跟踪。

**Goal:** 打开工作区 → 编辑 .card → 实时预览 的全链路桌面应用骨架。

**Architecture:** arkham-core（纯 Rust 工作区/配置库）← src-tauri（Tauri 2 命令面，
持渲染单例）← app（React+TS+Vite+antd，三栏主编辑器）。详见同日 spec：
docs/superpowers/specs/2026-06-12-phase2-tauri-shell-ui-design.md。

**Tech Stack:** Tauri 2、React 18、TypeScript、Vite、Ant Design 5、zustand、
react-i18next、pnpm；Tauri CLI 用项目本地 devDependency（不全局安装）。

**回归红线：每个任务完成后 `cargo test` 全绿；涉渲染改动跑 tools/check_parity.sh
保持 154/154。**

---

### Task 1: arkham-core 骨架 + 文件树

**Files:** Create `crates/arkham-core/{Cargo.toml,src/lib.rs,src/workspace.rs,src/file_tree.rs}`；Modify 根 `Cargo.toml`（workspace members）

- [ ] 建 crate（依赖 serde/serde_json/anyhow/dirs），workspace.rs 定义
  `Workspace { root: PathBuf }`，`open(dir)` 校验目录存在；
  `resolve(rel) -> Result<PathBuf>`：拼接后 canonicalize，`starts_with(root)`
  否则 `bail!("路径越界")`。
- [ ] file_tree.rs：`FileNode { name, path, is_dir, card_type: Option<String>, children: Vec<FileNode> }`；
  `scan(root, include_hidden)` 递归（目录优先、按名排序、跳过 `.` 前缀与 `.arkham/`），
  `.card` 文件 serde 读 `type` 字段填 card_type（解析失败置 None 不报错）。
- [ ] 单测：临时目录布置 `a/b.card`（含 type）、`.hidden/`、越界 `../` 路径 →
  scan 结构断言 + resolve 越界报错断言。`cargo test -p arkham-core` 全绿。
- [ ] 提交：`git commit -m "arkham-core：工作区与文件树扫描"`

### Task 2: arkham-core 文件 CRUD + 配置 + 最近项目

**Files:** Modify `crates/arkham-core/src/workspace.rs`；Create `src/config.rs,src/recent.rs`

- [ ] workspace.rs 增：create_dir/create_file/rename/delete/read_to_string/write_string/
  read_bytes/file_info（全部经 resolve 校验；delete 目录用 remove_dir_all；
  rename 校验新名不含路径分隔符）。
- [ ] config.rs：`config_dir()` = dirs::config_dir()/arkham-workshop（不存在则建）；
  全局配置 load/save（config.json，serde_json::Value 透传）；工作区配置
  `<root>/.arkham/config.json` 同语义。
- [ ] recent.rs：recent.json 列表 load/add（去重置顶，截断 10）/remove/clear。
- [ ] 单测覆盖 CRUD 越界拒绝、rename 非法名、配置回写、最近项目去重。
- [ ] 提交：`git commit -m "arkham-core：文件 CRUD、配置与最近项目"`

### Task 3: src-tauri 壳 + 命令面（需系统依赖就绪）

**Files:** Create `src-tauri/{Cargo.toml,tauri.conf.json,build.rs,src/main.rs,src/state.rs,src/commands/{mod.rs,workspace.rs,card.rs,config.rs,directory.rs}}`

- [ ] `pnpm create tauri-app` 不用——手写最小工程（identifier
  `com.arkham.workshop`，devUrl 指 Vite 5173，frontendDist `../app/dist`）。
  src-tauri/build.rs 必须含 vendor/pillow-libs RPATH 配置（复制
  crates/arkham-cli/build.rs，见记忆 rust-vendor-lib-rpath）+ tauri_build::build()。
- [ ] state.rs：`AppState { workspace: Option<Workspace>, pipeline: Pipeline }`
  （Mutex 包裹挂 manage；Pipeline 来自 arkham-render，assets 路径打包资源解析，
  dev 模式用仓库 assets/）。
- [ ] commands/：按 spec 第四节逐条实现（select_directory 用 tauri-plugin-dialog；
  generate_card 调 pipeline.generate_card_image / 双面管线，PNG 编码 base64
  dataURL 返回 `{image, back_image, box_position: []}`）。
- [ ] `cargo build -p arkham-workshop-tauri` 通过 + `cargo test` 全绿。
- [ ] 提交：`git commit -m "Tauri 壳与命令面：工作区/文件/卡图/配置"`

### Task 4: React 工程骨架

**Files:** Create `app/`（Vite react-ts 模板）+ `app/src/{App.tsx,api/*,store/workspace.ts,locales/*}`

- [ ] `pnpm create vite app --template react-ts`；add antd zustand react-i18next
  i18next @tauri-apps/api，devDep @tauri-apps/cli。
- [ ] api/：每个 Tauri 命令一个 typed 封装（invoke<T>），与旧服务同名导出。
- [ ] locales/：从旧 arkham-app/src/locales 复制 zh/en JSON，i18n 初始化默认 zh。
- [ ] App.tsx：ConfigProvider（亮/暗主题 state）+ 页面切换 state
  （home|workspace，workspaceParams 同旧形）。
- [ ] `pnpm build` 通过。提交：`git commit -m "React 前端骨架：API 封装/i18n/主题/页面切换"`
- [ ] 注意：`pnpm tauri dev` 在本环境无显示器，开发验证以 `pnpm build` +
  `cargo build` + 单测为准，交互冒烟留给用户。

### Task 5: HomePage（最近项目 + 打开工作区）

**Files:** Create `app/src/pages/HomePage.tsx`、`app/src/components/LanguageWelcomeModal.tsx`

- [ ] 布局对照旧 HomePage.vue：语言切换、最近项目列表（点击直开/单条删除/清空）、
  "打开项目"按钮 → select_directory → open_workspace → onNavigate 回调。
- [ ] 首访语言弹窗（localStorage 标记）。
- [ ] `pnpm build` 通过。提交。

### Task 6: Workspace 骨架 + 文件树面板

**Files:** Create `app/src/pages/workspace/{WorkspacePage.tsx,WorkspaceMain.tsx,Settings.tsx,About.tsx,DeckBuilderStub.tsx}`、`app/src/components/{FileTreePanel.tsx,ResizeSplitter.tsx}`

- [ ] WorkspacePage：左侧栏导航（主编辑器/牌库占位/设置/关于 + 返回首页）。
- [ ] FileTreePanel：antd Tree 渲染 get_file_tree；右键菜单 新建文件/目录、
  重命名、删除（Modal 确认）；选中 .card → store.setCurrentFile。
- [ ] ResizeSplitter：拖拽更新面板宽度（百分比入 localStorage，复刻旧交互）。
- [ ] `pnpm build` 通过。提交。

### Task 7: 表单编辑器 + 预览面板（链路闭环）

**Files:** Create `app/src/components/{FormEditPanel.tsx,ImagePreviewPanel.tsx}`、`app/src/config/`（迁移旧 cardTypeConfigs.ts/cardFieldGroups.ts/locationIcons.ts）

- [ ] config 迁移：复制三个 TS 文件，修 import 路径与类型导出（数据不改）。
- [ ] FormEditPanel：按当前卡 JSON 的 type 取配置渲染字段（text→Input、
  textarea→Input.TextArea、number→InputNumber、select→Select、switch→Switch、
  image→上传按钮读本地文件转 base64 存 picture_base64）；onChange 写 store
  脏缓存。
- [ ] ImagePreviewPanel：订阅卡 JSON，500ms debounce 调 generate_card，展示
  image/back_image 切换、适配缩放；渲染错误显示中文错误条。
- [ ] 保存：Ctrl+S / 按钮 → save_file 序列化 JSON（2 空格缩进，与旧保存格式一致）→
  清脏标记。
- [ ] 冒烟：语料每卡型取 1 张复制进测试工作区，脚本逐张走 读取→generate_card
  断言无错（写 app/scripts/smoke.md 手册 + src-tauri 集成测试遍历语料子集）。
- [ ] `pnpm build` + `cargo test` + tools/check_parity.sh 154/154。提交。

### Task 8: 阶段验收与文档

- [ ] 全链路核对 spec 第六节四项；PROGRESS.md 增"阶段三（UI）"小节记录骨架完成；
- [ ] 提交：`git commit -m "阶段二骨架验收：打开工作区→编辑→预览链路"`

## 自检备注

- 旧前端功能面大（DeckBuilder/内容包/TTS/图床），本计划只做骨架链路——
  与 spec 不做清单一致，不算遗漏；
  （后注 2026-06-13：DeckBuilder 牌库制作功能已移除，由内容包取代；本计划创建的
  DeckBuilderStub 占位页已删除。）
- box_position 首版返回空数组已在 spec 声明（点击定位为可选项）；
- 所有新 bin crate（src-tauri）必须带 vendor RPATH build.rs——已写入 Task 3。
