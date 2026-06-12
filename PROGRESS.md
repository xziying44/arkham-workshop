# 阶段一进度：Rust 渲染引擎对等

**生死门**：render-parity-fixtures 语料 154 张逐卡 SSIM ≥ 0.98。
**验收命令**：`tools/check_parity.sh`（Task 21 提供），退出码 0 = 通过。

## 当前状态

- 当前里程碑：M5 卡牌装配（Card 文本方法与卡型装配）
- 全量通过率：0 / 154（渲染管线尚未打通，对比器已就绪）

## 里程碑

| 里程碑 | 状态 |
|---|---|
| M0 工程骨架与资产 | ✅ 完成（系统依赖安装待用户，见备注） |
| M1 SSIM 对比器 | ✅ 完成（恒等自检 154/154=1.0，扰动自检 0.71 判负） |
| M2 关卡0 字形校准 | ✅ 完成（1020/1020 度量全等 + 渲染逐像素一致；raqm FFI + vendor 同源库 + locale 对齐） |
| M3 关卡1 图像操作校准 | ✅ 完成（compose 11 组 + effects 12 组夹具逐像素一致） |
| M4 富文本管线 | ✅ 完成（parser 1762 条 + layout 21 组 + effects 12 组 + rich_text 18 组夹具逐像素一致） |
| M5 资源/卡牌装配/入口 | 部分完成：resources 已移植（字形度量接口待 raster）；card 纯图像装配已过 14 组夹具；文本方法与管线待 FreeType |
| M6 卡型分批对等 | 未开始 |
| M7 全量验收 | 未开始 |

## 卡型批次通过率

| 批次 | 卡型 | 张数 | 通过 |
|---|---|---|---|
| 1 | 冒险参考卡 | 9 | 0 |
| 2 | 故事卡 | 9 | 0 |
| 3 | 技能/事件/支援 | 37 | 0 |
| 4 | 敌人/诡计/地点 | 42 | 0 |
| 5 | 场景/密谋/大画 | 32 | 0 |
| 6 | 调查员/调查员卡背 | 17 | 0 |
| 7 | 定制卡 | 8 | 0 |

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
