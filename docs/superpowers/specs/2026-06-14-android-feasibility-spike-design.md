# Android 可行性 Spike：真机渲染一张卡 设计

> 一条**可丢弃的可行性 spike**，不是产品级 Android 适配。目标单一：把阿卡姆印牌姬装到 arm64 安卓真机上，**端到端渲染出一张卡图**，以此验证最大风险——渲染引擎的原生 C 库链能否在 Android 运行时工作。验证通过后再单独决定是否投入完整的文件模型 / 资源 / 发布改造。

## 1. 背景与动机

项目已完成四阶段桌面/移动端 Web UI 重构，前端已具备移动端响应式（阶段四）。用户希望打包到 Android 真机测试。探索后确认，Android 化的真正障碍**不在文件访问，而在渲染引擎的原生 C 库链**：

- `crates/arkham-render` 为与 Pillow golden 逐像素对齐，**动态链接** `libraqm`，而 raqm 依赖 **HarfBuzz + FriBidi + FreeType**；另有 `freetype-rs`（系统 FreeType）、`mozjpeg`（libjpeg-turbo）。
- `crates/arkham-render/build.rs` 仅有 macOS / Linux 两个分支，非 macOS 一律走 `build_linux()`，会去找 `/lib/x86_64-linux-gnu/libraqm.so.0` 与 `vendor/pillow-libs` 并 `canonicalize()`，**Android 构建会直接 panic**。
- 整个工作区是基于路径的 `std::fs`；`src-tauri/src/commands/misc.rs` 的 `select_directory` 用 dialog 插件 `into_path()`，Android 的 `content://` SAF URI 会令其失败。
- `assets/`（fonts 39、images 496、templates、cardback）经 `bundle.resources` 打包，`src-tauri/src/state.rs::resolve_assets_dir` 用 `resource_dir()` + `std::fs` 读，Android 上 APK assets 能否直读待实测。
- `src-tauri/gen` 仅有 `schemas`，**Tauri 原生移动端尚未初始化**。

在未验证「C 库链能否为 Android 交叉编译并运行」之前，设计完整的文件/资源/发布方案有空中楼阁风险。故先做 spike。

## 2. 目标与非目标

### 目标（spike 通过 = G4）
- 在 **arm64-v8a（aarch64-linux-android）** 真机上安装并启动应用。
- 点击一个入口 → **渲染出一张样例卡的 PNG 图并显示**。
- 端到端证明 **freetype / harfbuzz / fribidi / raqm** 原生 FFI 在 Android 运行时可用。

### 非目标（本 spike 明确不做）
- 文件夹选择 / SAF / 工作区文件读写（块二整块推迟）。
- 完整资源包（只 bundle 样例卡所需最小子集）。
- 导出 / PnP / TTS / 图床 / 双面卡 / 多卡 / 升级卡等其余命令在 Android 的可用性。
- x86_64、armv7 等其他 ABI；模拟器。
- 与 golden / 桌面的渲染逐像素一致（用户已接受 Android 不对齐）。
- 正式签名、上架、CI。

## 3. 设计原则（不可破）

1. **桌面零回归**：所有 Android 专属改动一律 `#[cfg(target_os = "android")]` / `#[cfg(not(...))]` 加分支或 `cfg` feature 隔离。Linux / macOS / Windows 构建逐字不变，**保持单一渲染引擎**。
2. **基建优先、应用代码最小改**：工作量集中在交叉编译与构建接线；Rust 业务代码尽量不动。C 库一旦编出来，现有渲染器原样跑。
3. **可丢弃**：在独立分支 `spike/android-feasibility` 上做；产物（vendored 静态库、gen/android、spike 入口）允许后续整体丢弃或演进。
4. **风险集中**：spike 的全部价值在于回答「四件套能否交叉编译 + 运行」。任何能把该风险提前暴露的检查点优先。
5. **预编译与链接分离**：原生库预编译走独立脚本并文档化；`build.rs` 只做 link-search + 静态链接声明，不在 build.rs 内编 C 库。

> 注：阶段四的「零渲染红线」（不改 `.rs`/`src-tauri/`/`crates/`）**不适用于本任务**。本 spike 必然修改 `src-tauri/`、`crates/arkham-render/build.rs`、`Cargo.toml`，新增 `src-tauri/gen/android`、`vendor/android-libs/`。

## 4. 架构总览

```
真机点击「渲染样例卡」
  → 前端调用 spike_render_sample()（仅 Android 入口）
  → Rust 命令：内嵌样例卡 JSON + 解包后的 assets 目录 → Pipeline::generate_card_image
      → arkham-render：raster.rs 经 raqm FFI（fribidi+harfbuzz+freetype）排版栅格化
      → image crate 编 PNG → base64 dataURL
  → 前端 <img> 显示
```

构建侧：

```
scripts/build-android-libs.sh（NDK 交叉编译，独立运行一次）
  → vendor/android-libs/arm64-v8a/{libfreetype.a, libfribidi.a, libharfbuzz.a, libraqm.a}
build.rs：新增 "android" => build_android() 分支
  → link-search vendor/android-libs/$ABI + rustc-link-lib=static=raqm/harfbuzz/fribidi/freetype
  → 强制 freetype-sys 链同一份 freetype（ABI 一致性）
tauri android build → cargo-ndk 编 cdylib → Gradle 打 APK
```

## 5. 组件与工作流

### 5.1 工具链与移动端初始化
- 安装并配置 Android SDK + NDK + JDK（`ANDROID_HOME` / `NDK_HOME`）。
- `rustup target add aarch64-linux-android`；`cargo install cargo-ndk`；`meson` / `ninja`（编 fribidi/harfbuzz/raqm）。
- `tauri android init` → 生成 `src-tauri/gen/android`（Gradle 工程）。`identifier` 已为 `com.arkham.workshop`，沿用；min SDK 设 24。
- **前置确认**：以上为全局/系统级安装，执行阶段需先与用户确认其机器是否已具备 Android Studio / NDK，避免污染环境。

### 5.2 文本四件套交叉编译（crux）
按依赖序用 NDK（API 24，aarch64-linux-android）**编为静态库**，产物 vendored 到 `vendor/android-libs/arm64-v8a/`：

1. **freetype** → `libfreetype.a`（首轮可不带 harfbuzz，规避 FT↔HB 循环依赖）。
2. **fribidi** → `libfribidi.a`（meson + NDK cross-file）。
3. **harfbuzz** → `libharfbuzz.a`（链上一步的 freetype）。
4. **raqm** → `libraqm.a`（链上面三者）。

**ABI 一致性（成败关键）**：`freetype-rs` 依赖的 `freetype-sys` 必须链**我们这份** freetype（同一 `FT_Face` 内存布局），不得回落到系统/pkg-config。手段：在 `build_android()` 内设置 `freetype-sys` 的链接环境（`FREETYPE2_NO_PKG_CONFIG` 等）并把 link-search 指向我们的 `vendor/android-libs/$ABI`，使 freetype-sys 与 raqm 链同一份 `libfreetype.a`。这正是 build.rs 现有 macOS 注释中提示的 FT_Face 跨库 ABI 问题，在 Android 上更需严格保证。

**静态链接**进 Rust cdylib（`libarkham_workshop_app.so`），避免 `jniLibs` 多 `.so` 的加载顺序与打包问题。`build.rs` 新增：

```rust
"android" => build_android(),   // 在现有 match target_os 中追加
```

`build_android()` 仅做：拼 `vendor/android-libs/$ABI` 路径 → `cargo:rustc-link-search=native=...` → `cargo:rustc-link-lib=static={raqm,harfbuzz,fribidi,freetype}`（顺序遵循依赖：raqm→harfbuzz→fribidi→freetype）→ 必要的 `libc++`/`libm` 链接参数。预编译逻辑全部在 `scripts/build-android-libs.sh`，不进 build.rs。

### 5.3 mozjpeg / libjpeg-turbo
- mozjpeg 仅用于 **JPEG 解码**（`jpeg.rs`，解美术图）；预览编码走 `image` crate 出 PNG，不经 mozjpeg。
- 首选**保留 mozjpeg**，让 `mozjpeg-sys` 经 cargo-ndk 的 cmake 工具链自构建（libjpeg-turbo 的 Android 支持成熟）。
- 退路：若 mozjpeg-sys 与 NDK 冲突，则在 `jpeg.rs` 用 `cfg(target_os="android")` 切到 `image` crate 的纯 Rust JPEG 解码，并从 Android 构建中 feature-gate 掉 mozjpeg。
- **样例卡选美术图为 PNG 者**，使运行时根本不触发 JPEG 解码，把 mozjpeg 移出 spike 的运行时关键路径。

### 5.4 Android 资源访问
渲染需读 `assets/{fonts,templates,images,cardback}`。Android 上资源在 APK 内，`std::fs` 直读不可靠。

- 方案：**首启把 bundle 资源解包到 `app_data_dir()/assets`**；`resolve_assets_dir` 在 `cfg(target_os="android")` 下返回该解包目录，其余平台保持现状。
- 资源体积：spike **只 bundle 样例卡用到的最小子集**（所需字体 + 该卡模板 + 引用到的少量图标/卡背），不打全部 496 张图。
- 待实测：`resource_dir() + std::fs` 在 Android 是否可直读。可直读则省去解包；否则走「资源 → app_data_dir」首启复制（在 `setup()` 内，复制后再建 Pipeline）。

### 5.5 Spike 渲染入口（绕开工作区）
- 取测试 corpus 中一张**美术图为 PNG**的样例卡 JSON，`include_str!` 内嵌（或作单文件资源 bundle）。
- 新增命令：

```rust
#[tauri::command]
fn spike_render_sample(state: State<'_, AppState>) -> Result<String, String>
```

  对解包后的 assets 建/取 `Pipeline`，渲染内嵌样例卡，返回 PNG dataURL。**完全不经 workspace / folder picker**。注册进 `invoke_handler`，可只在 `cfg(target_os="android")` 编译时注册。
- 前端：仅 Android 可见的「渲染样例卡」入口（复用 `useIsMobile` 或构建标志），点击调用命令并把返回的 dataURL 显示为 `<img>`。桌面不出现此入口、行为零变化。

### 5.6 错误处理与可观测
- **链接失败**在构建期暴露（spike 的主反馈来源）；脚本各步独立可重跑、有清晰报错。
- **运行期 FFI 失败**（`raqm_create` 等返回失败、字体加载失败、资源缺失）：命令以 `Err(String)` 中文信息原样回前端弹出。
- 同时输出到 Android `logcat`；提供 `adb logcat` 抓 Rust panic / 日志的指引，便于定位崩溃在四件套哪一步。

## 6. 验证阶梯（每级即检查点，失败即得到答案）

| 级 | 通过标准 |
|---|---|
| G0 | `tauri android init` 出 `gen/android`，Gradle 能推进到 Rust 编译步 |
| G1 | `scripts/build-android-libs.sh` 成功，产出 arm64 四件套静态库 |
| G2 | `tauri android build` 链通 cdylib，**产出 APK** |
| G3 | APK 装机、应用启动、移动端 UI 显示 |
| **G4** | 点「渲染样例卡」→ **卡图出现** ✅ 可行性证明 |

任一级失败即为 spike 的结论性产出（且定位到具体环节）。G2/G4 是两道真正的"赌注"：G2 验证编译期 + ABI 一致性，G4 验证运行期 FFI。

## 7. 风险与退路

| 风险 | 应对 / 退路 |
|---|---|
| 四件套交叉编译失败（meson NDK cross-file、循环依赖） | 逐库定位；freetype 首轮不带 HB；必要时降版本到已知可 Android 构建的 tag |
| freetype ABI 不一致致 raqm 运行时崩溃 | 强制 freetype-sys 链同一份 `libfreetype.a`；统一源码版本；logcat 定位 |
| `resource_dir()+std::fs` 在 Android 不可读 | 首启解包资源到 `app_data_dir()` |
| mozjpeg-sys 与 NDK 冲突 | `cfg` 切 image crate JPEG 解码、Android feature-gate 掉 mozjpeg |
| 四件套整体不可行 | spike 的明确否定结论；届时评估方案 Y（Android 专用纯 Rust 渲染路径） |

## 8. 交付物
- 分支 `spike/android-feasibility`。
- `scripts/build-android-libs.sh` + 文档化的预编译步骤。
- `vendor/android-libs/arm64-v8a/` 四件套静态库。
- `crates/arkham-render/build.rs` 的 `build_android()` 分支。
- Android 资源解包逻辑、`spike_render_sample` 命令、Android 专属前端入口。
- `src-tauri/gen/android`（Tauri 生成）。
- 一份记录 G0–G4 实测结果的结论（spike 的最终价值）。
