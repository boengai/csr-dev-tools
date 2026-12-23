// The trace-load.mjs table of docs/perf/prerendered-shell-prototype.md: base against shell, the rounds of every
// `trace-<build>-*.json` in the folder pooled, median (min-max) of the pooled loads, and the change in the median.
//   node docs/perf/runs/prerendered-shell/summarize-trace.mjs <dir> [<base prefix> <shell prefix>]
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

const [dir, basePrefix = 'trace-base', shellPrefix = 'trace-shell'] = process.argv.slice(2)
const load = (prefix) =>
  readdirSync(dir)
    .filter((f) => f.startsWith(`${prefix}-`) && f.endsWith('.json'))
    .sort()
    .flatMap((f) => JSON.parse(readFileSync(join(dir, f), 'utf-8')).results)
const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b)
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const whole = (n) => Math.round(n).toLocaleString('en-US')
const cell = (xs) => (xs.length ? `${whole(median(xs))} (${whole(Math.min(...xs))}-${whole(Math.max(...xs))})` : '-')
const resource = (r, test) => r.snapshot.resources.find((x) => test(x.name))
const ROWS = [
  ['HTML received', (r) => r.snapshot.nav.responseEnd],
  ['Google Fonts stylesheet received', (r) => resource(r, (n) => n.includes('fonts.googleapis.com'))?.responseEnd],
  ['`app.js` received', (r) => resource(r, (n) => /\/app-dxh.*\.js/.test(n))?.responseEnd],
  ['Own stylesheet received', (r) => resource(r, (n) => /stylesheet-.*\.css/.test(n))?.responseEnd],
  ['**FCP**', (r) => r.snapshot.fcp],
  ['`app_bg.wasm` last byte', (r) => resource(r, (n) => /app_bg-dxh.*\.wasm/.test(n))?.responseEnd],
  ['JSON Formatter module `.wasm` last byte', (r) => resource(r, (n) => /module_\d+_.*\.wasm/.test(n))?.responseEnd],
  ['CodeMirror bridge received', (r) => resource(r, (n) => /bridge-codemirror-dxh.*\.js/.test(n))?.responseEnd],
  ['**Ready** (the editor in the Tool surface)', (r) => r.ready],
  ['**LCP** (the last candidate)', (r) => r.lcp?.time],
]
const base = load(basePrefix)
const shell = load(shellPrefix)
console.log(`base: ${base.length} loads, shell: ${shell.length} loads\n`)
console.log('| ms since navigation start, median (min-max) | base | shell | change in the median |')
console.log('| --- | --: | --: | --: |')
for (const [name, get] of ROWS) {
  const a = base.map(get).filter(Number.isFinite)
  const b = shell.map(get).filter(Number.isFinite)
  const d = a.length && b.length ? median(b) - median(a) : null
  console.log(`| ${name} | ${cell(a)} | ${cell(b)} | ${d === null ? '-' : `${d > 0 ? '+' : ''}${whole(d)} (${((d / median(a)) * 100).toFixed(1)}%)`} |`)
}
const ready = (runs) => runs.map((r) => r.ready - r.snapshot.fcp)
console.log(`| Ready minus FCP | ${cell(ready(base))} | ${cell(ready(shell))} | ${whole(median(ready(shell)) - median(ready(base)))} |`)
const rows = (runs) => runs.map((r) => r.snapshot.marks.fcpPaint)
console.log('\nWhat is in `#root` at the FCP paint entry (first load of each build):')
for (const [name, runs] of [['base', base], ['shell', shell]]) {
  const p = rows(runs)[0]
  console.log(`- ${name}: ${p.rootChildren} children, ${p.rootTextLength} characters of text, titles ${JSON.stringify(p.titles)}`)
}
