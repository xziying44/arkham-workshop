# -*- coding: utf-8 -*-
"""把旧栈持久化文本盒缓存（text_box_cache.json）转换为 render --cache-seed 格式。

用途：BLOCKER.md 解法 1——用户从 golden 生成机拿到
`<配置目录>/text_box_cache.json` 后，运行本脚本生成种子文件，
渲染验收即可复现 golden 生成环境的缓存起点。

旧栈格式（ResourceManager._text_box_cache 持久化）：
    { "<key_hash>": ["<font_name>", <size>, "<text>", <w>, <h>], ... }
种子格式（fixtures/golden-env/text-box-cache-seed.json）：
    { "entries": [{"family": ..., "size": ..., "text": ..., "w": ..., "h": ...}, ...] }

用法：
    python3 tools/convert_text_box_cache.py <text_box_cache.json> <输出种子文件>
"""
import json
import sys


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        sys.exit(2)
    src, dst = sys.argv[1], sys.argv[2]
    raw = json.load(open(src, encoding="utf-8"))
    # 兼容紧凑包装格式 {"v":1,"m":{...}}（旧栈持久化实际落盘格式）
    if isinstance(raw.get("m"), dict):
        raw = raw["m"]
    entries = []
    for value in raw.values():
        if not (isinstance(value, (list, tuple)) and len(value) == 5):
            print(f"跳过非法条目: {value!r}", file=sys.stderr)
            continue
        name, size, text, w, h = value
        entries.append({
            "family": name,
            "size": int(size),
            "text": text,
            "w": int(w),
            "h": int(h),
        })
    out = {
        "说明": [
            "由 tools/convert_text_box_cache.py 从 golden 生成机的持久化",
            "text_box_cache.json 转换而来——golden 渲染环境的真实缓存起点。",
        ],
        "entries": entries,
    }
    with open(dst, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
    print(f"已转换 {len(entries)} 条 → {dst}")


if __name__ == "__main__":
    main()
