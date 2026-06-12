// 文件行数硬约束：src 下单文件 ≤300 行（config/ 迁移数据豁免）
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'

const LIMIT = 300
const EXEMPT = [/^src\/config\//, /^src\/shared\/i18n\/(zh|en)\//]

function* walk(dir) {
  for (const name of readdirSync(dir)) {
    const p = join(dir, name)
    if (statSync(p).isDirectory()) yield* walk(p)
    else if (/\.(tsx?|css)$/.test(name)) yield p
  }
}

let failed = false
for (const file of walk('src')) {
  const rel = file.replace(/\\/g, '/')
  if (EXEMPT.some((r) => r.test(rel))) continue
  const lines = readFileSync(file, 'utf-8').split('\n').length
  if (lines > LIMIT) {
    console.error(`超限 ${lines} 行（上限 ${LIMIT}）：${rel}`)
    failed = true
  }
}
if (failed) process.exit(1)
console.log('文件行数检查通过（≤300 行）')
