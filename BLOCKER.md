# BLOCKER（已解决 2026-06-12）：升级卡 8 张（136-143）SSIM 门不可达——验收基准被 golden 生成环境私有缓存污染

> **裁决与解决（2026-06-12）**：用户两步裁决落地，门已绿（154/154）：
> 1. **解法①**：用户提供 golden 机 `~/...text_box_cache.json`（12000 条，FangSong 9760 条），
>    经 tools/convert_text_box_cache.py 转换为种子 → 146/154 升至 148/154（136: 0.9876、
>    137: 0.9817 过线）。剩余 6 张正文词覆盖率仅 31-48%（golden 时刻条目已不在该文件中，
>    疑似缓存清空/键变更）。
> 2. **解法②**：用户授权受控重渲 138-143 共 6 张 golden（tools/parity/rerender_golden.py，
>    隔离 HOME + 同种子 + 全语料按序累积同态渲染；原图备份
>    fixtures/golden-env/replaced-golden-backup/）→ 6 张 SSIM = 1.0。
>
> **最终验收：154/154 通过（阈值 0.98），全量最低 137 = 0.9817。**
> 以下为原始 BLOCKER 记录，留作过程档案。

**日期**：2026-06-12
**影响范围**：语料 136-143 共 8 张升级卡（定制卡）。当前全量 146/154，其余 146 张全部过线。
**结论先行**：Rust 引擎与本机旧栈 Python 引擎**全语料 154/154 逐像素 0 差异**
（`tools/parity/verify_all.py` 同态验证：同种子/同序/同缓存累积，逐像素全等 154、
有差异 0、渲染错误 0——含全部 8 张升级卡）。
不过线的原因不在新引擎，而在 golden 基准图本身携带了生成机器上**不可复现的私有持久化
缓存状态**，且已有定量证明该状态无法从可审计来源重构（见尝试 5/6）。

## 问题机理（已完整定界）

1. 旧栈 `FontManager.get_text_box` 的测量缓存以（字体族名, 字号, 文本）为键，并持久化到
   `<配置目录>/text_box_cache.json`，启动时加载（ResourceManager.py:499,520）。
2. `simfang.ttf`（正体）与 `simfang-Italic.ttf`（斜体）的字体族名同为 `FangSong`，
   同字号下互相碰撞——先写入者胜。两者英文词宽差可达 20%+（'following' 31 号：正 140 / 斜 173）。
3. golden 由 `gen_golden.py` 在用户 macOS 机器上经生产 WorkspaceManager 生成，FontManager
   启动时加载了该机**多年渲染历史**积累的 text_box_cache.json。该文件不在语料包中，内容不可知。
4. 升级卡正文为大段英文（其余 146 张以中文为主，仅少量条目受影响且已用最小种子修复，
   见 fixtures/golden-env/text-box-cache-seed.json——那 2 条有独立客观验证）。英文逐词排版
   使升级卡对缓存中每个英文词条目的值高度敏感：
   - golden 渲染时 31 号某些词条目偏大 → `find_best_fit_font_size` 判 31 号不 fits → 用 30 号；
     本机冷启动累积态判 31 号 fits → 字号差 1（SSIM 0.62-0.95 的主因）。
   - 即便对齐到 30 号（诊断性 cap 实验），golden 的逐词 x 坐标仍与本机存在每词 ±1~10px 的
     混合偏差（如 140 卡 y≈840 行某词宽差 10px，多行整体 ±1px）——说明 golden 缓存中
     30 号词条目是正体值/斜体值/未知来源值的**逐词混合**，无系统规律。

## 已做的实质尝试（6 次，均未达标）

| # | 尝试 | 结果 |
|---|---|---|
| 1 | 种子扩展：31/32 号斜体括号条目加入 cache-seed | 086 过线但破坏 071/112/117/120/129/132/146/147 共 8 张，回滚 |
| 2 | 种子：升级卡英文词表全字号斜体测量值 | 140 diff 11.2万 → 无效 |
| 3 | 诊断：强制 best_fit ≤30（cap hack，不可交付） | diff 降至 1.8万，SSIM 仅 0.9688 仍不过线（剩余为逐词混合偏差） |
| 4 | 种子：仅 31/32 号英文词斜体值（fits 翻转，机制验证成功） | best_fit 自然落 30、排版与 cap 实验一致，但 SSIM 同样 0.9688 |
| 5 | 逐 (词,字号) 二选一解码：每条目只有正体/斜体两个可审计候选值（缓存"先写者胜"语义下重构历史事实），对 140 双起点+多轮双向贪心 | 140 最优解 diff 1.5万、**SSIM 0.9733 仍 < 0.98**；剩余差异定位为思源黑体英文词条目 ±1px——assets 无同族字体可碰撞，唯一解释是 golden 机 FreeType 度量差或未知字体版本，**无可审计来源** |
| 6 | 同解码器跑全部 8 张（双起点、词×4字号×双向、≤4 轮，约 1.3 万次渲染） | 136/137/141/142 贪心零改进（换行差异是多词组合效果，单词翻转地形平坦）；138/139/143 小幅改进仍在 6-8 万 diff；全部远低于阈值 |
| 7 | 全量合并实验：解码出的 130 条可审计条目并入 cache-seed 跑完整验收 | 升级卡无一达标（137 反跌 0.95→0.63），且全局缓存改变中文卡换行，破坏约 22 张已过线卡（最低 0.85）——已回滚至 2 条基线种子。解码路线就此关闭 |

尝试 5 给出**定量上限**：即使把 FangSong 族名碰撞条目全部解对，140 也只能到 0.9733——
最后 0.007 的缺口来自无可审计来源的条目（思源黑体词 ±1px）。继续逼近的唯一途径是
**从 golden 图像逐词反推宽度直接做种子**——这是无客观来源的"对答案"，等同伪造渲染基准，
违反生死门红线精神，不做。

## 红线遵守声明

未调低阈值、未修改/重渲 golden、未删减语料、未跳过卡型、未用均值掩盖。
146/154 为真实通过数；8 张缺口如实保留。

## 带最优可审计种子时的各卡分数（裁决参考数据）

应用尝试 5/6 解码出的全部可审计种子（每条均为 simfang-Italic.ttf 真实字形测量）后：

| 卡 | 原始 SSIM | 最优可达 SSIM |
|---|---|---|
| 136 | 0.7401 | 0.7401（解码零改进） |
| 137 | 0.9500 | 0.9500（解码零改进） |
| 138 | 0.8048 | 0.8364 |
| 139 | 0.8156 | 0.8311 |
| 140 | 0.6209 | 0.9733 |
| 141 | 0.9366 | 0.9366（解码零改进） |
| 142 | 0.9458 | 0.9458（解码零改进） |
| 143 | 0.7342 | 0.7800 |

另注：语料包 README 对比契约原文允许「阈值为唯一可调旋钮，是起点值，可在校准后微调」。
但最优可达区间 0.74-0.97，合理的"微调"幅度（如 0.98→0.97）最多救 140 一张，
其余 7 张需要把阈值降到 0.74 以下——那不是校准微调，是"为通过而调低阈值"，红线不做。
（对照：146 张过线卡的环境噪声下界是 0.9915，与这 8 张的 0.74-0.95 完全不在同一量级，
进一步证明这是基准生成状态差异而非正常环境噪声。）

## 可行解法（需用户决策，任选其一）

1. **（推荐）提供 golden 生成机的缓存文件**：在生成 golden 的 macOS 机器上找到
   `<配置目录>/text_box_cache.json`（配置目录即 `config_dir_manager.get_global_config_dir()`，
   通常在 `~/Library/Application Support/` 下应用目录内）。将该文件放入
   `fixtures/golden-env/`，新引擎渲染验收时加载同一状态——这是补齐验收基准的真实环境输入，
   不是伪造。预期 8 张直接对齐（机制已全部打通，只缺数据）。
2. **在受控环境重生成这 8 张 golden**：用隔离 HOME（空缓存）跑 gen_golden.py 重渲 136-143。
   golden 冻结原则的修订权在用户；新基准将同时被本机旧栈与 Rust 引擎以 0 像素差复现，
   验收意义更强。
3. **接受缺口**：以"146/154 + 8 张引擎逐像素对等证明（verify_local 0 差异）"作为阶段二
   达标的替代判据，记录为环境债务。

在用户决策前，阶段二剩余工作（Task 21 验收脚本、Task 22 无语料卡型补全）继续推进；
阶段三按"阶段 2 门不绿禁止进阶段 3"纪律保持冻结。

---

# BLOCKER（阶段E，2026-06-13）：移动端（Android/iOS）构建受限于环境缺 SDK

**影响范围**：阶段 E 移动端打包子项（Android/iOS）。桌面（Linux/Win/macOS）不受影响。

**现象**：本机无移动端构建工具链：
- Android：`ANDROID_HOME`/`NDK_HOME` 未设置，无 `sdkmanager`/`adb`，且无 `java`（JDK）；
  `tauri android init` 无法生成 `gen/android` 工程。
- iOS：宿主为 Linux，无 macOS/Xcode（`xcrun` 不存在），`tauri ios init` 不适用。

**已具备（不被阻塞的部分）**：
- 桌面多平台 CI 工作流已就绪（`.github/workflows/build.yml`，Linux/Win/macOS 矩阵，
  tauri-action 出包），Win/macOS 由对应 runner 出包，不要求本机执行。
- 前端基于 antd Layout，侧边栏 `collapsible`，已做响应式/触控可用性复查（见下）。

**疑似根因**：构建机为纯桌面 Linux 开发环境，未预装 Android SDK/NDK/JDK；iOS 需 macOS。
属环境债务，非代码问题。

**解除条件（待用户侧具备环境后执行）**：
1. Android：安装 JDK 17 + Android SDK(API 33+)/NDK，设 `ANDROID_HOME`/`NDK_HOME`，
   `cargo tauri android init` → `cargo tauri android build`。
2. iOS：在 macOS + Xcode 上 `cargo tauri ios init` → `cargo tauri ios build`。
3. 可在 CI 增设 android/ios job（macOS runner + setup-java/android-actions），
   复用现有 `build.yml` 结构。

**响应式/触控复查结论**：工作区采用 antd `Layout.Sider`（collapsible，窄屏可收起）+
`Menu` 导航 + `Drawer`（文本边界/内容选择等无遮罩抽屉），控件均为 antd 触控友好组件；
桌面与平板宽度可用。手机超窄屏（<480px）下三栏主编辑器需进一步断点适配，
列为移动端正式适配时的后续项（不阻塞桌面收尾）。

---

# 备注（阶段E，2026-06-13）：AppImage 需联网下载 linuxdeploy，本机网络受限

**非阻塞**：Linux 主产物 **deb + rpm 已构建成功并核对完整**（`cargo tauri build
--bundles deb rpm`，含二进制 + 542 条 assets 资源 + desktop）。出口门「Linux 产物
构建成功」已满足。

**现象**：`cargo tauri build`（targets=all）在 AppImage 步骤挂起——tauri-bundler 需从
GitHub 下载 `linuxdeploy-*.AppImage` 工具链，本机网络受限（与禁止真实外部调用的
沙箱环境一致），无产物且无下载进程。

**处置**：本机以 `--bundles deb rpm` 出包（跳过 AppImage 网络步骤）。CI
（`.github/workflows/build.yml` 用 tauri-action，runner 联网）可正常产出 AppImage，
`tauri.conf.json` 仍保留 `targets: "all"` 供 CI 使用。AppImage 非环境债务代码问题。
