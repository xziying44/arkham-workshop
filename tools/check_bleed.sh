#!/usr/bin/env bash
# 阶段 B 出口门验收：镜像出血导出链对等（每卡型 1 张，逐卡 SSIM ≥ 0.98）。
# 退出码 0 = 全部过线。用法：tools/check_bleed.sh [输出目录，默认 /tmp/arkham-bleed]
set -euo pipefail

cd "$(dirname "$0")/.."
WORKSHOP="$(pwd)"
CORPUS="$WORKSHOP/../render-parity-fixtures/corpus"
OUT="${1:-/tmp/arkham-bleed}"
# 与 verify_bleed.py 中 EXPORT_PARAMS 完全一致
PARAMS='{"format":"PNG","size":"63.5mm × 88.9mm (2.5″ × 3.5″)","dpi":300,"bleed":2,"bleed_mode":"裁剪","bleed_model":"镜像出血"}'
# 语料每卡型首张（与 verify_bleed.py 同口径）
ONLY=$(tools/parity/.venv/bin/python - <<'EOF'
import json, glob, os
seen, ids = set(), []
for p in sorted(glob.glob(os.path.join("../render-parity-fixtures/corpus", "*.card"))):
    t = json.load(open(p, encoding="utf-8")).get("type", "?")
    if t not in seen:
        seen.add(t)
        ids.append(os.path.basename(p)[:3])
print(",".join(ids))
EOF
)

mkdir -p "$OUT"

echo "== 1/3 Rust 导出（卡型样张: $ONLY） =="
cargo run -p arkham-cli --release -- export \
    --corpus "$CORPUS" \
    --assets "$WORKSHOP/assets" \
    --out "$OUT/candidate" \
    --workspace "$WORKSHOP/fixtures/workspace-assets" \
    --cache-seed "$WORKSHOP/fixtures/golden-env/text-box-cache-seed.json" \
    --params "$PARAMS" \
    --only "$ONLY"

echo "== 2/3 旧栈基准导出 =="
tools/parity/.venv/bin/python tools/parity/verify_bleed.py "$OUT/baseline"

echo "== 3/3 SSIM 对比（阈值 0.98） =="
cargo run -p arkham-cli --release -- compare \
    --golden "$OUT/baseline" \
    --candidate "$OUT/candidate" \
    --threshold 0.98 \
    --report "$OUT/report.json" \
    --diff-dir "$OUT/diff"
