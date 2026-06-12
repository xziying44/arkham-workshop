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

## Task 12 进度（Card 装配，进行中）

- 已完成：Card.image→PilImage、文本四方法（draw_centered_text/draw_left_text/
  draw_text/create_left_text_mark）+ TextStyle/CardRenderItem/pil_getbbox。
- 待移植（Card.py 行号）：add_submit_icon(821)/set_card_level(836)/set_card_cost(902)/
  add_slots(988)/set_health_and_horror(1005)/set_number_value(1216, 用
  render_mask_stroke 双遍+调查员标 v)/set_basic_weakness_icon(1275)/
  set_subclass_icon(1296)/set_location_icon(1316)/set_encounter_icon(1336)/
  _paste_by_center(1419)/invert_rgba_image(1437)/paste_with_multiply_blend(1466)/
  set_footer_information(1493)/draw_victory_points(1679)/draw_scenario_card(505)/
  _render_scenario_items(559)/_get_draw_scenario_card_token(434)/
  get_upgrade_card_box_position(811)。全部已精读，语义直进直出：
  get_image 取资源→paste_image contain；draw_centered_text 各种 effects 常量；
  set_number_value 用 self.draw.text(x,y,number,font,fill,stroke_width=2,
  stroke_fill)（fill/stroke hex 字符串，font=Bolton/simfang(*)/arkham-icons(x)，
  X/?/*/x 替换规则、'<调查员>' 第二笔 v size27、X y-4、场景/密谋 x y-4、
  敌人卡 rate=10 否则 5：y+font_size//rate）。
- set_footer_information 中文正则 ([一-龥]+)→<font name="思源黑体"
  addsize="-2" offset="-2(left)/-3(center)">；故事卡 invert 图标+黑字；
  敌人卡画底部蒙版 paste_with_multiply_blend(底部信息蒙版_敌人,(0,1000))。
- 夹具策略：gen_card_text_fixtures.py 用真实旧栈（同 gen_rich_text_fixtures 的
  stub bin 方案）构造 Card(740x1049 等) 调各装配方法，Rust 端同参对比。
