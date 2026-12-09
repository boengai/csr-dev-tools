// Swaps the Noto emoji URL prefix in a Dioxus build for a data: URL of the SAME LENGTH, so the .wasm stays valid.
// usage: node strip-emoji-dioxus.mjs <src-dist> <dest-dist>
import { cpSync, existsSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
const [src, dest] = process.argv.slice(2)
if (!src || !dest || !existsSync(src) || resolve(src) === resolve(dest)) throw new Error('usage: strip-emoji-dioxus.mjs <src-dist, must exist> <dest-dist, not the same folder>')
rmSync(dest, { force: true, recursive: true })
cpSync(src, dest, { recursive: true })
const FROM = 'https://fonts.gstatic.com/s/e/notoemoji/latest/'
const HEAD = 'data:image/webp;base64,UklGRg'
const TO = HEAD + 'A'.repeat(FROM.length - HEAD.length - 1) + '#'
if (TO.length !== FROM.length) throw new Error('length')
let total = 0
for (const e of readdirSync(dest, { recursive: true, withFileTypes: true })) {
  if (!e.isFile()) continue
  const p = join(e.parentPath, e.name)
  const buf = readFileSync(p)
  const from = Buffer.from(FROM)
  let at = buf.indexOf(from), n = 0
  while (at !== -1) { Buffer.from(TO).copy(buf, at); n++; at = buf.indexOf(from, at + from.length) }
  if (n) { writeFileSync(p, buf); process.stdout.write(`${p} ${n}\n`); total += n }
}
process.stdout.write(`replaced ${total} to ${TO}\n`)
if (total === 0) throw new Error('nothing replaced')
