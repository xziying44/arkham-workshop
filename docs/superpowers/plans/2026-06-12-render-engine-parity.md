# 阶段一：Rust 渲染引擎对等 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 用 Rust（freetype-rs + image）复刻旧 Python/Pillow 渲染引擎，使 `render-parity-fixtures` 语料 154 张卡逐卡 SSIM ≥ 0.98。

**Architecture:** Cargo workspace 含 `arkham-render`（渲染库，算法照抄旧引擎、结构重组为 parser/layout/rich_text/raster/compose/card_types/card/resources 模块）与 `arkham-cli`（render/compare 命令行，无人值守验收入口）。先建 SSIM 对比器，再过字形/图像操作两道校准关卡，然后按卡型由简到难分批移植，每批 SSIM 过线才进下一批。

**Tech Stack:** Rust 2021（freetype-rs、image、serde_json、clap、anyhow、rayon）；Python venv（Pillow 12.1.1 + numpy + scikit-image）仅用于生成校准夹具。

---

## 全局纪律（每个执行者必读）

1. **算法照抄**：magic number、取整方式、坐标、绘制顺序一律照抄旧 Python 代码（`../arkham-homebrew/`，**全程只读**），禁止"顺手优化"。
2. **红线**：禁止调低 SSIM 阈值、改/重渲 golden、删减语料、跳过卡型、用均值掩盖单卡崩坏。想这么做时，停下写 `BLOCKER.md`。
3. **JSON 访问风格**：旧代码全用 `dict.get(key, default)`。Rust 侧统一用 `serde_json::Value` + 取值辅助函数（`get_str/get_i64/get_f64`，带默认值），**不要**定义强类型 schema 结构体——避免字段缺失/类型漂移引发与旧引擎不同的行为。
4. **提交**：中文 commit，动词开头；每过一道校准/一批卡型就提交并更新 `PROGRESS.md`（当前阶段、批次通过率、已知问题）。
5. 某道门连续 ≥3 次实质尝试不达标 → 停止，写 `BLOCKER.md`（卡 id / 当前 SSIM / 差异图路径 / 已试方案 / 疑似根因）。
6. 路径约定：本计划中 `OLD=/home/aidev/goalremake/arkham-homebrew`，`FIX=/home/aidev/goalremake/render-parity-fixtures`，新仓库根 `/home/aidev/goalremake/arkham-workshop`。

## 文件结构总览

```
arkham-workshop/
├── Cargo.toml                      # workspace
├── crates/
│   ├── arkham-render/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── json.rs             # serde_json 取值辅助（dict.get 风格）
│   │       ├── raster.rs           # FreeType 封装（对齐 Pillow 参数）
│   │       ├── compose.rs          # PIL 图像操作对等（resize/paste/rotate/crop）
│   │       ├── effects.rs          # enhanced_draw.py：glow/stroke 等特效
│   │       ├── parser.rs           # HtmlTextParser.py 移植
│   │       ├── layout.rs           # VirtualTextBox.py 移植
│   │       ├── rich_text.rs        # RichTextRenderer.py 移植
│   │       ├── resources.rs        # ResourceManager.py：FontManager/ImageManager
│   │       ├── card.rs             # Card.py：模板装配/属性图标/页脚
│   │       ├── pipeline.rs         # generate_card_image 入口语义 + V2 双面
│   │       └── card_types/         # create_card.py 派发表，每卡型一个文件
│   │           ├── mod.rs          # 派发函数（含密钥卡报错）
│   │           ├── reference.rs    # 冒险参考卡/规则小卡
│   │           ├── story.rs        # 故事卡/行动卡
│   │           ├── player.rs       # 技能/事件/支援（玩家卡通用路径）
│   │           ├── enemy.rs        # 敌人卡
│   │           ├── treachery.rs    # 诡计卡
│   │           ├── location.rs     # 地点卡
│   │           ├── scenario.rs     # 场景卡/密谋卡/大画/卡背
│   │           ├── investigator.rs # 调查员/调查员卡背/调查员小卡
│   │           └── misc.rs         # 升级卡/定制卡/特殊图片/大画玩家卡
│   └── arkham-cli/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs             # clap：render / compare 子命令
│           ├── render_cmd.rs
│           ├── compare_cmd.rs
│           └── ssim.rs             # skimage 兼容 SSIM + 差异高亮图
├── assets/                         # 从 OLD 复制：fonts/ images/ cardback/
├── tools/parity/                   # Python 夹具生成脚本 + venv（venv 不入库）
│   ├── gen_ssim_fixtures.py
│   ├── gen_glyph_fixtures.py
│   ├── gen_image_op_fixtures.py
│   ├── gen_parser_fixtures.py
│   └── gen_richtext_fixtures.py
├── fixtures/                       # 生成的夹具（入库，保证可复现）
├── PROGRESS.md
└── docs/superpowers/{specs,plans}/
```

---

## 里程碑 M0：工程骨架与资产

### Task 0：系统依赖（⚠️ 需用户确认后执行）

freetype-rs 编译需要系统 FreeType 开发头与 pkg-config（当前缺失）。

- [ ] **Step 1**：获得用户确认后执行：`sudo apt-get install -y pkg-config libfreetype6-dev cmake`
- [ ] **Step 2**：验证：`pkg-config --modversion freetype2` → 期望输出 `2.13.2`（或同主版本）

### Task 1：Cargo workspace 骨架

**Files:** Create: `Cargo.toml`、`crates/arkham-render/{Cargo.toml,src/lib.rs}`、`crates/arkham-cli/{Cargo.toml,src/main.rs}`、`.gitignore`、`PROGRESS.md`

- [ ] **Step 1**：写根 `Cargo.toml`：

```toml
[workspace]
members = ["crates/arkham-render", "crates/arkham-cli"]
resolver = "2"

[workspace.dependencies]
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
image = "0.25"
base64 = "0.22"
```

- [ ] **Step 2**：写 `crates/arkham-render/Cargo.toml`：

```toml
[package]
name = "arkham-render"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow.workspace = true
serde_json.workspace = true
image.workspace = true
base64.workspace = true
freetype-rs = "0.38"
```

`src/lib.rs` 先声明空模块（json/raster/compose/effects/parser/layout/rich_text/resources/card/pipeline/card_types），每个模块一个空文件。

- [ ] **Step 3**：写 `crates/arkham-cli/Cargo.toml`（依赖 arkham-render、clap = { version = "4", features = ["derive"] }、rayon = "1"、anyhow、serde_json、image）与 `src/main.rs` clap 骨架：

```rust
use clap::{Parser, Subcommand};

/// 阿卡姆制卡渲染引擎命令行：渲染语料 / SSIM 对比
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 渲染语料目录中的全部 .card 到输出目录
    Render { #[arg(long)] corpus: String, #[arg(long)] assets: String, #[arg(long)] out: String },
    /// 与 golden 逐卡 SSIM 对比，输出 report.json 与差异图
    Compare { #[arg(long)] golden: String, #[arg(long)] candidate: String,
              #[arg(long, default_value_t = 0.98)] threshold: f64,
              #[arg(long)] report: String, #[arg(long)] diff_dir: String },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Render { .. } => anyhow::bail!("render 尚未实现"),
        Cmd::Compare { .. } => anyhow::bail!("compare 尚未实现"),
    }
}
```

- [ ] **Step 4**：`.gitignore`：`target/`、`tools/parity/.venv/`、`candidate/`、`diffs/`、`report.json`
- [ ] **Step 5**：`cargo build` → 期望编译通过（freetype-rs 此时被链接，验证 Task 0 生效）
- [ ] **Step 6**：建 `PROGRESS.md`（模板：当前里程碑 / 各批次通过率表 / 已知问题）；提交：`git add -A && git commit -m "搭建 Cargo workspace 骨架与 CLI 入口"`

### Task 2：资产复制与 Python 夹具环境

- [ ] **Step 1**：复制资产（只读来源，原样复制不得改动）：
  `cp -r $OLD/fonts $OLD/images $OLD/cardback assets/` 下分别为 `assets/fonts` `assets/images` `assets/cardback`
- [ ] **Step 2**：核验数量一致：`diff <(ls $OLD/fonts) <(ls assets/fonts)` 等三组 → 期望无差异
- [ ] **Step 3**：建 venv：`python3 -m venv tools/parity/.venv && tools/parity/.venv/bin/pip install pillow==12.1.1 numpy scikit-image`（golden 生成环境同款 Pillow）
- [ ] **Step 4**：验证：`tools/parity/.venv/bin/python -c "import PIL;print(PIL.__version__)"` → `12.1.1`
- [ ] **Step 5**：提交：`git add -A && git commit -m "复制旧引擎字体与模板资产，搭建夹具生成环境"`（注意 images 体积大属正常；若仓库策略不允许可改 git-lfs，默认直接入库）

---

## 里程碑 M1：SSIM 对比器（生死门工具，先于一切渲染代码）

### Task 3：skimage 兼容 SSIM（TDD）

**Files:** Create: `crates/arkham-cli/src/ssim.rs`、`tools/parity/gen_ssim_fixtures.py`、`fixtures/ssim/cases.json`

- [ ] **Step 1**：写夹具脚本 `tools/parity/gen_ssim_fixtures.py`：

```python
# -*- coding: utf-8 -*-
"""用 skimage 生成 SSIM 参考值夹具：若干确定性灰度图对 + 期望 SSIM。"""
import json, numpy as np
from skimage.metrics import structural_similarity

rng = np.random.RandomState(42)
cases = []
def add(name, a, b):
    s = structural_similarity(a, b, win_size=7, data_range=255.0,
                              gaussian_weights=False)
    cases.append({"name": name, "w": a.shape[1], "h": a.shape[0],
                  "a": a.flatten().tolist(), "b": b.flatten().tolist(),
                  "ssim": float(s)})

a = rng.randint(0, 256, (24, 32)).astype(np.float64)
add("identical", a, a.copy())
add("noise", a, np.clip(a + rng.normal(0, 12, a.shape), 0, 255))
add("shift", a, np.roll(a, 1, axis=1).astype(np.float64))
g = np.tile(np.linspace(0, 255, 32), (24, 1))
add("gradient_vs_noise", g, rng.randint(0, 256, (24, 32)).astype(np.float64))

json.dump(cases, open("fixtures/ssim/cases.json", "w"))
print(f"已生成 {len(cases)} 组 SSIM 夹具")
```

运行：`mkdir -p fixtures/ssim && tools/parity/.venv/bin/python tools/parity/gen_ssim_fixtures.py`

- [ ] **Step 2**：写失败测试（`crates/arkham-cli/src/ssim.rs` 末尾 `#[cfg(test)]`）：逐 case 断言 `(ssim_gray(...) - expected).abs() < 1e-9`。`cargo test -p arkham-cli` → 期望 FAIL（函数未实现）
- [ ] **Step 3**：实现 `ssim_gray`，**严格复刻 skimage `structural_similarity` 默认路径**（uniform filter，win=7，K1=0.01，K2=0.03，样本协方差修正，边缘裁剪 pad=(win-1)/2 后取均值）：

```rust
/// 与 skimage.metrics.structural_similarity 默认参数完全兼容的灰度 SSIM。
/// a、b 为行优先灰度像素（0..255 浮点），尺寸 w×h。
pub fn ssim_gray(a: &[f64], b: &[f64], w: usize, h: usize) -> f64 {
    const WIN: usize = 7;
    let (k1, k2, l) = (0.01f64, 0.03f64, 255.0f64);
    let (c1, c2) = ((k1 * l) * (k1 * l), (k2 * l) * (k2 * l));
    let np = (WIN * WIN) as f64;
    let cov_norm = np / (np - 1.0); // 样本协方差修正，skimage 同款
    // uniform_filter：对每个 7×7 完整窗口求均值（输出尺寸 (w-6)×(h-6)）
    let filt = |img: &[f64], f: &dyn Fn(usize, usize) -> f64| -> Vec<f64> {
        let (ow, oh) = (w - WIN + 1, h - WIN + 1);
        let mut out = vec![0.0; ow * oh];
        for oy in 0..oh {
            for ox in 0..ow {
                let mut s = 0.0;
                for dy in 0..WIN { for dx in 0..WIN { s += f(ox + dx, oy + dy); } }
                out[oy * ow + ox] = s / np;
            }
        }
        let _ = img; out
    };
    let at = |x: usize, y: usize| a[y * w + x];
    let bt = |x: usize, y: usize| b[y * w + x];
    let ux = filt(a, &|x, y| at(x, y));
    let uy = filt(b, &|x, y| bt(x, y));
    let uxx = filt(a, &|x, y| at(x, y) * at(x, y));
    let uyy = filt(b, &|x, y| bt(x, y) * bt(x, y));
    let uxy = filt(a, &|x, y| at(x, y) * bt(x, y));
    let n = ux.len();
    let mut total = 0.0;
    for i in 0..n {
        let vx = cov_norm * (uxx[i] - ux[i] * ux[i]);
        let vy = cov_norm * (uyy[i] - uy[i] * uy[i]);
        let vxy = cov_norm * (uxy[i] - ux[i] * uy[i]);
        let s = ((2.0 * ux[i] * uy[i] + c1) * (2.0 * vxy + c2))
              / ((ux[i] * ux[i] + uy[i] * uy[i] + c1) * (vx + vy + c2));
        total += s;
    }
    total / n as f64
}
```

注意：skimage 的 `uniform_filter` 输出与输入同尺寸（边缘 reflect 填充），随后 `crop(S, pad)` 只取内部。上面实现直接只算完整窗口，**数值上等价于 skimage 裁剪后的内部区域**——夹具测试就是验证这一点；若有出入，改为先 reflect 填充再逐点滤波后裁剪（与 skimage 逐步对齐），以夹具为准。

- [ ] **Step 4**：`cargo test -p arkham-cli` → 期望 PASS（4 个 case 全过）
- [ ] **Step 5**：提交：`git commit -m "实现 skimage 兼容 SSIM 并以夹具对齐"`

### Task 4：compare 子命令与自检

**Files:** Create: `crates/arkham-cli/src/compare_cmd.rs`；Modify: `main.rs`

- [ ] **Step 1**：实现 compare：
  - 枚举 golden 目录 `*.png`；同名文件必须在 candidate 中存在，缺失记为失败（`ssim=0, reason="缺失"`）；
  - 灰度化：RGB→gray 用权重 `0.2125/0.7154/0.0721`（skimage rgb2gray 同款）；RGBA 先在白底合成；尺寸不一致直接判失败（`reason="尺寸不符"`）；
  - 逐卡写入 `report.json`：`{"threshold":0.98,"total":N,"passed":n,"failed":[{"id","ssim","reason?"}...],"cards":{"000":0.9931,...}}`；
  - 对失败卡输出差异高亮图到 `--diff-dir`：像素绝对差 >15 处标红叠加在 candidate 上；
  - 退出码：全过 0，否则 1。
- [ ] **Step 2**：自检 1（恒等）：`cargo run -p arkham-cli -- compare --golden $FIX/golden --candidate $FIX/golden --threshold 0.98 --report /tmp/self.json --diff-dir /tmp/diffs` → 期望 154/154 全过、每张 SSIM=1.0、退出码 0
- [ ] **Step 3**：自检 2（扰动敏感性）：用 venv Pillow 把任一 golden 高斯模糊后放进临时 candidate 目录，compare → 期望该卡 SSIM < 1.0 且明显下降（确认对比器不是恒真）
- [ ] **Step 4**：提交：`git commit -m "实现 compare 子命令并通过 golden 自检"`；更新 PROGRESS.md（M1 完成）

---

## 里程碑 M2：关卡 0——字形校准（换行一致性的根基）

### Task 5：字形夹具生成

**Files:** Create: `tools/parity/gen_glyph_fixtures.py`、`fixtures/glyphs/`

- [ ] **Step 1**：写脚本：

```python
# -*- coding: utf-8 -*-
"""用 Pillow 12.1.1 生成字形校准夹具：度量值 + 单行渲染图。
覆盖 assets/fonts 全部字体 × 字号 × 样本文本（中/英/数字/标点/图标字符/混排）。"""
import json, os
from PIL import Image, ImageDraw, ImageFont

FONTS_DIR = "assets/fonts"
OUT = "fixtures/glyphs"
SIZES = [16, 20, 24, 28, 32, 40]
TEXTS = {
    "zh": "调查员发现了线索，混乱中保持冷静。",
    "en": "The quick brown fox jumps over 13 lazy dogs!",
    "num": "0123456789 +1 -2 X",
    "punct": "“引号”（括号）【强制】—…：；",
    "mix": "对Agility敏捷+2进行检定(3)",
}
os.makedirs(OUT, exist_ok=True)
manifest = []
for fn in sorted(os.listdir(FONTS_DIR)):
    if not fn.lower().endswith((".ttf", ".otf")):
        continue
    for size in SIZES:
        try:
            font = ImageFont.truetype(os.path.join(FONTS_DIR, fn), size)
        except Exception as e:
            print(f"跳过 {fn}@{size}: {e}"); continue
        for key, text in TEXTS.items():
            entry = {"font": fn, "size": size, "case": key, "text": text,
                     "getlength": font.getlength(text),
                     "getbbox": list(font.getbbox(text)),
                     "ascent_descent": list(font.getmetrics()),
                     "per_char_length": [font.getlength(c) for c in text]}
            img = Image.new("RGBA", (int(font.getlength(text)) + 40, size * 3), (0, 0, 0, 0))
            ImageDraw.Draw(img).text((10, 10), text, font=font, fill=(0, 0, 0, 255))
            png = f"{fn}__{size}__{key}.png"
            img.save(os.path.join(OUT, png))
            entry["png"] = png
            manifest.append(entry)
json.dump(manifest, open(os.path.join(OUT, "manifest.json"), "w"), ensure_ascii=False)
print(f"已生成 {len(manifest)} 条字形夹具")
```

- [ ] **Step 2**：运行并提交夹具：`git commit -m "生成 Pillow 字形校准夹具"`

### Task 6：raster 模块与参数搜索

**Files:** Create: `crates/arkham-render/src/raster.rs`、`crates/arkham-render/tests/glyph_calibration.rs`

- [ ] **Step 1**：实现 `raster.rs` 最小 API：

```rust
/// FreeType 字形栅格化，参数对齐 Pillow（_imagingft.c 行为）。
pub struct Raster { /* freetype Library + Face 缓存 */ }
pub struct LineRender { pub bitmap: image::GrayAlphaImage, pub origin: (i32, i32) }

impl Raster {
    pub fn new(font_path: &str, size: u32) -> anyhow::Result<Self>;
    /// 对应 Pillow font.getlength（26.6 定点累加后 /64）
    pub fn getlength(&self, text: &str) -> f64;
    /// 对应 Pillow font.getbbox
    pub fn getbbox(&self, text: &str) -> (i64, i64, i64, i64);
    /// 对应 Pillow font.getmetrics() = (ascent, descent)
    pub fn metrics(&self) -> (i32, i32);
    /// 渲染单行（黑色、抗锯齿 alpha），对应 draw.text 锚点 "la"
    pub fn render_line(&self, text: &str) -> LineRender;
}
```

- [ ] **Step 2**：写校准搜索测试 `glyph_calibration.rs`：候选参数矩阵 = 尺寸设置 {`FT_Set_Pixel_Sizes(0,size)`, `FT_Set_Char_Size(size*64,0,72,72)`} × load_flags {`DEFAULT`, `NO_HINTING`, `TARGET_LIGHT`} × kerning {开, 关}。对全部夹具：
  - **硬门（度量）**：`getlength`/`per_char_length`/`getbbox`/`ascent_descent` 与夹具**完全相等**（浮点容差 1e-6）；
  - **软门（位图）**：渲染图 alpha 通道与夹具 PNG 比，平均绝对差 ≤ 1.0 且 ≥99% 像素差 ≤ 8（吸收 FreeType 小版本 AA 差异）。
  测试找出**恰好一组**全过的参数组合并打印；找不到 → 测试失败并打印每组合的失败统计。
- [ ] **Step 3**：跑测试，把胜出参数固化为 `raster.rs` 常量 + 注释（中文，注明校准日期与夹具版本），校准测试改为只测固化参数。`cargo test -p arkham-render --test glyph_calibration` → PASS
  - 若位图软门过不了且度量全对：换行一致性已保证，记录到 PROGRESS.md 继续（SSIM 容忍）；若**度量**对不齐 → 按全局纪律第 5 条写 BLOCKER.md（备选方案：vendored 编译 Pillow 同版本 FreeType）。
- [ ] **Step 4**：提交：`git commit -m "完成字形校准，固化 FreeType 参数"`；更新 PROGRESS.md

---

## 里程碑 M3：关卡 1——图像操作校准

### Task 7：compose 模块

**Files:** Create: `tools/parity/gen_image_op_fixtures.py`、`fixtures/image_ops/`、`crates/arkham-render/src/compose.rs`

- [ ] **Step 1**：夹具脚本（venv 运行）：种子化随机 RGBA 图与渐变图，生成以下操作的输入/输出对（PNG）：
  - `resize`：LANCZOS 放大/缩小各 3 组（含非整比例，如 (123,77)→(739,463)）；
  - `paste`：带 alpha 蒙版粘贴（`img.paste(fg, (x,y), fg)`）2 组；
  - `alpha_composite` 1 组；`rotate(expand=True)` 90/180/任意角各 1 组；`crop` 1 组；
  - `convert("L")` 灰度 1 组。
  脚本结构同 Task 5（manifest.json + PNG 对），完整列出操作参数。
- [ ] **Step 2**：TDD 实现 `compose.rs`：每个操作一个函数（`resize_lanczos/paste_masked/alpha_composite/rotate_expand/crop/to_gray`），测试断言输出与夹具**逐像素相等**；
  - LANCZOS 优先用 `image::imageops::resize(Lanczos3)`，若与 Pillow 不一致则**移植 Pillow `Resample.c` 的可分离两趟卷积**（support=3.0，按目标像素中心映射源坐标，核归一化，水平后垂直），以逐像素相等为准；
  - paste/alpha_composite 按 Pillow 整数 alpha 混合公式照抄（注意 Pillow 用的取整方式）。
- [ ] **Step 3**：`cargo test -p arkham-render compose` → PASS；提交：`git commit -m "完成图像操作校准（resize/paste/rotate/crop）"`

---

## 里程碑 M4：富文本管线移植

### Task 8：parser（HtmlTextParser.py，546 行）

**Files:** Create: `tools/parity/gen_parser_fixtures.py`、`fixtures/parser/cases.json`、`crates/arkham-render/src/parser.rs`

- [ ] **Step 1**：夹具脚本：`sys.path.insert(0, OLD)` 后 `from rich_text_render.HtmlTextParser import RichTextParser`；输入集 = 全部 154 张语料卡的 `body`/`flavor` 字段（去重）+ 手工补充标签嵌套/未闭合标签/纯英文/纯数字边界用例；对每条输入 dump `parse(text, lang)` 结果为 `[{tag,type,attributes,content}]` JSON（`type` 用枚举名字符串）。zh 与 en 两种 lang 都跑。
- [ ] **Step 2**：移植 `parser.rs`：`ParsedItem{tag,ttype,attributes,content}`、`TextType` 枚举、`RichTextParser::parse(&str, lang)`。照抄 `classify_character/is_english_character/simple_split_text/split_text_by_type/find_matching_close_tag/parse` 的控制流（源：`$OLD/rich_text_render/HtmlTextParser.py:38-446`）。
- [ ] **Step 3**：对照测试：逐 case 断言 Rust 输出序列与夹具完全一致。`cargo test -p arkham-render parser` → PASS
- [ ] **Step 4**：提交：`git commit -m "移植富文本解析器并通过 154 卡语料对照"`

### Task 9：layout（VirtualTextBox.py，1075 行）

**Files:** Create: `crates/arkham-render/src/layout.rs`

- [ ] **Step 1**：移植数据对象：`TextObject/ImageObject/FlexObject/RenderItem`（源：`$OLD/rich_text_render/VirtualTextBox.py:10-69`），颜色解析 `_convert_color` 照抄。
- [ ] **Step 2**：移植 `VirtualTextBox`：构造参数、`add_*` 流程、`_move_to_next_line/_align_current_line/_update_line_bounds/set_line_padding/set_hanging_indent` 等全部方法（源文件逐方法对照，保持调用顺序与取整一致；所有度量调用走 Task 6 的 `Raster`）。
- [ ] **Step 3**：单元测试：固定字体/字号构造 VTB，投喂混排文本对象序列，断言生成 RenderItem 的 (x,y,行号) 序列稳定（基准值先用旧引擎在 venv 中跑同样序列得到——写一次性脚本 `tools/parity/gen_layout_probe.py`，方法同 Task 8 的 sys.path 导入，dump RenderItem 坐标 JSON 到 `fixtures/layout/`，Rust 测试对照）。覆盖：换行触发、行高更新、居中/右对齐、悬挂缩进、行内图标。
- [ ] **Step 4**：`cargo test -p arkham-render layout` → PASS；提交：`git commit -m "移植虚拟文本框与换行布局"`

### Task 10：rich_text（RichTextRenderer.py，1583 行）

**Files:** Create: `tools/parity/gen_richtext_fixtures.py`、`fixtures/richtext/`、`crates/arkham-render/src/rich_text.rs`、`crates/arkham-render/src/effects.rs`

- [ ] **Step 1**：先移植 `effects.rs`（`$OLD/enhanced_draw.py`，587 行：glow/stroke 等，Card 页脚与正文特效依赖它），数值照抄。
- [ ] **Step 2**：夹具脚本：用旧引擎 RichTextRenderer 在固定尺寸透明画布上渲染若干 body 文本（从语料抽 10 段长短不一的，含图标标签/加粗/斜体/风味文本分隔），dump PNG + 输入参数 JSON。
- [ ] **Step 3**：移植 `rich_text.rs`（编排 parser→layout→raster→compose），对照测试：渲染同输入，与夹具 PNG 做 SSIM ≥ 0.99（文本框级别比整卡严，留 AA 余量）。
- [ ] **Step 4**：`cargo test -p arkham-render rich_text` → PASS；提交：`git commit -m "移植富文本渲染编排与特效"`

---

## 里程碑 M5：资源、卡牌装配与入口管线

### Task 11：resources（ResourceManager.py，1062 行）

**Files:** Create: `crates/arkham-render/src/resources.rs`、`src/json.rs`

- [ ] **Step 1**：实现 `json.rs` 取值辅助（`get_str(v,key,default)/get_i64/get_f64/get_bool`，语义=Python `dict.get`）。单测覆盖缺失/类型不符回退。
- [ ] **Step 2**：移植 `FontManager`：解析 `assets/fonts/language_config.json` 与 `filename_translation_mapping.json`，实现 `set_lang/get_lang_font/get_font`（名称→文件解析、字号缓存）。源：`$OLD/ResourceManager.py:479-800`。
- [ ] **Step 3**：移植 `ImageManager`：`get_image/get_image_by_src` 名称解析与缺省图行为（`_create_default_image` 灰色块照抄）。源：`$OLD/ResourceManager.py:191-478`。
- [ ] **Step 4**：单测：抽查 10 个旧代码中实际使用的字体名/图片名能解析到文件；`cargo test -p arkham-render resources` → PASS；提交：`git commit -m "移植字体与图片资源管理"`

### Task 12：card（Card.py，1778 行）

**Files:** Create: `crates/arkham-render/src/card.rs`

- [ ] **Step 1**：移植 `Card` 构造与通用绘制原语：`paste_image`（stretch/contain 等 resize_mode 照抄）、`draw_centered_text/draw_left_text/draw_text`、`_paste_by_center`、`paste_with_multiply_blend`、`invert_rgba_image`。源：`$OLD/Card.py:76-810`。
- [ ] **Step 2**：移植卡牌元件方法：`set_card_level/set_card_cost/add_slots/set_health_and_horror/set_number_value/set_basic_weakness_icon/set_subclass_icon/set_location_icon/set_encounter_icon/add_submit_icon`（坐标表/字号表逐项照抄，源：`Card.py:811-1492`）。
- [ ] **Step 3**：移植 `set_footer_information`（含调查员 big-art glow+stroke 特效路径，源：`Card.py:1493-末尾`）。
- [ ] **Step 4**：编译通过 + 元件级单测（如 set_card_cost 在空白画布上的输出与旧引擎 dump 的元件夹具对照——一次性脚本 `gen_card_widget_fixtures.py`，抽 5 个代表元件）；提交：`git commit -m "移植卡牌装配层（模板/元件/页脚）"`

### Task 13：入口管线 + render 子命令

**Files:** Create: `crates/arkham-render/src/pipeline.rs`、`crates/arkham-render/src/card_types/mod.rs`、`crates/arkham-cli/src/render_cmd.rs`

- [ ] **Step 1**：`pipeline.rs` 复刻 `generate_card_image(silence=False)` 全流程（设计文档 §2.2 七步，源：`$OLD/bin/workspace_manager.py:1456-1630`）+ `generate_double_sided_card_image`（:1631-1700）。语料对比运行时不配置遭遇组目录（与 golden 一致）。`picture_base64` data-URL 解码进 `image::DynamicImage`。
- [ ] **Step 2**：`card_types/mod.rs` 派发函数：按 `$OLD/create_card.py:2247-2330` 的 if/elif 顺序照抄映射；未实现卡型与未知类型返回中文错误 `anyhow::bail!("卡牌类型错误")`。
- [ ] **Step 3**：`render_cmd.rs`：遍历 `--corpus` 下 `*.card`（文件名前三位为 id），rayon 并行渲染，成功存 `<out>/<id>.png`（V2 另存 `<id>_back.png`），失败如实打印并继续；结束打印 `成功 n/154`。
- [ ] **Step 4**：冒烟：此时无卡型实现，`render` 应输出 `成功 0/154` 且每张报"卡牌类型错误/尚未实现"——确认管线不崩溃。提交：`git commit -m "实现渲染入口管线与语料渲染命令"`

---

## 里程碑 M6：卡型分批对等（核心循环）

**每批统一节奏**（以下任务只列差异项）：
1. 移植该批卡型版式函数（源函数在 `$OLD/create_card.py`，用 `grep -n "def create_" $OLD/create_card.py` 定位；版式坐标/字号/模板名照抄）；
2. `cargo run -p arkham-cli --release -- render --corpus $FIX/corpus --assets assets --out candidate/`；
3. 用 manifest 过滤本批 id 子集做 compare（写一个 `tools/parity/subset.py` 按 type 从 `$FIX/manifest.json` 选 id，拷贝对应 golden 到临时目录）；
4. 修复直到本批逐卡 SSIM ≥ 0.98（看 diffs/ 高亮图定位：文本错位查 layout/字号，整体色差查模板/合成，元件错位查坐标表）；
5. `git commit -m "通过批次N：<卡型>（m/m 张 SSIM 达标）"` + 更新 PROGRESS.md。

### Task 14：批次 1——冒险参考卡（9 张）+ 规则小卡（同路径，无语料）
最简纯文本版式，端到端打通管线。Create: `card_types/reference.rs`

### Task 15：批次 2——故事卡（9 张）+ 行动卡（同文件，无语料）
Create: `card_types/story.rs`

### Task 16：批次 3——玩家卡通用路径：技能 9 + 事件 12 + 支援 16（37 张）
Create: `card_types/player.rs`。涉及职阶模板、等级、费用、槽位、生命/恐惧、投入图标（`add_submit_icon`）、弱点分支。本批最考验 Card 元件层。

### Task 17：批次 4——敌人 11 + 诡计 12 + 地点 19（42 张）
Create: `card_types/enemy.rs`、`treachery.rs`、`location.rs`。敌人攻防生命三数值、地点连接图标（`set_location_icon`）。

### Task 18：批次 5——场景 12 + 密谋 11 + 大画 6+3（32 张，横版）
Create: `card_types/scenario.rs`。横版 1049×739、`draw_scenario_card` 富文本场景项（`Card.py:505-760`）、镜像变体、卡背版式。

### Task 19：批次 6——调查员 10 + 调查员卡背 7（17 张，横版）
Create: `card_types/investigator.rs`。四属性、big-art 页脚特效、卡背牌库构筑文本。

### Task 20：批次 7——定制卡 8 张 + 收尾
确认定制卡在旧派发表的实际归属（grep `定制卡` 在 `$OLD/create_card.py` 与 `card_cdapter.py` 的处理，照抄），实现并过线。

---

## 里程碑 M7：全量验收与收尾

### Task 21：全量生死门

- [ ] **Step 1**：全量渲染 + 对比：

```bash
cargo run -p arkham-cli --release -- render --corpus $FIX/corpus --assets assets --out candidate/
cargo run -p arkham-cli --release -- compare --golden $FIX/golden --candidate candidate/ \
  --threshold 0.98 --report report.json --diff-dir diffs/
```

期望：`passed=154, failed=[]`，退出码 0。**未达标则回到对应卡型修复；连续 3 次实质尝试无进展 → BLOCKER.md。**
- [ ] **Step 2**：把全量验收封装为 `tools/check_parity.sh`（goal 无人值守只跑这一个脚本 + 看退出码）；
- [ ] **Step 3**：提交：`git commit -m "通过渲染对等生死门：154/154 逐卡 SSIM ≥ 0.98"`；PROGRESS.md 标记阶段一完成。

### Task 22：无语料卡型补全（不设 SSIM 门）

- [ ] **Step 1**：补全派发表剩余卡型：升级卡、大画-技能/事件/支援、特殊图片、调查员小卡、场景卡背/密谋卡背、四种卡背短路。忠实移植；
- [ ] **Step 2**：人工抽查：每型用旧引擎（venv + `$OLD`）渲一张样例卡与新引擎对比 SSIM ≥ 0.98（一次性脚本，不入冻结语料）；
- [ ] **Step 3**：提交：`git commit -m "补全无语料卡型的版式移植"`。

---

## 自查记录（写计划时已核对）

- 语料 154 张均为 V1 单面（golden 恰 154 个 PNG、无 `_back`），compare 对 `_back` 的支持为前瞻保留；
- 覆盖的 15 种类型与 manifest 一致；行动卡/规则小卡/升级卡等无语料类型放 Task 22；
- 度量"完全相等"只作为字形校准硬门；整卡判定一律以 SSIM ≥ 0.98 为准，两者不混用；
- 旧仓库只读；所有夹具生成脚本可重跑（venv 固定 Pillow 12.1.1）。
