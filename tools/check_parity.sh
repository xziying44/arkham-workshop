#!/usr/bin/env bash
# 阶段一生死门验收脚本：渲染全语料 + 逐卡 SSIM 对比。
# 退出码 0 = 154/154 全部 ≥ 0.98；非 0 = 存在不过线卡（明细见报告）。
# 用法：tools/check_parity.sh [输出目录，默认 /tmp/arkham-parity]
set -euo pipefail

cd "$(dirname "$0")/.."
WORKSHOP="$(pwd)"
CORPUS="$WORKSHOP/../render-parity-fixtures/corpus"
GOLDEN="$WORKSHOP/../render-parity-fixtures/golden"
OUT="${1:-/tmp/arkham-parity}"

if [[ ! -d "$CORPUS" || ! -d "$GOLDEN" ]]; then
    echo "错误：找不到语料/golden 目录（$CORPUS / $GOLDEN）" >&2
    exit 2
fi

mkdir -p "$OUT"

echo "== 1/2 渲染全语料 =="
cargo run -p arkham-cli --release -- render \
    --corpus "$CORPUS" \
    --assets "$WORKSHOP/assets" \
    --out "$OUT/candidate" \
    --workspace "$WORKSHOP/fixtures/workspace-assets" \
    --cache-seed "$WORKSHOP/fixtures/golden-env/text-box-cache-seed.json"

echo "== 2/2 SSIM 对比（阈值 0.98） =="
cargo run -p arkham-cli --release -- compare \
    --golden "$GOLDEN" \
    --candidate "$OUT/candidate" \
    --report "$OUT/report.json" \
    --diff-dir "$OUT/diff"

echo "报告：$OUT/report.json，差异图：$OUT/diff/"
