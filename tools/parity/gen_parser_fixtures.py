# -*- coding: utf-8 -*-
"""用旧引擎 HtmlTextParser 生成解析对照夹具。

输入集 = 154 张语料卡的全部富文本字段（body/flavor/name/subtitle/traits 等，
去重）+ 合成边界用例（嵌套/未闭合/自闭合标签、&nbsp;、数字范围、撇号、重音词）。
每条输入分别以 zh / en 两种 lang 解析，dump 结果供 Rust parser 逐项对照。

附带 punctuation 字符集的码点表：不手抄源码字面量（有直引号/弯引号歧义风险），
而是对 BMP 全码点逐一调用旧实现 classify_character 反推出精确集合。
"""
import glob
import json
import os
import sys

OLD = os.path.join(os.path.dirname(__file__), "..", "..", "..", "arkham-homebrew")

# 直接按文件加载，绕开 rich_text_render/__init__.py 的重量级导入链
import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location(
    "HtmlTextParser",
    os.path.join(os.path.abspath(OLD), "rich_text_render", "HtmlTextParser.py"),
)
_mod = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_mod)
RichTextParser = _mod.RichTextParser
TextType = _mod.TextType
_ = sys  # 保留 sys 引用（路径调试用）

FIX = os.path.join(os.path.dirname(__file__), "..", "..", "..", "render-parity-fixtures")
OUT = "fixtures/parser"

SYNTHETIC = [
    "<b>加粗</b>与<i>斜体</i>嵌套<b>外<i>内</i>层</b>结束",
    "未闭合<b>标签当文本",
    "自闭合<br>与<hr>与<par height=10>与<flex/>",
    "<font name=\"arkham-icons\" size=40>X</font>普通",
    "<flavor align=center padding=15>风味文本</flavor>",
    "数字范围1-3与负数-2与算式2-x",
    "It's a well-known fact: piñatas at fiestas.",
    "aëroplane café naïve résumé coöperate façade",
    "Hello&nbsp;World i am <b>good&nbsp;student</b> test",
    "多行\n文本\n测试",
    "<iblock icon=\"gua\" gap=\"5\">守护者图标块</iblock>",
    "<column gap=\"10\"><col weight=\"2\">左栏</col><col weight=\"3\">右栏</col></column>",
    "<center>居中文本</center><right>右对齐</right>",
    "无效标签<xyz>当文本</xyz>处理",
    "<B>大写标签</B>小写匹配",
    "标点。，！？；：（）测试【强制】—…",
    "<img src=\"@pic.png\" width=30 offset=5>行内图",
    "<trait>特性文本</trait>与<em>强调</em>",
    "email user@example.com phone +1-555-1234",
    "",
]


def collect_texts():
    """从语料卡收集全部可能进入富文本管线的字符串字段。"""
    texts = []
    for path in sorted(glob.glob(os.path.join(FIX, "corpus", "*.card"))):
        data = json.load(open(path, encoding="utf-8"))

        def walk(v):
            if isinstance(v, str) and v and not v.startswith("data:image"):
                texts.append(v)
            elif isinstance(v, list):
                for x in v:
                    walk(x)
            elif isinstance(v, dict):
                for x in v.values():
                    walk(x)

        walk(data)
    # 去重保序
    seen = set()
    out = []
    for t in texts:
        if t not in seen:
            seen.add(t)
            out.append(t)
    return out


def probe_punct_codepoints(parser):
    """对 BMP 码点逐一分类，反推 PUNCTUATION 精确字符集。"""
    out = []
    for cp in range(0x20, 0x10000):
        ch = chr(cp)
        if parser.classify_character(ch) == TextType.PUNCTUATION:
            out.append(cp)
    return out


def main():
    os.makedirs(OUT, exist_ok=True)
    parser = RichTextParser()
    inputs = collect_texts() + SYNTHETIC
    cases = []
    for text in inputs:
        for lang in ("zh", "en"):
            items = parser.parse(text, lang=lang)
            cases.append({
                "text": text,
                "lang": lang,
                "items": [{
                    "tag": it.tag,
                    "type": it.type.value if it.type is not None else None,
                    "attributes": it.attributes,
                    "content": it.content,
                } for it in items],
            })
    punct = probe_punct_codepoints(parser)
    json.dump(
        {
            "punct_codepoints": punct,
            "cases": cases,
        },
        open(os.path.join(OUT, "cases.json"), "w"),
        ensure_ascii=False,
    )
    print(f"已生成 {len(cases)} 条解析夹具（输入 {len(inputs)} 条 × 2 语言）")
    print(f"标点集码点数: {len(punct)}")


if __name__ == "__main__":
    main()
