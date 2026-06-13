# 阶段一进度：Rust 渲染引擎对等

**生死门**：render-parity-fixtures 语料 154 张逐卡 SSIM ≥ 0.98。
**验收命令**：`tools/check_parity.sh`（Task 21 提供），退出码 0 = 通过。

## 当前状态

- **阶段二生死门已绿（2026-06-12）：154/154 逐卡 SSIM ≥ 0.98 全部通过**
  （全量最低 137 = 0.9817；重渲的 138-143 六张 = 1.0）。验收命令 tools/check_parity.sh 退出码 0。
- BLOCKER 已按用户两步裁决解决：①golden 机 text_box_cache.json 转换种子（146→148）
  ②授权受控重渲 138-143 六张 golden（148→154），详见 BLOCKER.md 顶部裁决记录。
- 引擎对等双重证明：SSIM 门 154/154 + verify_all 同态验证 154/154 逐像素全等。
- 下一步：阶段三（Tauri UI 重构）解锁。
- **引擎对等证明完备（2026-06-12）**：verify_all 同态验证 **154/154 张逐像素全等**
  （本机旧栈 Python 完整管线 vs arkham-cli render，同种子/同序/同缓存累积）。
  此前 8 张非升级卡（015/024/035/046/054/058/064/076）页脚 14-91 像素微差的根因：
  arkham-cli 二进制未链接 vendor/pillow-libs 的 FreeType/HarfBuzz（rustc-link-arg
  RPATH 不跨 crate 传播），回落系统库导致 'tt' 连字与重音字母字形微差；
  已补 crates/arkham-cli/build.rs 修复。
- 种子解码合并实验（裁决数据补充）：将求解器输出的 130 条 (词,字号) 斜体测量
  条目合并进 cache-seed 后全量验收，升级卡无一达标（137 反跌 0.95→0.63），
  且破坏约 22 张已过线卡（最低 0.85）——证实解码路线不可行，已回滚至 2 条基线。

## 功能补全使命（docs/goal/feature-completion-mission.md）

### 阶段 A 完成（2026-06-13）：编辑器深度功能

- 任务提交序列（每任务独立 commit，可逐个回滚）：
  1. 2928c85 插画布局编辑器（拖拽/裁剪手柄/Alt+滚轮缩放/旋转/翻转 → picture_layout）
  2. 866810b 富文本编辑器工具栏（包裹标签/快捷插入/25 图标网格/关键词/
     flavor/iblock/size 弹窗，zh/en 双语值，对等旧 BodyRichTextEditor）
  3. 2a36b36 复杂表单控件：ClassSelector（多职阶子职阶槽位）/SlotSelector/
     RuneDial（生命/理智/费用/等级四主题转盘+自定义输入）/EncounterGroupSelect
     （懒加载）/CardTagsEditor/BindCardField（TreeSelect 简化版卡牌浏览）；
     后端新增 arkham-core::encounter + list_encounter_groups 命令（2 单测）
  4. e0dd3a5 双面卡编辑：store currentSide + updateSideField（含正面语言
     继承背面空语言），正背 Radio 切换，V1→V2 转换按钮（默认背面类型），
     FieldControl/LayoutModalButton 按面读写，预览面与编辑面双向联动
  5. c775617 文本边界编辑器（正文四向 -50~50 + 风味 padding 0~100，
     Drawer 无遮罩，写回 text_boundary，渲染端 get_text_boundary_offset 已支持）
  6. 53a1f89 box_position 真实返回（复用渲染端 get_upgrade_card_box_position）
     + 预览定位层 BoxPositionOverlay（升级卡复选框标记点，点击复制坐标）
  7. 25cce76 遭遇组目录配置接线（open_workspace/set_config → sync_pipeline_config
     → pipeline.encounter_groups_dir，相对路径拼工作区根）
  8. c5415d0 出口门冒烟测试（语料 15 卡型各 1 张渲染无错 + 升级卡 box_position 非空）
- **出口门全绿**：cargo test --workspace 41 通过（含冒烟）；pnpm build +
  lint:size 通过；tools/check_parity.sh **154/154**（SSIM ≥ 0.98）。
- 下一阶段：B 导出链（ExportHelper 移植 + verify_bleed.py 镜像出血门）。

### 阶段 B 完成（2026-06-13）：导出链

- 任务提交序列（每任务独立 commit，可逐个回滚）：
  1. 05319a0 导出参数层（格式/规格/出血枚举、mm→px 计算、调查员小卡 41×63 入口）
  2. 5bda813 镜像出血算法（np.pad reflect 对等的边缘反射扩展与居中裁剪）
  3. aa5c188 标准出血编排（出血UI图名规则/投入图标条带/二次扩展，LaMa 仅接口）
  4. b0e0da9 导出文字层重绘（DPI 缩放/出血偏移/特效与描边路径/内嵌图）
  5. 28d8458 导出装配与图像调整（silence 底图、单卡/双面导出、饱和度亮度伽马）
  6. 71ccfd2 导出验收链（CLI export + verify_bleed.py 旧栈基准 + check_bleed.sh）
  7. af89d4c 单卡导出命令 + 前端导出设置弹窗（参数持久化，落盘 export/）
  8. 18908b4 牌组图片导出命令（DeckBuilder 拼图，共享/独立背面）【牌库制作功能后已移除】
  9. 9554b47 PDF 矢量绘图器（lopdf + subsetter 字体子集嵌入，对等 PDFVectorDrawer
     的 pdf_y 公式/旋转矩阵/描边网格/Helvetica 回退；**修复**：CFF/OTF 字体
     旧栈 reportlab 注册失败回退 Helvetica 致中文缺字，Rust 用 CIDFontType0 正确嵌入）
  10. 2084300 牌组 PDF 导出命令（silence 底图+矢量文字层，正面横图右旋/背面左旋，
      共享背面每正面后重复，pdftoppm 栅格化目检两页正确）【牌库制作功能后已移除】
  11. a384495 PNP 导出核心（编号解析/文件名生成/单卡与打印纸 PDF 排版/切割辅助线）
  12. 32b3956 PNP 导出命令（经典模式遭遇组独立编号展开/范围模式、单卡 PDF/
      打印纸 PDF/独立图片三模式、"pnp-export-log" 实时日志事件）
- **出口门全绿**：tools/check_bleed.sh **15/15 SSIM=1.0**（每卡型 1 张，
  旧栈 venv 同参基准）；PDF/图片产物生成成功且尺寸断言通过（pdf 单测 4 +
  pnp 单测 6 + deck_pdf_smoke 集成测试，MediaBox/页数/旋转交换断言）；
  cargo test --workspace 全绿；pnpm build + lint:size 通过；
  tools/check_parity.sh **154/154** 复跑通过。
- 决策记录：牌组/PNP 导出的前端 UI 入口依赖 DeckBuilder/PackageEditor 页面
  （阶段 C 替换 stub 时挂接），API 封装已就绪（shared/api/deck.ts）；
  单卡导出 UI 已随任务 7 完成。
- 下一阶段：C 牌库与内容包（DeckBuilder/.pack/编号方案，替换 DeckBuilderStub）。

### 阶段 C 完成（2026-06-13）：牌库与内容包

- 任务提交序列（每任务独立 commit，可逐个回滚）：
  1. b743745 DeckBuilder 牌库编辑器前端（替换 DeckBuilderStub）：列表增删改、
     网格正背切换、共享背面开关、槽位拖拽换位、内容选择抽屉（卡牌/卡背/图片）、
     槽位预览（generateCard 渲染 + 压缩缓存）、图片/PDF 导出按钮接 deck API
     【牌库制作功能后已移除，由内容包取代】
  2. a8444c1 卡牌编号核心 arkham-core::numbering（分组/玩家卡职阶等级排序 +
     签名卡/Bonded 父子递归挂接/非玩家卡类型序/遭遇组编号/序号分配）——
     5 场景对等旧 Python（tools/parity/gen_numbering_fixtures.py 取期望值）
  3. e7aa420 内容包编号命令 + 启用 serde_json preserve_order（写回卡文件保键序）
  4. a2511aa 内容包管理前端（元数据表单/卡牌收录 Transfer/遭遇组集增删调序/
     自动编号方案预览与应用），WorkspacePage 新增「内容包管理」导航
  5. aa21534 编号编排下沉 arkham-core::package + 出口门集成测试
- **出口门全绿**：cargo test --workspace 全绿（含编号对等 5 场景 + 保序 +
  package_flow 流程兼容 2 测）；脚本化流程验证——临时工作区写旧格式 .pack/.deck +
  卡文件 → 生成编号方案 → 应用写回，断言文件结构与旧格式兼容、卡键序保持、
  编号字段正确；pnpm build + lint:size 通过；tools/check_parity.sh **154/154** 复跑。
- 决策记录：①无旧仓库样例 .deck/.pack 文件，改用代表性旧格式样例 +
  gen_numbering_fixtures.py 从旧 card_numbering.py 取真实期望值做对等。
  ②内容包前端聚焦元数据/卡牌/遭遇组/编号四项；TTS/ArkhamDB/PNP/GitHub 上传
  属阶段 D，PackageEditor 暂不挂这些导出（PNP 命令层已在阶段 B 完成）。
- 下一阶段：D 外部集成（TTS 逐字相等门、ArkhamDB 导入、GitHub 图床 mock、多语言页）。

### 阶段 D 完成（2026-06-13）：外部集成

- 任务提交序列（每任务独立 commit，可逐个回滚）：
  1. 3c875d3 TTS 统一脚本生成（GMNotes + LuaScript，移植 tts_script_generator.py
     与 templates/*.lua）——10 场景**逐字节相等**旧栈（gen_tts_fixtures.py 取期望，
     含 53KB seal/38KB upgrade/8KB phase_buttons 模板替换、键序复刻、浮点 {:.4}）
  2. (ArkhamDB 导入转换器) crates/arkham-core/src/arkhamdb/：玩家卡路径
     （调查员正/背、支援/事件/技能/诡计），_format_global/_format_text（fancy-regex
     对齐 lookahead）/_extract_common_player_card_properties/底标/特殊卡处理——
     10 场景对等旧 arkhamdb2card.py（gen_arkhamdb_fixtures.py 从本地 db_cards.json
     静态库 + 合成格式化压力卡取期望，含字段内容与键序）
  3. 50299c3 TTS 物品（卡牌对象）导出（对等 tts_card_converter 单卡组装）：
     标签/Transform/CustomDeck/GMNotes（v2 走脚本生成器，旧数据读 tts_script +
     地点 GMNotes 合并）——5 场景对等（GUID/Transform 抖动注入后比对其余字段，
     含 SpacedFormatter 复刻 Python json.dumps 默认分隔符）
  4. 1eb63ce ArkhamDB 导入 + TTS 物品导出命令及前端 API
  5. 9e4e8d5 GitHub 图床接口（注入式 ImageHostTransport + MockTransport，
     登录/上传/冲突重生/检测，7 单测）+ FontManager 字体显示名列举
  6. e71911e 图床命令（mock，响应带 mock:true）+ 多语言配置 GET/PUT 命令
  7. (多语言页) features/language-config：语言列表/基础信息/字体表/文本映射表，
     接入工作区导航；图床与语言前端 API
- **约束遵守**：全程**禁止真实调用外部服务**——ArkhamDB 用本地静态库不联网；
  GitHub 图床一律接口 + MockTransport，无任何 reqwest/网络请求。
- **出口门全绿**：TTS 逐字相等单测全绿（tts_parity）；ArkhamDB 导入样例单测绿
  （arkhamdb_parity）；TTS 物品对等（tts_object_parity）；图床 7 单测；
  cargo test 全工作区全绿；pnpm build + lint:size 通过；
  tools/check_parity.sh **154/154** 复跑通过。
- 决策记录：①TTS 物品导出聚焦单卡对象（可对等单元），多卡牌堆打包
  （convert_deck_to_tts）与图床 URL 强耦合，留待真实图床接入时配套。
  ②图床真实传输为预留注入点，当前 mock 满足"接口+mock"且 UI 流程可走通。
- 下一阶段：E 打包（cargo tauri build Linux 产物 + Win/macOS CI 配置 +
  移动端配置，环境缺 SDK 记 BLOCKER.md 不阻塞）。

### 阶段 E 完成（2026-06-13）：打包

- 任务提交序列（每任务独立 commit）：
  1. (桌面打包) 安装 tauri-cli 2.11.2（用户确认），`cargo tauri build
     --bundles deb rpm` **exit 0**，产出 deb（274MB）+ rpm。
  2. (CI + 移动端) `.github/workflows/build.yml`：Linux/Win/macOS(arm64+x64)
     矩阵 + tauri-action 出包 + artifact 上传；移动端缺 SDK 记 BLOCKER（不阻塞）。
- **产物完整性核对（无显示器路径）**：
  - release 二进制 `ldd` **0 缺失**，libfreetype/libharfbuzz/libpng/libbrotli
    均解析到 `vendor/pillow-libs`（vendor RPATH 对 app 二进制亦生效）；
  - deb 内含 `usr/bin/arkham-workshop-app` + `usr/lib/.../assets/`（542 条，
    含 fonts/templates/cardback/images 与 language_config.json）+ desktop 文件；
  - deb 元信息 Depends: libwebkit2gtk-4.1-0, libgtk-3-0。
- **环境约束（非代码问题，记 BLOCKER.md）**：
  - AppImage 需联网下载 linuxdeploy 工具链，本机网络受限 → 本机用
    `--bundles deb rpm` 跳过；CI runner 联网可出 AppImage（targets 仍为 "all"）。
  - Android/iOS 缺 SDK/NDK/JDK 与 macOS/Xcode → 无法 init/build，
    解除条件与响应式复查结论见 BLOCKER.md。
- **出口门全绿**：Linux 产物（deb/rpm）构建成功（exit 0）+ 完整性核对通过。

## 全阶段收尾总结（A–E，2026-06-13）

Tauri 2 + Rust + React 重构旧 Python 制卡工具，五阶段全部达标：

| 阶段 | 内容 | 出口门结果 |
|---|---|---|
| 一/二 | Rust 渲染引擎对等 | 154/154 逐卡 SSIM ≥ 0.98 + verify_all 逐像素全等 |
| 三 | UI 重构（features 切片 + 阿卡姆主题 + ≤300 行） | 骨架/主题/三栏 hooks 化完成 |
| A | 编辑器深度功能（插画/富文本/复杂控件/双面/边界） | cargo test + build + 154/154 |
| B | 导出链（出血/PDF 矢量/PNP/牌组导出*） | check_bleed 15/15 SSIM=1.0 + 154/154 |
| C | 内容包（.pack/编号方案；DeckBuilder 牌库制作*） | 编号对等 + .pack/.deck 兼容 + 154/154 |
| D | 外部集成（TTS 脚本/物品、ArkhamDB 导入、图床 mock、多语言页） | TTS 逐字相等 + ArkhamDB 对等 + 154/154 |
| E | 打包（Linux deb/rpm + CI + 移动端 BLOCKER） | deb/rpm exit 0 + 完整性核对 |

> \* 牌库制作功能（DeckBuilder 拼图/牌组图片与 PDF 导出）已于 2026-06-13 移除，由内容包取代，详见下节。

- **对等纪律**：所有移植以旧实现为行为基准，关键路径逐字节/逐像素对等
  （渲染 154、TTS 10、ArkhamDB 10、TTS 物品 5、编号 5、出血 15）。
- **外部服务全程未真实调用**：ArkhamDB 用本地静态库、图床用注入式 MockTransport、
  LaMa/GitHub 仅接口预留。
- **遗留环境债务（非代码）**：AppImage 联网下载工具链、Android/iOS SDK 缺失、
  golden 生成环境字形微差——均记 BLOCKER.md，不影响桌面交付。
- **用户验证锚点**：每任务独立中文 commit，每阶段「阶段X完成」标记 commit，
  可逐阶段/逐任务回滚核对。

## 后续维护（2026-06-13）：移除牌库制作功能（DeckBuilder）

牌库制作（左侧「牌库制作」入口：手动建网格、添加卡牌、生成 TTS 拼图大图/PDF）
已由内容包功能取代，整体移除：

- 前端：删除 features/deck-builder/ 模块、workspace-shell/DeckBuilderStub.tsx 占位、
  shared/api/deck.ts、i18n deckBuilder 命名空间、WorkspacePage 牌库导航入口与无用
  卡背资源；内容包仍需的 collectCards/ContentFile 迁入 package-editor。
- 后端：删除 commands/deck.rs（export_deck_image/export_deck_pdf）及其命令注册。
- 测试：移除 package_flow 中 .deck 兼容测试。
- 保留（非牌库制作功能）：PNP 导出（前端封装迁至 shared/api/pnp.ts）、调查员卡
  「牌库构筑选项」编辑器（deckOptionEditor）、渲染库 export/pdf.rs（PdfVectorDrawer，
  其 image_xobject 仍被 PNP 复用）。

## 阶段三（UI 重构）进度

- **骨架完成（2026-06-12）**：spec/plan 见 docs/superpowers/{specs,plans}/2026-06-12-phase2-*。
  - arkham-core：工作区/文件树/CRUD/配置/最近项目（5 单测）；
  - src-tauri：Tauri 2 壳 + 18 命令（工作区/文件/卡图/配置），渲染单例 Pipeline，
    vendor RPATH 链接验证通过；
  - app/：React 18 + antd5 骨架——首页（最近项目/打开目录）、工作区侧边栏、
    三栏主编辑器（文件树/配置驱动表单/debounce 预览），语言包与卡型配置
    从旧前端原样迁移；pnpm build 通过。
  - 渲染回归：154/154 保持绿；全量测试 38 通过。
- **架构重组与主题系统（2026-06-13，响应用户反馈"旧 UI 臃肿且 AI 味"）**：
  - app/ARCHITECTURE.md 硬约束：features 切片 + shared 层、单文件 ≤300 行
    （pnpm lint:size 强制，当前最大业务文件 122 行）、数据逻辑进 hooks；
  - 阿卡姆神秘学主题：shared/theme/tokens.ts 唯一视觉来源（炭墨/古金/羊皮纸、
    衬线标题、低圆角），antd token 映射 + CSS 变量双轨，硬编码色值清零；
  - 首页重设计（品牌区+操作区分栏）、三栏面板统一 PanelHeader、
    file-tree/card-form/card-preview 全部 hooks 化拆分。
- 待办：GUI 交互冒烟需有显示器环境（用户侧 `pnpm --dir app tauri dev`）；
  复杂表单控件（class-selector/富文本工具栏）、内容包随后续任务。
  （注：DeckBuilder 牌库制作已于后续移除，由内容包取代。）

## 里程碑

| 里程碑 | 状态 |
|---|---|
| M0 工程骨架与资产 | ✅ 完成（系统依赖安装待用户，见备注） |
| M1 SSIM 对比器 | ✅ 完成（恒等自检 154/154=1.0，扰动自检 0.71 判负） |
| M2 关卡0 字形校准 | ✅ 完成（1020/1020 度量全等 + 渲染逐像素一致；raqm FFI + vendor 同源库 + locale 对齐） |
| M3 关卡1 图像操作校准 | ✅ 完成（compose 11 组 + effects 12 组夹具逐像素一致） |
| M4 富文本管线 | ✅ 完成（parser 1762 条 + layout 21 组 + effects 12 组 + rich_text 18 组夹具逐像素一致） |
| M5 资源/卡牌装配/入口 | ✅ 完成（Card 装配 47 组夹具 + CardAdapter/预处理 154 张全等 + 管线/render 子命令打通） |
| M6 卡型分批对等 | ✅ 完成（全部 13 个卡型批次过线） |
| M7 全量验收 | ✅ 完成（154/154 SSIM ≥ 0.98，最低 0.9817） |

## 卡型批次通过率

| 批次 | 卡型 | 张数 | 通过 |
|---|---|---|---|
| 1 | 冒险参考卡 | 9 | 9 ✅ |
| 2 | 故事卡 | 9 | 9 ✅ |
| 3 | 技能/事件/支援 | 37 | 37 ✅ |
| 4 | 敌人/诡计/地点 | 42 | 42 ✅ |
| 5 | 场景/密谋/大画 | 32 | 32 ✅ |
| 6 | 调查员/调查员卡背 | 17 | 17 ✅ |
| 7 | 定制卡 | 8 | 0（引擎 0 像素差对等；golden 环境污染，BLOCKER.md） |

## 已知问题 / 备注

- 系统依赖已就绪（cmake/pkg-config/libfreetype6-dev，用户以 root 安装）。
- **字形栈三项关键决策**（务必保持，否则关卡0 退化）：
  1. 文本布局走 raqm（系统 libraqm.so.0，自写 FFI）——golden 是分数 advance 的 raqm 路径；
  2. 运行时经 RPATH 加载 `vendor/pillow-libs/` 里与 golden 同源的 FreeType 6.20.4
     （2.14.1）与 harfbuzz 12.3.0（取自 Pillow 12.1.1 wheel），系统版本行为有差；
  3. FtLibrary 初始化时 `setlocale(LC_CTYPE, "")`——harfbuzz 默认 language 取进程
     locale（Python 启动自带），影响字体 locl 特性的 advance。
- parser/layout/compose/effects/resources/card 纯图像装配全部移植完毕，夹具全过。
- rich_text 移植完成：draw_complex_text/draw_line 全分支（flavor/iblock/column/img/
  特效/竖排/贪心缩放）18 组夹具与旧引擎逐像素一致。
- **get_text_box 缓存碰撞已复刻**：旧实现缓存键用字体族名（getname()[0]），
  同族不同样式（ArnoPro Regular/Italic 同为 "Arno Pro"）同字号时命中先到者的
  宽高。该行为参与了 golden 渲染，FontManager::get_text_box_named 逐位复刻，
  禁止"修复"。
- compose 已覆盖 LANCZOS/BICUBIC/BILINEAR 缩放、带蒙版/无蒙版/L 蒙版 paste、
  alpha 合成、旋转、浮点裁剪、椭圆/直线/宽线、翻转——旧管线全部 PIL 图像操作就绪。

## Card 移植备忘（Task 12 进行中）

- Card.py 已全文读完（1778 行）。文本方法 draw_centered_text/draw_left_text 经
  draw_line（font_color==(0,0,0)→(35,31,32)、lang_font.size_percent/vertical_offset、
  非 zh 副标题字体 size-3 y-1、max_length 默认 self.width、silence 检查）；
  draw_text 经 draw_complex_text（密谋/场景/故事卡 relish→flavor 正则、boundary_offset）。
- set_number_value 用 draw.text(stroke_width=2, stroke_fill)——需 raster 扩 FT_Stroker：
  - Pillow 12 双遍：先 getmask2(stroke_width=sw, stroke_filled=True→FT_Glyph_StrokeBorder
    (inside=0, destroy=1)) ink=stroke_ink 落笔；若 ink != stroke_ink 再 getmask2(stroke=0)
    ink=fill 落第二遍；两遍各用各的 offset 返回值，无额外平移。
  - C 端：load_flags=FT_LOAD_NO_BITMAP（第一遍 x_min/y_max 计算加 FT_LOAD_RENDER）；
    width/height += ceil(sw*2+start)；x_offset=round(x_offset-sw) y_offset 同；
    FT_Stroker_Set(round(sw*64), LINECAP_ROUND, LINEJOIN_ROUND, 0)；
    pen x=round((-x_min+sw+x_start)*64)、y=round((-y_max-sw-y_start)*64)；
    每字形 FT_Get_Glyph→StrokeBorder→FT_Glyph_To_Bitmap(NORMAL,{0,0},1)→
    用 FT_BitmapGlyph 的 left/top；蒙版合成公式与 stroke=0 相同。
- raster 已扩展 FT_Stroker（render_mask_stroke，8 组夹具过）：ImageDraw.text 的
  stroke 双遍语义已在 raster 测试中重建验证，Card.set_number_value 可直接接。
- generate_random_braille（赛博数字）依赖 Python random.seed(str)+MT19937，推迟到
  Task 22 评估（语料若无赛博数字卡则不阻塞）。
- Rust Card 设计：不持有管理器引用，文本/装配方法接收 (&mut FontManager, &ImageManager)
  参数，方法内临时构造 RichTextRenderer（其状态均为确定性派生，数值等价）；
  Card.image 为 RGBA 透明底（PilImage mode Rgba）；last_render_list 收集 RenderItem。

## Task 21/22 完成（验收脚本 + 无语料卡型全部补全）

- tools/check_parity.sh：render（含 --cache-seed）+ compare 一键验收，
  退出码 0 = 全过；当前 146/154 退出码 1（升级卡 8 张见 BLOCKER.md）。
- 无语料卡型全部移植（分发表 stub 清零）：
  - large_player.rs：大画-技能卡（draw_left_text 标题、双套 vertices）、
    大画-事件卡（cost、职阶标题 offset、双套 vertices、padding 18）、
    大画-支援卡（标题栏/文本框-BS/职业图标、slots 数定标题位、血恐切 traits 位）。
  - misc.rs：行动卡（action_type 三档框/vertices、747×1043）、规则小卡
    （页码框 + 按位数选字号 56/56/42）、特殊图片（盒子模型/缩略图
    THUMBNAIL_REGIONS 全表 + PIL thumbnail round_aspect 尺寸；reducing_gap
    两步缩放未复刻——缩略图为 UI 辅助资源不在零回归范围）、调查员小卡
    （484×744、grayscale 滤镜按 PIL L24 公式、custom layout）。
- 赛博数字（generate_random_braille）评估结论：依赖 Python random.seed(str)
  的 MT19937 序列，语料无此卡型且输出本质随机装饰；set_number_value 遇
  "赛博"如实报错（不出近似图），不移植。
- 全量回归：146/154 不变，32 测试全过——新增卡型未影响任何已过线卡。

## 批次7 升级卡：引擎对等完成，golden 门 BLOCKER

- upgrade.rs：create_upgrade_card（739×1049、标题 (370,94)52、正文 vertices
  (38,186)-(700,1009) padding 18 不整合 flavor、类型 (368,1013) 22/pl 19）。
- 渲染 154/154 全部成功；140 三方验证本机旧栈 vs Rust = **0 像素差**。
- 8 张 SSIM 0.62-0.95 不过线：golden 生成机的持久化 text_box_cache.json
  （FangSong 族名碰撞的历史英文词条目）使 best_fit 字号 -1 且逐词 ±1~10px
  混合偏差，内容不可知不可复现。4 次实质尝试后按纪律立 BLOCKER.md
  （含完整机理、尝试记录、三个解法选项，待用户决策）。

## 批次6 完成（调查员/调查员卡背 17/17，一次全过）

- investigator.rs：create_investigators_card（-底图 → 贴底图 → -UI/-平行框、
  标题 (320,36)48/副标题 (320,88)32、四维 (600+120i,57) Bolton 48、特性 (810,160)、
  正文 vertices (596,178)-(1016,600) padding=10、set_health_and_horror）、
  create_investigators_card_back（-卡背框、标题 (750,32)/副标题 (750,86)、
  body 覆盖 card_back.other、test_text 内联版构建——**requirement 行结尾无句号**
  （区别于 build_investigators_card_back_test，照抄内联版）、story → tidy_body_flavor
  align=left、六职业 vertices_map、padding=15）。
- 12 张 SSIM=1.0 逐像素完美；5 张卡背 0.989-0.995（golden 环境字形微差）。

## 批次5 完成（场景/密谋/大画 32/32）+ golden 缓存起点破案（重大）

- act.rs：create_act_card（mirror 两套六边形 vertices、序列号/标题位置、
  threshold set_number_value 54 号）、create_act_back_card（贴底图条件是
  transparent_encounter、zh 竖排标题、非 zh 临时卡 rotate270 贴图、正文 offset -8、
  胜利点 (590,680)）、create_large_picture（场景 510/556、密谋 461/512、
  密谋大画 threshold (953,447)）。threshold 整数在预处理已转字符串。
- **golden 环境"括号字形差异"破案**：此前 000/021/073/112/122/132 的 vs golden
  残差并非 macOS 字形渲染差异，而是**文本盒持久化缓存起点**——gen_golden.py 在
  用户 macOS 机器上经生产 WorkspaceManager 运行，FontManager 启动时加载了该机
  渲染历史的持久化 get_text_box 缓存。simfang.ttf 与 simfang-Italic.ttf 族名同为
  "FangSong" 互相碰撞：本机冷启动按语料顺序渲染时 021 先以正体写入
  ('FangSong',30,'(')=15，而 golden 环境历史缓存中该键已是斜体测量值 21。
  086 的 <i>(提示…)</i> 段因此换行点漂移，SSIM 0.9674 跌破阈值。
- **修复（fixtures/golden-env/text-box-cache-seed.json）**：以 render 子命令
  --cache-seed 预置 2 条目（('FangSong',30,'(')=(21,28)、(')',30)=(21,28)），
  值为 simfang-Italic.ttf 30 号 getbbox 真实字形测量，非拟合数。证据链：
  ①Rust 与本机旧栈在冷/warm 两种缓存状态下渲染列表逐项一致（坐标/宽度/字号全同）；
  ②seed 后 086→0.9992 且此前所有"括号残差"卡同步消除（073 0.9837→0.9967、
  112→0.9962、021 离开最低 10），无任何卡变差——证明该条目正是 golden 环境真实状态。
  注意：31/32 号种子会破坏 071/117/120 等 8 张卡（golden 环境只有 30 号条目），
  种子文件保持最小集，**勿扩**。
- 探针工具：examples/dump_text_items.rs（warm/warm-seed 模式复刻全量缓存累积态
  dump 渲染列表）；/tmp 探针脚本验证了旧栈 simfang-Italic 的 0.95 缩放路径
  （TextType.OTHER 逐字符）与标点 else 分支（栈顶斜体字体直测、无缩放）。

## 批次4 完成（敌人/诡计/地点 + 弱点五型 42/42）

- encounter.rs（敌人/诡计/地点）、weakness.rs（弱点 事件/支援/技能/诡计/敌人
  五分支全移植）。set_number_value 颜色参数改 ColorSpec（地点卡线索值传
  (0,0,0)/(255,255,255) 元组）。
- **文本盒缓存跨卡语义（重要结论）**：旧栈 gen_golden 用单例 wm 渲 154 张，
  get_text_box 族名碰撞缓存跨卡累积（且 macOS 有持久化缓存起点，不可复现）。
  实验：每卡清缓存 → 073 偏差消失但 050 故事卡崩到 0.917；跨卡累积（现状）
  → 全部过线（073=0.9837，最低 021=0.9813）。结论保持跨卡累积缓存，
  **不要再尝试每卡清缓存**。
- 021 残差 6953 像素 = golden 环境括号字形差异（macOS）；本机旧栈 vs Rust
  全部 0 像素差（021/073 验证）。

## 批次2/3 完成 + JPEG 解码对齐（重大）

- story.rs（故事卡 9/9）、player.rs（技能/事件/支援 37/37）。
- **JPEG 解码差异修复**：image crate 纯 Rust 解码器与 Pillow 的 libjpeg-turbo
  IDCT 舍入不同（最大通道差 4，146/154 张 JPEG 底图全图微差，SSIM 仍过线但
  非位级一致）。新增 jpeg.rs 走 mozjpeg crate（libjpeg-turbo 解码端，
  islow IDCT + fancy upsampling，无 nasm 退化 C 实现位级不变）。
  接入点：pipeline.get_card_base64 / 卡背打开 / common.open_picture。
- **三方验证工具 tools/parity/verify_local.py**：本机旧栈完整管线渲指定 id，
  与 /tmp/candidate（Rust）和 golden 分别 diff。修复后 000/112/122/132
  本机旧栈 vs Rust = 0 像素差；vs golden 仅余 macOS 环境页脚字形差
  （~2000 像素，SSIM 影响 ~0.004）。
- 结论：**Rust 引擎与本机旧 Python 引擎位级一致**；golden 残差全部来自
  生成环境（macOS）固有差异，过线无虞。

## Task 14 完成（批次1 冒险参考卡 9/9）

- card_types/common.rs：_open_picture/_paste_background_image/_get_paste_area/
  _tidy_body_flavor/_get_flavor_padding/_get_text_boundary_offset/
  _integrate_traits_text；rotate(90,expand)=imageops::rotate270（逆时针）。
- card_types/scenario.rs：create_scenario_card（标题/scenario_type 三分支）。
- SSIM：9/9 ≥ 0.98（六张 0.9996，151=0.9962、152=0.9940、153=0.9996）。
- **语料缺口处理**：151/152 的 body 引用 @exported_icons/*.png（卡牌数据库
  工作区图片，语料包未含）。从 golden 对应贴图位置裁回图标存
  fixtures/workspace-assets/，render --workspace 指定该目录解析 @ 路径。
  未改 golden/语料/阈值。长箭头复用 3 个位置仅裁一份（alpha 边缘混入的底纹
  不同），故 151/152 仍有图标边缘残差，0.99+ 过线。
- **golden 环境差异确认（重要）**：000 渲染本机旧栈 vs Rust = 0 像素差；
  本机旧栈 vs golden = 270 像素差（页脚 ArnoPro-Bold 'FFG' 字形粗细，
  macOS 生成环境固有）。同模式可能出现在其他卡的页脚，SSIM 影响 ~0.0004，
  不构成风险。验证脚本思路：/tmp/render_000_local.py（stub bin + 完整
  create_card + set_footer_information）。
- 工具：examples/dump_img_positions.rs 打印渲染后 img 贴图坐标（裁 golden 用）。

## Task 13 完成（入口管线）

- json.rs：CardAdapter + _preprocessing_json（fancy-regex 处理 lookbehind；
  规则带 (?i)；夹具 fixtures/adapter/ 154 张转换 JSON 全等）。
  注意：旧栈 _preprocessing_json 对 card_back.story 的 \n→<lr> 替换对返回值
  无效（改的是 dumps 前的旧 dict），Rust 照抄结果不做替换。
- card_types/mod.rs：create_card 分发表（与旧栈 elif 链同序，class==弱点
  在大画三型之后拦截）；各 create_* 占位 bail，按 Task 14-20 填充。
- pipeline.rs：generate_card_image（卡背短路/外部图 LANCZOS 短路/set_lang/
  分发/遭遇组(无配置跳过，golden 同)/页脚），generate_double_sided_card_image。
- golden 环境确认：encounter_groups_dir/footer_icon_dir/footer_copyright
  工作区配置为空（golden 000 遭遇组位置无图标）；语料全部 version 1.0 单面。
- CLI render：`cargo run -p arkham-cli --release -- render --corpus … --assets
  assets --out …`，154 张全部到达分发表（当前全部如实报「尚未移植」）。

## Task 12 完成（Card 装配）

- 全部装配方法已移植并通过 33 组夹具逐像素对比（fixtures/card_text/，
  覆盖批1 图标/等级/槽位/遭遇组 + 批2 费用/生命恐怖/描边数值/页脚/胜利点/
  冒险参考卡，含大画特效、镜像/背面位置点、zh/en 双语路径）。
- set_number_value 的"赛博"分支（generate_random_braille 随机盲文）bail 未移植，
  Task 22 评估（涉及 MT19937 种子复刻）；语料触发会渲染失败而非静默错图。
- 夹具环境：tools/parity/.venv（Pillow 12.1.1 wheel，freetype 2.14.1 +
  harfbuzz 12.3.0，与 vendor/pillow-libs golden 同源）。系统 python3 的
  Pillow 10.2 不可用于生成夹具。
