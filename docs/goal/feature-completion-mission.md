# arkham-workshop 功能补全使命书（全自治多阶段·门控版）

**使命**：在 ~/goalremake/arkham-workshop 现有基线上，把旧工具（`../arkham-homebrew/`，
全程只读）剩余功能全部移植完成。共 5 个阶段，每阶段由客观出口门解锁下一阶段。
所有输出/注释/提交用简体中文。用户会在最后人工验证，验证不过会按 commit 回滚——
因此**提交粒度是生命线**：每个任务完成即一个独立中文 commit，禁止多任务混提交。

## 当前基线（不许倒退）

- 渲染引擎 154/154 逐卡 SSIM ≥ 0.98（`tools/check_parity.sh` 退出码 0）；
- 前端架构规范 `app/ARCHITECTURE.md`（features 切片、单文件 ≤300 行
  `pnpm lint:size` 强制、视觉只从 shared/theme/tokens.ts 取值）；
- 全量测试 `cargo test` 绿；`pnpm build` 零错误。

## 全局红线（最高优先级）

1. 每个阶段结束必跑 `tools/check_parity.sh`，154/154 不绿即视为本阶段失败，
   先修回归再继续；
2. `../arkham-homebrew/` 与 `../render-parity-fixtures/` 只读
   （对比脚本可读取，禁止写入）；
3. 禁止真实调用外部服务（GitHub 上传、ArkhamDB 线上、LaMa 服务）——
   一律接口实现 + mock 测试；
4. 新增任何产出二进制的 crate 必须带 vendor/pillow-libs RPATH 的 build.rs
   （参照 `crates/arkham-cli/build.rs`）；
5. 违反 ARCHITECTURE.md（>300 行 / 硬编码色值 / feature 互相直接 import）的
   代码不许提交。

## 阶段 A：编辑器深度功能

插画布局编辑器（拖拽/缩放/裁剪/旋转 picture_layout）、富文本编辑器工具栏
（BodyRichTextEditor 对等：图标标签插入/粗体/特性/风味）、复杂表单控件
（class-selector / slot-selector / stat-badge / cost-coin / level-ring /
encounter-group-select / RuneDial / CardTagsEditor / BindCardField）、
双面卡编辑（CardSideEditor，V2 正背切换）、文本边界编辑器（TextBoundaryEditor）、
box_position 真实返回（last_render_list 派生）+ 预览点击定位字段、
遭遇组图标的工作区配置接线（pipeline.encounter_groups_dir 钩子已留）。

**出口门**：`pnpm build` + `pnpm lint:size` + `cargo test` 全绿；
check_parity 154/154；冒烟脚本：语料每卡型取 1 张经 generate_card 命令逻辑
渲染无错并断言 box_position 非空。

## 阶段 B：导出链（老用户核心产出能力）

ExportHelper 移植到 Rust（导出规格/DPI/出血 mm→px 计算、调查员小卡固定
41×63 规则、镜像出血完整实现、LaMa 出血仅接口+配置不实调）、单卡导出、
牌组图片导出（牌库制作功能，后已移除）、PDF 导出（找 Rust PDF 库或逐规格装配）、
PNP 导出（含任务日志）。
前端补对应导出 UI。

**出口门**：新建 `tools/parity/verify_bleed.py`——旧栈 venv 以相同参数跑
镜像出血 vs Rust 产物，抽样语料每卡型 1 张，逐卡 SSIM ≥ 0.98
（同渲染门纪律：禁止调阈值/删样本）；PDF/图片产物文件生成成功且尺寸断言正确；
全量回归门复跑。

## 阶段 C：牌库与内容包

DeckBuilder（.deck 网格牌库、共享卡背、卡牌浏览选择）、内容包管理
（.pack 元数据/横幅/收录卡与遭遇组集）、编号方案生成与应用。
替换 DeckBuilderStub 占位页。

> 注（2026-06-13）：DeckBuilder 牌库制作（.deck 网格牌库、拼图/PDF 导出）已移除，
> 由内容包取代；本阶段仅内容包管理与编号方案保留。

**出口门**：构建+测试全绿；脚本化流程验证——程序生成样例 .deck/.pack 后经
命令面读写/编号应用，断言文件结构与旧格式兼容（用旧仓库样例文件做读取
兼容性单测）。

## 阶段 D：外部集成

TTS 统一脚本生成（移植 bin/tts_script_generator.py 与模板 templates/*.lua，
单测断言与旧实现输出字符串逐字相等——旧栈 venv 可执行旧生成器取期望值）、
TTS 物品导出、ArkhamDB 内容包导入/校验（旧样例 JSON 做单测）、GitHub 图床
（接口+mock）、图床检测、多语言卡牌支持页（LanguageConfig）。

**出口门**：TTS 生成器输出与旧栈逐字相等的单测全绿；ArkhamDB 导入样例单测绿；
构建+回归门复跑。

## 阶段 E：打包

桌面打包：`cargo tauri build` 本机 Linux 产物（deb/AppImage）构建成功并冒烟
检查（无显示器则核对产物完整性：二进制 ldd 指向 vendor 库、资源目录含 assets）；
Win/macOS 打包配置就绪（CI 工作流文件，不要求本机出包）；Android/iOS：补
Tauri 移动端配置与移动端触控适配（响应式布局复查），环境缺 SDK 时记录
BLOCKER.md 不阻塞收尾。

**出口门**：Linux 产物构建成功；PROGRESS.md 全阶段收尾总结。

## 纪律

- 顺序执行，不用子代理；每任务一个中文 commit（动词开头），阶段完成追加一个
  「阶段X完成：…」标记 commit 并更新 PROGRESS.md——这是用户回滚验证的锚点；
- 移植以旧实现为行为基准：动手前读旧源码对应模块，存疑处以旧栈实际运行结果
  为准（tools/parity/.venv 可执行旧代码取期望值）；
- 某门连续 ≥3 次实质尝试不达标 → 停止写 BLOCKER.md（现象/已试方案/疑似根因/
  解法选项）等人工裁决，期间可继续不依赖该门的其它阶段任务，但不得宣称该门通过；
- 绝不伪造进度：门没过就如实说没过，mock 测试明确标注 mock，跳过的明说。

## 第一步

读 PROGRESS.md 与 app/ARCHITECTURE.md 恢复上下文 → 通读旧前端
IllustrationLayoutEditor.vue / BodyRichTextEditor.vue 等阶段 A 对应源码 →
从插画布局编辑器开始逐任务推进。
