// Rows of the byte check from measure-bytes.mjs output, as crates/gates/src/bytes.rs counts them.
// usage: node rows.mjs bytes.json > rows.json
import { readFileSync } from 'node:fs'
const j = JSON.parse(readFileSync(process.argv[2], 'utf8'))
const rows = {}
const raw = {}
for (const [path, bytes] of Object.entries(j.files)) {
  const file = path.split('/').pop()
  const m = /^(.*)-dxh[0-9a-f]+\.wasm$/.exec(file)
  if (!m) continue
  const stem = m[1]
  let key
  if (stem === 'app_bg') key = 'wasm:main'
  else if (/^module_\d+_/.test(stem)) key = `wasm:${stem.replace(/^module_\d+_/, '')}`
  else if (/^chunk_\d+_split$/.test(stem)) key = 'wasm:chunks'
  if (!key) continue
  rows[key] = (rows[key] ?? 0) + bytes
  raw[key] = (raw[key] ?? 0) + (j.raw?.[path] ?? 0)
}
for (const [route, loads] of Object.entries(j.pages)) {
  const key = `page:${route.replace(/\/index\.html$/, '').replace(/^\/?/, '/') || '/'}`
  rows[key] = [...new Set(loads)].reduce((n, f) => n + (j.files[f] ?? 0), 0)
}
console.log(JSON.stringify({ rows, raw }, null, 1))
