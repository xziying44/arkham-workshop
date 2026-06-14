# Android 可行性 Spike 实现计划

> **For agentic workers:** REQUIRED SUB-SKILL: 用 superpowers:executing-plans 逐任务实现（本仓库沿用 inline 执行 + 检查点，不用 worktree、不用 subagent）。步骤用 `- [ ]` 勾选跟踪。

**Goal:** 把阿卡姆印牌姬装到 arm64 安卓真机，端到端渲染出一张样例卡，验证原生 C 库链（freetype/harfbuzz/fribidi/raqm，外加 mozjpeg）能否在 Android 交叉编译并运行。

**Architecture:** 独立 `spike/android-feasibility` 分支。工作量集中在「用 NDK 把四件套交叉编译成静态库 + build.rs 接线 + 资源解包 + 一个绕开工作区的渲染入口」。所有 Android 专属改动 `#[cfg(target_os = "android")]` 隔离，桌面/Linux 构建零回归、保持单一引擎。

**Tech Stack:** Tauri 2.11 + cargo-ndk + Android NDK；meson/ninja 交叉编译 freetype/fribidi/harfbuzz/raqm（静态库，pkg-config 串联）；mozjpeg-sys 自构建或 cfg 退路；React 前端加一个 Android 专属入口。

---

## 关键约定（执行前必读）

- **分支**：在 `master` 上 `git checkout -b spike/android-feasibility`，本地提交，**不 push**（除非用户明确要求）。
- **红线豁免**：本任务**允许**改 `src-tauri/`、`crates/arkham-render/build.rs`、`Cargo.toml`，新增 `gen/android`、`vendor/android-libs/`。阶段四「零渲染红线」不适用。
- **桌面零回归底线**：每个改动点用 `cfg(target_os="android")` / `cfg(not(...))` 隔离；每完成一阶段，跑一次桌面 `cargo build -p arkham-workshop-app`（host target）确认未破坏桌面构建。
- **⚠️ 全局安装确认**：凡标注 **⚠️执行前确认** 的步骤涉及系统级/全局安装（NDK、brew、cargo install、rustup target），**必须先向用户口头确认再执行**（CLAUDE.md 规范）。
- **路径变量**：以下用到的环境变量在 Task 1 导出，后续步骤假定其已在当前 shell 生效：
  - `SDK=$HOME/Library/Android/sdk`
  - `NDK`（NDK 根，Task 1 安装后确定，形如 `$SDK/ndk/<版本>`）
  - `TOOLCHAIN=$NDK/toolchains/llvm/prebuilt/darwin-x86_64`（Apple Silicon 上 NDK 仍是 darwin-x86_64 目录名）
  - `PREFIX=$HOME/project/arkham/arkham-workshop/vendor/android-build/arm64-v8a`（交叉编译安装前缀，最终静态库 vendored 到此）
  - `CORPUS=/Users/xziying/project/arkham/卡牌勘误工程/render-parity-fixtures/corpus`
- **工作目录**：除非特别说明，命令在 `/Users/xziying/project/arkham/arkham-workshop` 下执行。

---

## 文件结构（本计划新建/修改）

**新建：**
- `scripts/android/cross-aarch64.ini` — meson 交叉编译配置文件（NDK clang 工具链）。
- `scripts/android/build-android-libs.sh` — 按序交叉编译 freetype/fribidi/harfbuzz/raqm 的脚本。
- `vendor/android-build/arm64-v8a/` — 交叉编译产物（静态库 `.a` + `lib/pkgconfig/*.pc` + 头文件）。
- `src-tauri/spike/sample-card.json` — 内嵌的样例卡（从 corpus 拷一张）。
- `app/src/features/spike/AndroidSpike.tsx` — Android 专属「渲染样例卡」入口组件。

**修改：**
- `crates/arkham-render/build.rs` — `match target_os` 追加 `"android" => build_android()` 分支。
- `src-tauri/src/state.rs` — `resolve_assets_dir` 加 Android 解包分支。
- `src-tauri/src/commands/misc.rs` 或新增 `src-tauri/src/commands/spike.rs` — `spike_render_sample` 命令。
- `src-tauri/src/lib.rs` — 注册新命令（Android 专属）；`setup` 内首启解包资源。
- `src-tauri/Cargo.toml` / `crates/arkham-render/Cargo.toml` — 必要时给 mozjpeg 加 Android cfg 退路。
- `app/src/features/workspace-shell/MobileWorkspace.tsx` 或 `App.tsx` — 挂载 Android 入口（仅 Android 可见）。

---

## 阶段一：工具链准备（→ 为 G1/G2 铺路）

### Task 1: 安装并定位 NDK，导出环境变量

**Files:** 无（环境配置）

- [ ] **Step 1: ⚠️执行前确认 —— 安装 NDK + CMake**

向用户确认后，让用户在 Android Studio 里安装，或用命令行。GUI 路径（推荐，用户已有 Android Studio）：
`Android Studio → Settings → Languages & Frameworks → Android SDK → SDK Tools → 勾 "NDK (Side by side)" 与 "CMake" → Apply`。

命令行替代（若选此路，同样 ⚠️执行前确认；需先有 cmdline-tools）：
```bash
# 若 sdkmanager 缺失，先装 cmdline-tools（brew）
brew install --cask android-commandlinetools
sdkmanager "ndk;27.1.12297006" "cmake;3.22.1"
```

- [ ] **Step 2: 定位 NDK 并导出变量**

```bash
ls "$HOME/Library/Android/sdk/ndk"
```
Expected: 列出一个版本号目录（如 `27.1.12297006`）。

导出（把 `<版本>` 换成上一步实际版本）：
```bash
export SDK="$HOME/Library/Android/sdk"
export NDK="$SDK/ndk/<版本>"
export TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/darwin-x86_64"
export PREFIX="$HOME/project/arkham/arkham-workshop/vendor/android-build/arm64-v8a"
export CORPUS="/Users/xziying/project/arkham/卡牌勘误工程/render-parity-fixtures/corpus"
```

- [ ] **Step 3: 验证 NDK clang 存在**

```bash
ls "$TOOLCHAIN/bin/aarch64-linux-android24-clang" "$TOOLCHAIN/bin/llvm-ar"
```
Expected: 两个文件都存在。失败说明 NDK 路径或版本目录名不对，回到 Step 2 核对。

### Task 2: 安装 meson / ninja

**Files:** 无

- [ ] **Step 1: ⚠️执行前确认 —— brew 装 meson + ninja**

```bash
brew install meson ninja
```

- [ ] **Step 2: 验证**

```bash
meson --version && ninja --version
```
Expected: 分别打印版本号（meson ≥ 1.0、ninja ≥ 1.10）。

### Task 3: 添加 Rust Android target

**Files:** 无

- [ ] **Step 1: ⚠️执行前确认 —— 加 target**

```bash
rustup target add aarch64-linux-android
```

- [ ] **Step 2: 验证**

```bash
rustup target list --installed | grep android
```
Expected: 输出 `aarch64-linux-android`。

### Task 4: 安装 cargo-ndk

**Files:** 无

- [ ] **Step 1: ⚠️执行前确认 —— 装 cargo-ndk**

```bash
cargo install cargo-ndk
```

- [ ] **Step 2: 验证**

```bash
cargo ndk --version
```
Expected: 打印 cargo-ndk 版本。

### Task 5: 新建分支

**Files:** 无

- [ ] **Step 1: 从 master 切分支**

```bash
git checkout master && git checkout -b spike/android-feasibility
git branch --show-current
```
Expected: `spike/android-feasibility`。

---

## 阶段二：Tauri Android 初始化（→ G0）

### Task 6: tauri android init

**Files:**
- Create: `src-tauri/gen/android/`（由命令生成）

- [ ] **Step 1: 初始化移动端工程**

```bash
cd /Users/xziying/project/arkham/arkham-workshop
ANDROID_HOME="$SDK" NDK_HOME="$NDK" app/node_modules/.bin/tauri android init
```
Expected: 生成 `src-tauri/gen/android`（Gradle 工程），无报错。

- [ ] **Step 2: 验证 gen/android 生成**

```bash
ls src-tauri/gen/android/app/build.gradle.kts
```
Expected: 文件存在。

- [ ] **Step 3: G0 检查点 —— 跑到 Rust 编译步（预期在原生库处失败）**

```bash
ANDROID_HOME="$SDK" NDK_HOME="$NDK" app/node_modules/.bin/tauri android build --target aarch64 --apk 2>&1 | tail -40
```
Expected: **能进入 cargo 编译**，并在 `arkham-render` 链接 raqm 处失败（build.rs 走了 `_ => build_linux()` 找不到 `libraqm.so.0`，或链接缺符号）。**这正是 G0 通过的标志**：Gradle/cargo 链路打通，卡在预期的原生库环节。记录报错。

- [ ] **Step 4: 提交 gen/android 脚手架**

```bash
git add -A && git commit -m "新增 Android 移动端工程脚手架（tauri android init）"
```

---

## 阶段三：交叉编译四件套静态库（→ G1）

### Task 7: 编写 meson 交叉编译配置

**Files:**
- Create: `scripts/android/cross-aarch64.ini`

- [ ] **Step 1: 写 meson cross-file**

创建 `scripts/android/cross-aarch64.ini`（`<TOOLCHAIN>` 在脚本里用 envvar 注入；此处先写占位，Task 8 的脚本会用 `sed` 实参化，或直接在脚本内生成。本步先放静态模板）：

```ini
[binaries]
c = 'aarch64-linux-android24-clang'
cpp = 'aarch64-linux-android24-clang++'
ar = 'llvm-ar'
strip = 'llvm-strip'
pkg-config = 'pkg-config'

[host_machine]
system = 'android'
cpu_family = 'aarch64'
cpu = 'aarch64'
endian = 'little'
```

- [ ] **Step 2: 提交**

```bash
git add scripts/android/cross-aarch64.ini && git commit -m "新增 Android aarch64 meson 交叉编译配置"
```

### Task 8: 编写交叉编译脚本（freetype → fribidi → harfbuzz → raqm）

**Files:**
- Create: `scripts/android/build-android-libs.sh`

- [ ] **Step 1: 写脚本**

创建 `scripts/android/build-android-libs.sh`。脚本：把 NDK 工具链加进 PATH（使 cross-file 里的 `aarch64-linux-android24-clang` 可解析）、设置共享 PREFIX 与 pkg-config 串联、按依赖序 meson 构建四个静态库到同一 PREFIX。源码经各项目官方发布 tar 拉取，版本对齐 golden 已知值以降低行为差异：freetype 2.14.1、fribidi 1.0.16、harfbuzz 12.3.0、raqm 0.10.3。

```bash
#!/usr/bin/env bash
# 交叉编译 freetype/fribidi/harfbuzz/raqm 为 aarch64-linux-android 静态库。
# 依赖：NDK、meson、ninja、curl。需先 export NDK / TOOLCHAIN / PREFIX（见计划 Task 1）。
set -euo pipefail

: "${NDK:?需先 export NDK}"
: "${TOOLCHAIN:?需先 export TOOLCHAIN}"
: "${PREFIX:?需先 export PREFIX}"

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
CROSS="$SCRIPT_DIR/cross-aarch64.ini"
WORK="$SCRIPT_DIR/.work"
mkdir -p "$WORK" "$PREFIX"

# NDK clang/llvm-ar 等进 PATH，供 meson cross-file 解析
export PATH="$TOOLCHAIN/bin:$PATH"
# pkg-config 串联：后构建的库经此找到先构建的库（交叉）
export PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"
export PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig"
export PKG_CONFIG_SYSROOT_DIR="/"
export PKG_CONFIG_ALLOW_CROSS=1

fetch() {  # fetch <url> <dir>
  local url="$1" dir="$2"
  if [ ! -d "$WORK/$dir" ]; then
    echo ">>> 下载 $dir"
    curl -fsSL "$url" -o "$WORK/$dir.tar.xz"
    mkdir -p "$WORK/$dir"
    tar -xf "$WORK/$dir.tar.xz" -C "$WORK/$dir" --strip-components=1
  fi
}

build() {  # build <dir> <extra meson args...>
  local dir="$1"; shift
  echo ">>> 构建 $dir"
  rm -rf "$WORK/$dir/build-android"
  meson setup "$WORK/$dir/build-android" "$WORK/$dir" \
    --cross-file "$CROSS" --prefix "$PREFIX" \
    --default-library static --buildtype release "$@"
  ninja -C "$WORK/$dir/build-android"
  ninja -C "$WORK/$dir/build-android" install
}

# 1) freetype（首轮不带 harfbuzz，规避 FT↔HB 循环依赖；关掉外部压缩依赖）
fetch "https://download.savannah.gnu.org/releases/freetype/freetype-2.14.1.tar.xz" freetype
build freetype -Dharfbuzz=disabled -Dpng=disabled -Dbrotli=disabled -Dbzip2=disabled -Dzlib=disabled

# 2) fribidi（独立）
fetch "https://github.com/fribidi/fribidi/releases/download/v1.0.16/fribidi-1.0.16.tar.xz" fribidi
build fribidi -Ddocs=false -Dbin=false -Dtests=false

# 3) harfbuzz（链上面的 freetype）
fetch "https://github.com/harfbuzz/harfbuzz/releases/download/12.3.0/harfbuzz-12.3.0.tar.xz" harfbuzz
build harfbuzz -Dfreetype=enabled -Dglib=disabled -Dgobject=disabled -Dcairo=disabled -Dicu=disabled -Dtests=disabled -Ddocs=disabled -Dutilities=disabled

# 4) raqm（链 freetype+harfbuzz+fribidi）
fetch "https://github.com/HOST-Oman/libraqm/releases/download/v0.10.3/raqm-0.10.3.tar.xz" raqm
build raqm -Ddocs=false

echo ">>> 完成。产物："
ls -1 "$PREFIX/lib/"*.a
```

- [ ] **Step 2: 赋可执行权限并提交脚本**

```bash
chmod +x scripts/android/build-android-libs.sh
git add scripts/android/build-android-libs.sh && git commit -m "新增四件套 Android 交叉编译脚本"
```

### Task 9: 跑交叉编译 → G1

**Files:**
- Create: `vendor/android-build/arm64-v8a/lib/*.a`（脚本产物）

- [ ] **Step 1: 执行脚本**

```bash
cd /Users/xziying/project/arkham/arkham-workshop
scripts/android/build-android-libs.sh 2>&1 | tee /tmp/android-libs-build.log | tail -30
```
Expected: 逐库构建，末尾打印 4 个 `.a`。**失败排查**：按 freetype→fribidi→harfbuzz→raqm 顺序定位首个出错库；常见问题是 meson option 名随版本变化（如 `-Dzlib=disabled` 若报「未知选项值」，改 `-Dzlib=internal`；harfbuzz 选项名以 `meson configure` 输出为准）。逐项调整 Step 对应的 meson 参数后重跑。

- [ ] **Step 2: G1 检查点 —— 四个静态库齐全**

```bash
ls -1 "$PREFIX/lib/"{libfreetype.a,libfribidi.a,libharfbuzz.a,libraqm.a} && \
ls "$PREFIX/lib/pkgconfig/"{freetype2.pc,fribidi.pc,harfbuzz.pc,raqm.pc}
```
Expected: 4 个 `.a` + 4 个 `.pc` 都在。**G1 通过 = 四件套能为 Android 交叉编译**（spike 的第一道赌注过关）。

- [ ] **Step 3: 确认产物为 aarch64**

```bash
file "$PREFIX/lib/libraqm.a" && "$TOOLCHAIN/bin/llvm-nm" "$PREFIX/lib/libraqm.a" 2>/dev/null | grep -i raqm_create | head -1
```
Expected: 归档含 aarch64 目标文件；能看到 `raqm_create` 符号（T 或 t）。

- [ ] **Step 4: 提交 vendored 静态库**

```bash
git add -f vendor/android-build/arm64-v8a/lib/*.a vendor/android-build/arm64-v8a/lib/pkgconfig/*.pc vendor/android-build/arm64-v8a/include
git commit -m "新增交叉编译产出的四件套 Android arm64 静态库"
```
> 注：`.work/` 源码与 build 目录不提交，加进 `scripts/android/.gitignore`（下一步）。

- [ ] **Step 5: 忽略中间产物**

创建 `scripts/android/.gitignore`，内容：
```
.work/
```
```bash
git add scripts/android/.gitignore && git commit -m "忽略 Android 交叉编译中间产物"
```

---

## 阶段四：build.rs 接线 + 链接成 APK（→ G2）

### Task 10: build.rs 加 Android 分支

**Files:**
- Modify: `crates/arkham-render/build.rs:16-22`（`match` 与新增函数）

- [ ] **Step 1: 改 match 分支**

把 `crates/arkham-render/build.rs` 的：
```rust
    match target_os.as_str() {
        "macos" => build_macos(),
        _ => build_linux(),
    }
```
改为：
```rust
    match target_os.as_str() {
        "macos" => build_macos(),
        "android" => build_android(),
        _ => build_linux(),
    }
```

- [ ] **Step 2: 新增 build_android 函数**

在 `build_macos` 函数前（或文件末尾）追加。函数从 `ARKHAM_ANDROID_LIBS` 环境变量取 vendored 库目录（由 APK 构建命令注入，见 Task 12），静态链接四件套（顺序遵循依赖：raqm→harfbuzz→fribidi→freetype）+ C++/m：

```rust
/// Android：静态链接 vendor 交叉编译的四件套。
/// 库目录由 ARKHAM_ANDROID_LIBS 注入（缺省回退仓库内 vendor 路径）。
fn build_android() {
    let libs = std::env::var("ARKHAM_ANDROID_LIBS").unwrap_or_else(|_| {
        let m = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        format!("{m}/../../vendor/android-build/arm64-v8a/lib")
    });
    println!("cargo:rustc-link-search=native={libs}");
    // 依赖序：被依赖者在后
    for lib in ["raqm", "harfbuzz", "fribidi", "freetype"] {
        println!("cargo:rustc-link-lib=static={lib}");
    }
    // NDK C++ 运行时与数学库（harfbuzz 为 C++）
    println!("cargo:rustc-link-lib=c++_shared");
    println!("cargo:rustc-link-lib=m");
    println!("cargo:rerun-if-changed=build.rs");
}
```

- [ ] **Step 3: 桌面零回归验证**

```bash
cargo build -p arkham-workshop-app 2>&1 | tail -5
```
Expected: 桌面（host）构建成功——`build_android` 仅在 target_os=android 时走，未影响桌面分支。

- [ ] **Step 4: 提交**

```bash
git add crates/arkham-render/build.rs && git commit -m "build.rs 新增 Android 静态链接四件套分支"
```

### Task 11: freetype-sys 链同一份 freetype（ABI 一致性）

**Files:** 无代码改动（通过环境变量驱动 freetype-sys 的 pkg-config 探测）

- [ ] **Step 1: 确认机制**

`freetype-sys 0.20.1` 用 `pkg-config` 探测 `freetype2`。让其链我们这份：APK 构建时设 `PKG_CONFIG_PATH=$PREFIX/lib/pkgconfig`、`PKG_CONFIG_ALLOW_CROSS=1`、`PKG_CONFIG_ALL_STATIC=1`（强制静态 + 私有依赖）。这样 freetype-sys 与 `build_android` 链接的 raqm 共用 `$PREFIX/lib/libfreetype.a`，FT_Face ABI 一致。本步无文件改动，机制在 Task 12 的命令里落实。

- [ ] **Step 2: 记录到脚本注释（防遗忘）**

在 `scripts/android/build-android-libs.sh` 末尾追加注释块说明「APK 构建需带的 pkg-config 环境变量」，并提交：
```bash
git add scripts/android/build-android-libs.sh && git commit -m "补 Android APK 构建 pkg-config 环境说明"
```

### Task 12: mozjpeg Android 处理 + 构建 APK → G2

**Files:**
- Modify（仅在 Step 3 退路触发时）: `crates/arkham-render/Cargo.toml`、`crates/arkham-render/src/jpeg.rs`

- [ ] **Step 1: 首选——带全套环境构建 APK（让 mozjpeg-sys 自构建）**

```bash
cd /Users/xziying/project/arkham/arkham-workshop
ANDROID_HOME="$SDK" NDK_HOME="$NDK" \
ARKHAM_ANDROID_LIBS="$PREFIX/lib" \
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" \
PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_ALL_STATIC=1 \
app/node_modules/.bin/tauri android build --target aarch64 --apk 2>&1 | tee /tmp/apk-build.log | tail -40
```
Expected（理想）：链接通过，产出 APK。

- [ ] **Step 2: 若 freetype/raqm 链接报缺符号或 ABI 错**

按 `/tmp/apk-build.log` 定位：
- 缺 `FT_*` 符号 → freetype-sys 没链我们的库：确认 `PKG_CONFIG_PATH` 生效（`PKG_CONFIG_ALL_STATIC=1` 已设），必要时显式 `export FREETYPE_NO_PKG_CONFIG=` 取消、或在命令前加 `PKG_CONFIG_LIBDIR="$PREFIX/lib/pkgconfig"`。
- 缺 `hb_*`/`fribidi_*` → 链接顺序：`build_android` 已按依赖序，确认 raqm 在 harfbuzz 之前（被依赖者在后）。
- 缺 `__cxa_*`/`std::` → C++ 运行时：确认 `c++_shared` 已链，且 APK 打包了 `libc++_shared.so`（cargo-ndk 默认会带；否则 `cargo ndk` 加 `--bindgen`/手动拷贝）。

- [ ] **Step 3: 若 mozjpeg-sys 交叉编译失败（退路：Android 切纯 Rust JPEG 解码）**

`crates/arkham-render/Cargo.toml` 把 mozjpeg 改为非 Android 平台依赖：
```toml
[target.'cfg(not(target_os = "android"))'.dependencies]
mozjpeg = "0.10.13"
```
`crates/arkham-render/src/jpeg.rs` 顶部 JPEG 解码加 cfg 分支：Android 用 `image` crate 解码（`image::load_from_memory(data)`），其余平台维持 mozjpeg。保持函数签名与返回 `PilImage` 不变。改完重跑 Step 1。

- [ ] **Step 4: G2 检查点 —— 产出 APK**

```bash
find src-tauri/gen/android -name '*.apk' | head
```
Expected: 找到 APK 文件。**G2 通过 = 编译期 + ABI 一致性过关**（spike 第二道赌注）。

- [ ] **Step 5: 提交（含退路改动如有）**

```bash
git add -A && git commit -m "构建出 Android arm64 APK（mozjpeg 按需处理）"
```

---

## 阶段五：资源 + 样例卡 + 渲染入口 → 装机渲染（→ G3/G4）

### Task 13: 内嵌样例卡

**Files:**
- Create: `src-tauri/spike/sample-card.json`

- [ ] **Step 1: 从 corpus 拷一张文本较多的卡**

选一张带正文文本、能充分驱动 raqm 的卡（剧本卡/事件卡均可）：
```bash
mkdir -p src-tauri/spike
cp "$CORPUS/000__剧本卡__01_基础游戏__01104_a.card" src-tauri/spike/sample-card.json
python3 -c "import json;d=json.load(open('src-tauri/spike/sample-card.json'));print('type=',d.get('type'),'version=',d.get('version'),'has_pic=', bool(d.get('picture_base64')))"
```
Expected: 打印 type/version，`has_pic=True`。卡自包含（美术图内嵌 `picture_base64`），无需外部图片。

- [ ] **Step 2: 提交**

```bash
git add src-tauri/spike/sample-card.json && git commit -m "新增 spike 内嵌样例卡"
```

### Task 14: Android 资源解包

**Files:**
- Modify: `src-tauri/src/state.rs:50-60`（`resolve_assets_dir`）
- Modify: `src-tauri/src/lib.rs:9-14`（`setup` 内首启解包）

- [ ] **Step 1: 确认 bundle.resources 覆盖渲染所需**

`tauri.conf.json` 已 `"../assets": "assets"`，整个 assets 随 APK 打包。spike 先整包带（fonts 必需；images 缺失走灰占位不崩）。无需改 conf。

- [ ] **Step 2: resolve_assets_dir 加 Android 分支**

`src-tauri/src/state.rs` 的 `resolve_assets_dir` 改为：Android 下返回 `app_data_dir()/assets`（由 setup 解包填充），其余平台维持现状。

```rust
/// 解析资产目录：Android 用首启解包目录；桌面打包后用资源目录，开发回退仓库 assets/
pub fn resolve_assets_dir(handle: &tauri::AppHandle) -> PathBuf {
    use tauri::Manager;
    #[cfg(target_os = "android")]
    {
        if let Ok(data) = handle.path().app_data_dir() {
            return data.join("assets");
        }
    }
    if let Ok(dir) = handle.path().resource_dir() {
        let packed = dir.join("assets");
        if packed.join("fonts").is_dir() {
            return packed;
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets")
}
```

- [ ] **Step 3: setup 内首启解包（Android）**

`src-tauri/src/lib.rs` 的 `setup` 在 `resolve_assets_dir` 前，Android 下把资源目录的 `assets` 递归复制到 `app_data_dir()/assets`（仅当目标不存在）。新增辅助函数 `extract_assets_android`，用 `tauri::Manager::path().resource_dir()` 读源、`std::fs` 写目标；若 `resource_dir()+std::fs` 在 Android 不可读，改用 Tauri 资源 API（`app.asset_resolver()`）逐文件读出再写。先按 std::fs 实现：

```rust
#[cfg(target_os = "android")]
fn extract_assets_android(app: &tauri::AppHandle) -> std::io::Result<()> {
    use tauri::Manager;
    let dst = app.path().app_data_dir().unwrap().join("assets");
    if dst.join("fonts").is_dir() {
        return Ok(()); // 已解包
    }
    let src = app.path().resource_dir().unwrap().join("assets");
    copy_dir_all(&src, &dst)
}

#[cfg(target_os = "android")]
fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let to = dst.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir_all(&entry.path(), &to)?;
        } else {
            std::fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}
```
并在 `setup` 内：
```rust
.setup(|app| {
    use tauri::Manager;
    #[cfg(target_os = "android")]
    if let Err(e) = extract_assets_android(app.handle()) {
        eprintln!("Android 资源解包失败: {e}");
    }
    let assets = state::resolve_assets_dir(app.handle());
    app.manage(state::AppState::new(assets));
    Ok(())
})
```

- [ ] **Step 4: 桌面零回归验证**

```bash
cargo build -p arkham-workshop-app 2>&1 | tail -5
```
Expected: 桌面构建成功（Android 块全在 cfg 下）。

- [ ] **Step 5: 提交**

```bash
git add src-tauri/src/state.rs src-tauri/src/lib.rs && git commit -m "Android 首启解包资源并指向 app 数据目录"
```

### Task 15: spike_render_sample 命令

**Files:**
- Create: `src-tauri/src/commands/spike.rs`
- Modify: `src-tauri/src/commands/mod.rs`
- Modify: `src-tauri/src/lib.rs`（注册）

- [ ] **Step 1: 写命令**

创建 `src-tauri/src/commands/spike.rs`，渲染内嵌样例卡为 PNG dataURL（复用 `card.rs` 的编码思路）：

```rust
//! Spike：渲染内嵌样例卡，绕开工作区，验证 Android 原生渲染管线。
use crate::state::AppState;
use base64::Engine;
use tauri::State;

/// 内嵌样例卡 JSON（构建期打包）
const SAMPLE_CARD: &str = include_str!("../../spike/sample-card.json");

#[tauri::command]
pub fn spike_render_sample(state: State<'_, AppState>) -> Result<String, String> {
    let json: serde_json::Value =
        serde_json::from_str(SAMPLE_CARD).map_err(|e| format!("样例卡解析失败: {e}"))?;
    let mut inner = state.inner.lock().unwrap();
    let card = inner
        .pipeline
        .generate_card_image(&json)
        .map_err(|e| format!("渲染失败: {e}"))?;
    let mut buf = std::io::Cursor::new(Vec::new());
    card.image
        .pixels
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("PNG 编码失败: {e}"))?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(buf.into_inner())
    ))
}
```

- [ ] **Step 2: 注册模块与命令**

`src-tauri/src/commands/mod.rs` 加 `pub mod spike;`。`src-tauri/src/lib.rs` 的 `invoke_handler` 列表追加 `commands::spike::spike_render_sample,`。

- [ ] **Step 3: 桌面零回归验证（命令在桌面也可编译/调用）**

```bash
cargo build -p arkham-workshop-app 2>&1 | tail -5
```
Expected: 构建成功。

- [ ] **Step 4: 提交**

```bash
git add src-tauri/src/commands/spike.rs src-tauri/src/commands/mod.rs src-tauri/src/lib.rs && git commit -m "新增 spike_render_sample 命令（绕开工作区渲染样例卡）"
```

### Task 16: Android 前端入口

**Files:**
- Create: `app/src/features/spike/AndroidSpike.tsx`
- Modify: `app/src/App.tsx`（仅 Android 挂载）

- [ ] **Step 1: 写入口组件**

创建 `app/src/features/spike/AndroidSpike.tsx`：一个按钮，点了调 `spike_render_sample`，把返回 dataURL 显示为图；出错弹中文消息。

```tsx
// Spike：Android 渲染验证入口——点按钮渲染内嵌样例卡并显示
import { useState } from 'react'
import { Button, Flex, App as AntApp } from 'antd'
import { invoke } from '@tauri-apps/api/core'

export default function AndroidSpike() {
  const { message } = AntApp.useApp()
  const [src, setSrc] = useState<string | null>(null)
  const [loading, setLoading] = useState(false)

  const handleRender = async () => {
    setLoading(true)
    try {
      const dataUrl = await invoke<string>('spike_render_sample')
      setSrc(dataUrl)
    } catch (e) {
      message.error(String(e))
    } finally {
      setLoading(false)
    }
  }

  return (
    <Flex vertical align="center" gap={12} style={{ padding: 16, overflow: 'auto', height: '100%' }}>
      <Button type="primary" loading={loading} onClick={handleRender}>
        渲染样例卡
      </Button>
      {src && <img src={src} alt="sample" style={{ maxWidth: '100%' }} />}
    </Flex>
  )
}
```

- [ ] **Step 2: 仅 Android 挂载**

在 `app/src/App.tsx` 入口处，用平台判定（`@tauri-apps/api/os` 的 `platform()` 或构建期注入）在 Android 时直接渲染 `<AndroidSpike/>`，其余平台维持现有应用。最小侵入实现：

```tsx
import { platform } from '@tauri-apps/plugin-os'
```
若未装 `@tauri-apps/plugin-os`，改用 UA 判定（spike 够用）：在 App 顶部加
```tsx
const isAndroid = /android/i.test(navigator.userAgent)
```
并在 return 前：`if (isAndroid) return <AndroidSpike />`。

- [ ] **Step 3: 前端构建验证**

```bash
pnpm --dir app build 2>&1 | tail -5
```
Expected: 构建成功。

- [ ] **Step 4: 提交**

```bash
git add app/src/features/spike/AndroidSpike.tsx app/src/App.tsx && git commit -m "新增 Android spike 渲染入口（仅 Android 可见）"
```

### Task 17: 装机 → G3，渲染 → G4

**Files:** 无

- [ ] **Step 1: 连真机并确认识别**

用户用 USB 连手机、开 USB 调试。
```bash
"$SDK/platform-tools/adb" devices
```
Expected: 列出设备（非 `unauthorized`；手机上点「允许 USB 调试」）。

- [ ] **Step 2: 构建并安装运行（dev）**

```bash
cd /Users/xziying/project/arkham/arkham-workshop
ANDROID_HOME="$SDK" NDK_HOME="$NDK" \
ARKHAM_ANDROID_LIBS="$PREFIX/lib" \
PKG_CONFIG_PATH="$PREFIX/lib/pkgconfig" PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_ALL_STATIC=1 \
app/node_modules/.bin/tauri android dev --target aarch64 2>&1 | tail -40
```
Expected: 编译 → 装到真机 → 应用启动。

- [ ] **Step 3: G3 检查点 —— 应用启动、UI 显示**

手机上看到「渲染样例卡」按钮即 G3 通过。若白屏/崩溃，抓日志：
```bash
"$SDK/platform-tools/adb" logcat -s RustStdoutStderr:* *:E | tail -60
```

- [ ] **Step 4: G4 检查点 —— 点按钮渲染出卡**

手机上点「渲染样例卡」。Expected：**显示出一张卡图** = G4 通过 = **可行性证明达成**。
- 若按钮报错（红色 message）：错误来自 `spike_render_sample` 的 `Err`，按文案定位（样例卡解析 / 渲染失败 / 字体加载）。
- 若崩溃：`adb logcat` 看是否 raqm/freetype FFI 段错误（运行期 FFI 风险点）。

- [ ] **Step 5: 记录 spike 结论**

把 G0–G4 实测结果（哪过哪卡、关键报错、最终是否渲染成功）追加到 spec 文档末尾或新建 `docs/superpowers/specs/2026-06-14-android-feasibility-spike-RESULT.md`，并提交。这份结论是 spike 的最终交付物。
```bash
git add -A && git commit -m "记录 Android spike G0-G4 实测结论"
```

---

## 自检（写计划后回头对照 spec）

**1. Spec 覆盖：**
- 块一（四件套交叉编译）→ 阶段三 Task 7-9 ✓
- ABI 一致性（freetype 统一）→ Task 11 ✓
- mozjpeg 处理 → Task 12 Step 3 ✓
- 块三（资源解包）→ Task 14 ✓
- 绕开工作区的渲染入口 → Task 13/15/16 ✓
- 工具链准备 + 全局安装确认 → 阶段一 Task 1-4（均标 ⚠️）✓
- G0–G4 验证阶梯 → Task 6/9/12/17 ✓
- 桌面零回归 → 每阶段 `cargo build -p arkham-workshop-app` 检查 ✓
- 分支 spike/android-feasibility、不 push → 关键约定 + Task 5 ✓

**2. 占位扫描：** 各 Step 均含实际命令/代码。meson option 名标注「随版本以 `meson configure` 为准」属真实 spike 不确定项，已配排查指引，非占位。

**3. 类型/命名一致性：** `spike_render_sample`、`ARKHAM_ANDROID_LIBS`、`PREFIX`、`build_android`、`resolve_assets_dir`、`extract_assets_android` 全计划统一。命令注册名与前端 `invoke('spike_render_sample')` 一致 ✓。

**4. 已知 spike 不确定项（非计划缺陷，是验证目标本身）：**
- meson 各库 option 名随版本微调（Task 9 Step 1 已给排查法）。
- `resource_dir()+std::fs` 在 Android 是否可读（Task 14 Step 3 已备 asset_resolver 退路）。
- mozjpeg-sys 能否交叉编译（Task 12 已备 cfg 退路）。
- freetype-sys 是否听话链我们的库（Task 12 Step 2 已给排查法）。
