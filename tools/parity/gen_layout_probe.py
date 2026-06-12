# -*- coding: utf-8 -*-
"""用旧引擎 VirtualTextBox 生成布局对照夹具。

VirtualTextBox 是纯几何引擎：TextObject/ImageObject 的宽高由调用方传入，
布局过程不触碰字体。因此用合成对象序列即可完整对照换行/对齐/缩进/分栏/
flex/标点悬挂等全部行为。dump 每步操作后的 render_list 坐标与最终状态。
"""
import json
import os
import importlib.util

OLD = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew"))
_spec = importlib.util.spec_from_file_location(
    "VirtualTextBox", os.path.join(OLD, "rich_text_render", "VirtualTextBox.py"))
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
VirtualTextBox = _mod.VirtualTextBox
TextObject = _mod.TextObject
ImageObject = _mod.ImageObject

OUT = "fixtures/layout"
os.makedirs(OUT, exist_ok=True)


def t(text, w, h, color="#000000"):
    """合成 TextObject（font=None：布局不会触碰它）"""
    return TextObject(text=text, font=None, font_name="f", font_size=20,
                      height=h, width=w, color=color)


def img(w, h, ox=0, oy=0):
    return ImageObject(image=None, height=h, width=w, offset_x=ox, offset_y=oy)


def dump_box(box):
    """提取 VTB 可观测状态"""
    def items(lst):
        out = []
        for it in lst:
            obj = it.obj
            kind = "text" if isinstance(obj, TextObject) else "image"
            out.append({
                "kind": kind,
                "text": obj.text if kind == "text" else None,
                "w": obj.width, "h": obj.height,
                "x": it.x, "y": it.y,
            })
        return out
    return {
        "render_list": items(box.get_render_list()),
        "guide_lines": box.get_guide_line_segments(),
        "drawn_lines": box.get_drawn_lines(),
        "cursor": [box.cursor_x, box.cursor_y],
        "line_bounds": [box.current_line_left, box.current_line_right],
        "line_height": box.current_line_height,
        "remaining": box.get_remaining_vertical_distance(),
    }


RECT = [(50, 40), (450, 40), (450, 640), (50, 640)]
TRAPEZOID = [(100, 50), (400, 50), (470, 600), (30, 600)]
cases = []


def case(name, fn):
    box = fn()
    cases.append({"name": name, "state": dump_box(box)})


def c_basic_wrap():
    box = VirtualTextBox(RECT, 36, padding=10)
    ops = []
    for i in range(30):
        ops.append(box.push(t(f"字{i}", 38, 36)))
    cases.append({"name": "basic_wrap_ops", "ops": ops})
    return box
case("basic_wrap", c_basic_wrap)


def c_mixed_sizes():
    box = VirtualTextBox(RECT, 30)
    for i in range(8):
        box.push(t("大", 52, 48) if i % 3 == 0 else t("小", 24, 26))
    box.newline()
    box.push(img(60, 60))
    box.push(t("后", 30, 30))
    return box
case("mixed_sizes", c_mixed_sizes)


def c_punctuation():
    """标点悬挂：行首禁则（。，）回拉上一行末对象；行尾禁则（（《）推到下一行"""
    box = VirtualTextBox([(0, 0), (200, 0), (200, 400), (0, 400)], 30)
    # 精心构造宽度让标点恰好落在行首
    for ch, w in [("甲", 60), ("乙", 60), ("丙", 60), ("。", 30), ("丁", 60)]:
        box.push(t(ch, w, 30))
    box.newline()
    # 行尾禁则：左括号不能停在行尾
    for ch, w in [("一", 60), ("二", 60), ("（", 60), ("三", 60)]:
        box.push(t(ch, w, 30))
    return box
case("punctuation", c_punctuation)


def c_center_right():
    box = VirtualTextBox(RECT, 32)
    box.set_line_center()
    for i in range(5):
        box.push(t(f"中{i}", 40, 32))
    box.cancel_line_center()
    box.newline()
    box.set_line_right()
    for i in range(4):
        box.push(t(f"右{i}", 36, 32))
    box.cancel_line_right()
    return box
case("center_right", c_center_right)


def c_center_autowrap():
    """居中模式下自动换行触发的整行居中"""
    box = VirtualTextBox([(0, 0), (300, 0), (300, 500), (0, 500)], 32)
    box.set_line_center()
    for i in range(20):
        box.push(t("块", 45, 32))
    box.cancel_line_center()
    return box
case("center_autowrap", c_center_autowrap)


def c_hanging_indent():
    box = VirtualTextBox(RECT, 30)
    box.push(t("图标", 40, 40))
    box.set_hanging_indent(46)
    for i in range(25):
        box.push(t("文", 36, 30))
    box.cancel_hanging_indent()
    box.push(t("尾", 36, 30))
    return box
case("hanging_indent", c_hanging_indent)


def c_guide_lines():
    box = VirtualTextBox(RECT, 30)
    box.set_guide_lines()
    for i in range(15):
        box.push(t("引", 40, 30))
    box.cancel_guide_lines()
    box.push(t("后", 40, 30))
    return box
case("guide_lines", c_guide_lines)


def c_line_padding():
    box = VirtualTextBox(RECT, 30)
    ok1 = box.set_line_padding(25)
    for i in range(10):
        box.push(t("缩", 40, 30))
    box.cancel_line_padding()
    box.newline()
    box.push(t("原", 40, 30))
    cases.append({"name": "line_padding_ok", "ops": [ok1]})
    return box
case("line_padding", c_line_padding)


def c_paragraph_flex():
    box = VirtualTextBox(RECT, 36)
    for i in range(4):
        box.push(t("一", 36, 36))
    box.new_paragraph()
    box.push(t("二", 36, 36))
    box.add_flex()
    box.push(t("三", 36, 36))
    box.new_paragraph(spacing=20)
    box.push(t("四", 36, 36))
    return box
case("paragraph_flex", c_paragraph_flex)


def c_columns():
    box = VirtualTextBox(RECT, 30)
    box.push(t("头", 40, 30))
    box.newline()
    ok = box.start_column_layout([2, 3], 12)
    for i in range(6):
        box.push(t("左", 36, 30))
    box.switch_to_next_column()
    for i in range(10):
        box.push(t("右", 36, 30))
    box.finalize_column_layout()
    box.push(t("尾", 40, 30))
    cases.append({"name": "columns_ok", "ops": [ok]})
    return box
case("columns", c_columns)


def c_trapezoid():
    """非矩形多边形的保守行边界采样"""
    box = VirtualTextBox(TRAPEZOID, 34, padding=8)
    for i in range(40):
        box.push(t("梯", 36, 34))
    return box
case("trapezoid", c_trapezoid)


def c_array_push():
    box = VirtualTextBox([(0, 0), (260, 0), (260, 400), (0, 400)], 30)
    box.push(t("先", 50, 30))
    # 数组整体排版：放不下整体换行
    ok = box.push([t("A", 60, 30), t("B", 60, 30), t("C", 60, 30)])
    cases.append({"name": "array_push_ok", "ops": [ok]})
    box.push([t("D", 40, 36), t(" ", 20, 30)])
    return box
case("array_push", c_array_push)


def c_overflow():
    """垂直溢出：push 失败返回 False"""
    box = VirtualTextBox([(0, 0), (200, 0), (200, 100), (0, 100)], 40)
    ops = []
    for i in range(8):
        ops.append(box.push(t("满", 60, 40)))
    cases.append({"name": "overflow_ops", "ops": ops})
    return box
case("overflow", c_overflow)


def c_hspace_drawline():
    box = VirtualTextBox(RECT, 30)
    box.push(t("甲", 40, 30))
    ok1 = box.add_horizontal_space(50)
    box.push(t("乙", 40, 30))
    ok2 = box.draw_line_to_end()
    box.newline()
    box.push(t("丙", 40, 30))
    cases.append({"name": "hspace_ok", "ops": [ok1, ok2]})
    return box
case("hspace_drawline", c_hspace_drawline)


def c_leading_space_skip():
    """行首纯空格跳过"""
    box = VirtualTextBox(RECT, 30)
    box.push(t(" ", 15, 30))
    box.push(t("实", 40, 30))
    box.newline()
    box.push(t(" ", 15, 30))
    box.push(t(" ", 15, 30))
    box.push(t("字", 40, 30))
    return box
case("leading_space_skip", c_leading_space_skip)

json.dump(cases, open(os.path.join(OUT, "cases.json"), "w"), ensure_ascii=False, indent=0)
print(f"已生成 {len(cases)} 条布局夹具")
