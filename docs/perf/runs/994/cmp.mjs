import { readFileSync } from 'node:fs'
const [a, b] = process.argv.slice(2).map((f) => JSON.parse(readFileSync(f, 'utf8')))
const keys = process.argv.slice(4)
const all = keys.length ? keys : [...new Set([...Object.keys(a.rows), ...Object.keys(b.rows)])].sort()
for (const k of all) {
  const x = a.rows[k], y = b.rows[k]
  if (x === y) continue
  const pct = x && y ? ` (${((y / x - 1) * 100).toFixed(2)}%)` : ''
  console.log(k.padEnd(48), String(x ?? '-').padStart(9), String(y ?? '-').padStart(9), String(y !== undefined && x !== undefined ? y - x : '').padStart(8) + pct)
}
