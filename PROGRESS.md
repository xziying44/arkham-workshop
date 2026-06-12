# 阶段一进度：Rust 渲染引擎对等

**生死门**：render-parity-fixtures 语料 154 张逐卡 SSIM ≥ 0.98。
**验收命令**：`tools/check_parity.sh`（Task 21 提供），退出码 0 = 通过。

## 当前状态

- 当前里程碑：M2 字形校准（被系统 FreeType 库阻塞），已先行完成 M3/M4/M5 中不依赖字体的全部模块
- 全量通过率：0 / 154（渲染管线尚未打通，对比器已就绪）

## 里程碑

| 里程碑 | 状态 |
|---|---|
| M0 工程骨架与资产 | ✅ 完成（系统依赖安装待用户，见备注） |
| M1 SSIM 对比器 | ✅ 完成（恒等自检 154/154=1.0，扰动自检 0.71 判负） |
| M2 关卡0 字形校准 | ⛔ 阻塞：等待系统 FreeType 开发库安装 |
| M3 关卡1 图像操作校准 | ✅ 完成（compose 11 组 + effects 12 组夹具逐像素一致） |
| M4 富文本管线 | 部分完成：parser（1762 条）/layout（21 组）/effects 已过；rich_text 待 FreeType |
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

- **系统 FreeType 开发库待安装（Task 0）**，freetype-rs 依赖推迟到 M2 引入。
  这是当前唯一外部阻塞项：raster 字形校准、rich_text、card 装配、全部卡型批次都在其下游。
  需要在会话输入框执行：`! sudo -S apt-get install -y pkg-config libfreetype6-dev cmake`
- 不依赖 FreeType 的模块已全部移植完毕（parser/layout/compose/effects/resources/
  card 纯图像装配），夹具校准全部逐像素或逐条一致。
- compose 已覆盖 LANCZOS/BICUBIC/BILINEAR 缩放、带蒙版/无蒙版/L 蒙版 paste、
  alpha 合成、旋转、浮点裁剪、椭圆/直线/宽线、翻转——旧管线全部 PIL 图像操作就绪。
