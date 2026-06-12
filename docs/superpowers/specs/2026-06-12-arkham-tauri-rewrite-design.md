# arkham-homebrew Tauri 重构设计（整体蓝图 + 阶段一详设）

日期：2026-06-12
状态：已评审通过

## 背景与目标

旧项目 `arkham-homebrew`（阿卡姆恐怖 LCG 自定义制卡工具）存在两大痛点：

1. 内部逻辑管理混乱（渲染、业务、导出耦合在约 1 万行根级 Python 模块中）；
2. Python 打包到 Android 极其困难（Kivy/buildozer 链路脆弱）。

重构方案：**Tauri 2 + Rust 后端 + React 前端**，在新目录 `arkham-workshop` 下从零搭建，
支持全平台打包（Windows / macOS / Linux / Android / iOS）。

**生死门约束**：渲染结果必须与旧 Python（Pillow）引擎对老用户存档保持感知一致，
否则重构没有价值。渲染对等是第一阶段，且是后续一切工作的前置验收门。

## 不变量（全程红线）

- 用户存档（`.card` JSON V1/V2）格式不变，新引擎直接读旧存档；
- 渲染对等验收以 `render-parity-fixtures` 语料包为准：**154 张逐卡 SSIM ≥ 0.98**；
- 严禁为通过验收而：调低阈值、修改/重渲 golden、删减语料、跳过卡型、用平均值掩盖单卡崩坏；
- 移植渲染算法时：magic number、取整方式、坐标、绘制顺序一律照抄旧代码，
  禁止"顺手优化"；行为修正必须有校准证据，禁止凭感觉调参。

## 一、整体蓝图

### 1.1 技术栈

| 层 | 选型 | 理由 |
|---|---|---|
| 应用壳 | Tauri 2 | 官方支持 Android/iOS，全平台打包，体积小 |
| 渲染引擎 | Rust：freetype-rs + image crate | Pillow 底层就是 FreeType，绑定同一 C 库可做到字形度量逐像素一致，换行点必然相同；FreeType 在 Android NDK 交叉编译成熟 |
| 后端业务 | Rust（arkham-core crate） | 工作区/导出/集成逻辑 |
| 前端 | React + TypeScript + Vite | 生态最大，移动端适配方案最成熟；组件库选型留到阶段二详设 |

明确排除的选型：skia-safe（构建复杂度复刻了 Python 编安卓的痛点）；
纯 Rust 字形栅格（ab_glyph/swash 与 FreeType 度量有系统性差异，换行一致性无保障）。

### 1.2 仓库结构

```
arkham-workshop/
├── crates/
│   ├── arkham-render/      # 渲染引擎库（阶段一全部产出，纯库，无 UI/Tauri 依赖）
│   ├── arkham-cli/         # 渲染/对比命令行（语料验收入口，无人值守专用）
│   └── arkham-core/        # 阶段二起：工作区、文件管理、导出、外部集成
├── src-tauri/              # Tauri 2 壳（桌面 + 移动端）
├── app/                    # React + TypeScript + Vite 前端
├── assets/                 # fonts/ images/ cardback/ 从旧项目原样复制（对等的一部分）
└── docs/superpowers/specs/ # 设计文档
```

### 1.3 阶段划分

每阶段独立 spec → plan → 实施 → 验收门；验收不过不进下一阶段。

| 阶段 | 内容 | 验收门 |
|---|---|---|
| 一 | Rust 渲染引擎对等（本文档详设） | 154 张语料逐卡 SSIM ≥ 0.98 |
| 二 | Tauri 壳 + 工作区/文件管理 + React UI 骨架（桌面优先，保持旧 UX 交互） | 打开工作区→编辑→预览全链路可用 |
| 三 | 导出链：出血/PDF/PNP/单卡导出/TTS（ExportHelper.py 移植） | 出血导出与旧引擎对比验收 |
| 四 | 外部集成：ArkhamDB 导入、GitHub 图床、遭遇组/内容包/编号方案 | 功能全量对等 |
| 五 | 移动端 UI 适配（触控交互）+ 全平台打包 | 各平台产物可安装可用 |

功能迁移策略为**全量对等**（老用户无损迁移），按上述依赖顺序分阶段完成。

注意：用户口中的"出血生成"属于阶段三（ExportHelper）；阶段一语料是
739×1049 / 1049×739 **无出血**标准尺寸，golden 已锁定此口径。

## 二、阶段一详设：arkham-render 渲染引擎

### 2.1 输入契约

- 输入：`.card` JSON（V1 单面 / V2 `version=="2.0"` 双面），图片以
  `picture_base64` 内嵌或路径引用；
- 输出：RGB(A) 位图，竖版 739×1049，横版 1049×739，与 golden 像素尺寸完全一致；
- 支持卡型 = 旧引擎 `create_card.py` 派发表集合（调查员卡/调查员卡背/大画-技能卡/
  大画-事件卡/大画-支援卡/升级卡/故事卡/行动卡/冒险参考卡/规则小卡/敌人卡/诡计卡/
  地点卡/场景卡/密谋卡/场景卡-大画/密谋卡-大画/场景卡背/密谋卡背/特殊图片/调查员小卡/
  玩家卡）；**密钥卡不支持**，复刻旧引擎报错行为（对应 `ValueError('卡牌类型错误')`）。

### 2.2 入口语义（逐行复刻 `WorkspaceManager.generate_card_image(silence=False)`）

这是 golden 的生成入口，也是旧前端"出血生成"路径的底层入口，页脚元数据完整。
其他入口（`silence=True` / `create_card_bottom_map`）会跳过页脚，**不在对等范围**。

```
1. 卡背类型短路（玩家卡背/遭遇卡背/定制卡背/敌库卡背 → 直接加载卡背图，center_crop 到 739×1049）
2. use_external_image == 1 短路（等比缩放 LANCZOS + 居中裁剪到目标尺寸）
3. 语言设置（language 字段 → FontManager.set_lang，默认 zh）
4. create_card 派发（按 type 进入对应卡型版式函数）
5. 遭遇组图标（encounter_group + 配置目录存在时绘制；语料对比运行时不配置目录，
   与 golden 生成环境一致——已验证 golden 图标槽位为空）
6. 页脚 set_footer_information（画师/版权/遭遇组编号/卡牌编号/页脚图标；
   调查员 big-art 页脚带 glow+stroke 特效；调查员小卡跳过页脚）
7. version=="2.0" → 正背两面分别走上述管线（对应 generate_double_sided_card_image）
```

### 2.3 模块分解（架构重组，算法照抄）

约 7500 行 Python 渲染相关代码的移植映射：

| Rust 模块 | 对应 Python | 职责 |
|---|---|---|
| `parser` | rich_text_render/HtmlTextParser.py（546 行） | 富文本标记解析 |
| `layout` | rich_text_render/VirtualTextBox.py（1075 行） | 虚拟文本框、**换行决策**、字号自适应 |
| `rich_text` | rich_text_render/RichTextRenderer.py（1583 行） | 富文本绘制编排 |
| `raster` | （Pillow 内部行为） | freetype-rs 字形度量与栅格化，参数对齐 Pillow |
| `compose` | PIL Image 操作 + enhanced_draw.py（587 行） | paste/resize/crop/rotate、描边/发光特效 |
| `card_types/` | create_card.py（2467 行） | 每卡型一个文件的版式函数，忠实移植派发表 |
| `card` | Card.py（1778 行） | 模板装配、属性图标、页脚、遭遇组图标 |
| `resources` | ResourceManager.py（1062 行） | 字体/图片资源加载、语言映射 |

每个模块边界清晰、可独立测试；模块**内部**的数值逻辑严格照抄 Python
（包括 magic number 与取整方式——它们就是兼容性本身）。

### 2.4 校准策略（风险前置，分关卡推进）

最大风险：FreeType 参数（load_flags / hinting / render_mode）与 Pillow 不一致
→ 字形 advance 差 1px → 换行点漂移 → 整段文本崩坏。对策是在移植版式**之前**
先过两道校准关卡：

- **关卡 0｜字形校准**：本机 venv 安装 Pillow 12.1.1（与 golden 生成环境同版本），
  对项目全部字体 × 常用字号生成单字符/单行基准图与度量值（getlength/getbbox），
  Rust 侧用 freetype-rs 复现到**逐像素一致**，锁定参数组合并固化为回归测试。
  此关通过后，换行一致性获得数学保证。
- **关卡 1｜图像操作校准**：LANCZOS resize、alpha paste、rotate、crop 与 Pillow
  输出对比；差异超出 SSIM 容忍则移植 PIL 对应 resample 核的实现。
- **关卡 2｜卡型分批对等**：由简到难——冒险参考卡/规则小卡 → 故事卡/行动卡 →
  技能/事件/支援 → 敌人/诡计/地点 → 场景/密谋（含大画）→ 调查员（含卡背）→
  定制卡/特殊图片。每批跑该卡型语料子集，SSIM 过线才进下一批。

### 2.5 验收流水线（无人值守接口）

```bash
arkham-cli render  --corpus <dir> --assets <dir> --out candidate/
arkham-cli compare --golden <dir> --candidate <dir> --threshold 0.98 \
                   --report report.json --diff-dir diffs/
```

- SSIM 用 Rust 实现，算法兼容 `skimage.metrics.structural_similarity` 默认参数；
  自检要求：golden 与自身对比必须 = 1.0；
- **逐卡判定**，双面卡同时比 `<id>.png` 与 `<id>_back.png`；
- 失败卡输出差异高亮图到 `diffs/`，便于人工抽查；
- 无法当场解决的问题如实记入 `BLOCKER.md`，禁止伪装通过；
- `report.json` 机器可读（逐卡 SSIM、通过/失败清单、汇总），无人值守验收
  只依赖此文件 + CLI 退出码（全通过 0，否则非 0）。

### 2.6 测试策略

- **单元测试**：parser/layout 等关键算法移植时，先用旧 Python 引擎导出
  "输入→输出"对照数据并固化为 Rust 测试夹具（例：某段富文本 → 换行后行列表）；
  覆盖率目标 80% 以上，外部依赖（文件系统、字体加载）可注入或用测试资产；
- **集成测试**：语料 SSIM 流水线；`cargo test` 内含冒烟子集（如前 10 张）；
- **回归**：关卡 0/1 的校准用例全部固化为测试，防止后续改动破坏参数对齐。

### 2.7 错误处理

- 不支持的卡型返回明确中文错误（复刻旧引擎语义）；
- 资源缺失（字体/模板图）报错并指明缺失路径，禁止静默降级；
- 渲染失败如实向上传播，CLI 如实计入失败清单。

### 2.8 资产迁移

从 `arkham-homebrew` 原样复制到 `assets/`（视为对等的一部分，不得改动）：

- `fonts/`（含语言映射配置）——关卡 0 校准与换行一致性的根基；
- `images/`（卡牌模板、属性图标等全部美术资源）；
- `cardback/`（四种卡背图）。

## 三、已验证的关键事实（设计依据）

1. golden 生成入口为 `generate_card_image(silence=False)`，**含**页脚元数据
   （画师/版权/编号/图标），复刻 server.py 生成路径（来源：gen_golden.py 与
   workspace_manager.py 源码）；
2. golden 的遭遇组图标槽位为空（已抽样放大密谋卡 001 在 (742,85) 的图标位验证），
   语料对比无需遭遇组图标资源；
3. 语料 154 张覆盖 15 种卡型，正背面、class、level、正文长度分层抽样；
   密钥卡无 ground truth，明确排除；
4. golden 生成环境：Pillow 12.1.1 + numpy，字体来自 arkham-homebrew/fonts。

## 四、范围外（YAGNI）

- 密钥卡渲染（旧引擎不支持，无基准）；
- 渲染性能优化（先对等，后优化；优化不得改变输出像素）；
- 阶段二至五的详细设计（各自独立 spec，待前序阶段验收后编写）。
