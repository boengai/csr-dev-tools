// The time table of one page from trace-load.mjs results: medians over the rounds, ms since navigation start.
//   node docs/perf/runs/first-load-timing/breakdown.mjs <plain.json>...    one table column per file
//   node docs/perf/runs/first-load-timing/breakdown.mjs --trace <trace.json>...    main-thread busy time up to FCP
import { readFileSync } from 'node:fs'

const median = (xs) => {
  const s = xs.filter((x) => x !== null && x !== undefined && Number.isFinite(x)).sort((a, b) => a - b)
  if (!s.length) return null
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const range = (xs) => {
  const s = xs.filter((x) => Number.isFinite(x))
  return s.length ? [Math.min(...s), Math.max(...s)] : null
}
const fmt = (xs) => {
  const m = median(xs)
  if (m === null) return '-'
  const [lo, hi] = range(xs)
  return `${Math.round(m).toLocaleString('en-US')} (${Math.round(lo).toLocaleString('en-US')}-${Math.round(hi).toLocaleString('en-US')})`
}
const args = process.argv.slice(2)
const trace = args[0] === '--trace'
const files = trace ? args.slice(1) : args
const resource = (snap, test) => snap.resources.find((r) => test(r.name))
const first = (snap, fn) => fn(snap)

const ROWS = [
  ['HTML received (responseEnd)', (r) => r.snapshot.nav.responseEnd],
  ['Google Fonts CSS, done', (r) => resource(r.snapshot, (n) => n.includes('fonts.googleapis.com'))?.responseEnd],
  ['stylesheet, done', (r) => resource(r.snapshot, (n) => /stylesheet-.*\.css/.test(n))?.responseEnd],
  ['app.js, done', (r) => resource(r.snapshot, (n) => /\/app-dxh.*\.js/.test(n))?.responseEnd],
  ['app_bg.wasm, request sent', (r) => resource(r.snapshot, (n) => /app_bg-dxh.*\.wasm/.test(n))?.start],
  ['app_bg.wasm, first byte', (r) => resource(r.snapshot, (n) => /app_bg-dxh.*\.wasm/.test(n))?.responseStart],
  ['app_bg.wasm, done', (r) => resource(r.snapshot, (n) => /app_bg-dxh.*\.wasm/.test(n))?.responseEnd],
  ['instantiateStreaming(main), called', (r) => r.snapshot.marks.wasm.find((w) => /app_bg/.test(w.source))?.called],
  ['instantiateStreaming(main), settled', (r) => r.snapshot.marks.wasm.find((w) => /app_bg/.test(w.source))?.settled],
  ['first child of #root', (r) => r.snapshot.marks.rootChild],
  ['FCP', (r) => r.snapshot.fcp],
  ['Tool module .wasm, done', (r) => resource(r.snapshot, (n) => /module_\d+_.*\.wasm/.test(n))?.responseEnd],
  ['Tool module, instantiate settled', (r) => r.snapshot.marks.wasm.find((w) => /module_/.test(w.source))?.settled],
  ['CodeMirror bridge, done', (r) => resource(r.snapshot, (n) => /bridge-codemirror-dxh.*\.js/.test(n))?.responseEnd],
  ['loading saucer (gstatic), request sent', (r) => resource(r.snapshot, (n) => n.includes('notoemoji'))?.start],
  ['loading saucer (gstatic), done', (r) => resource(r.snapshot, (n) => n.includes('notoemoji'))?.responseEnd],
  ['Ready (harness hook)', (r) => r.ready],
  ['LCP', (r) => r.lcp?.time],
  ['load event', (r) => r.snapshot.nav.loadEventEnd],
]

const TRACE_ROWS = [
  ['main thread busy (all tasks)', (r) => r.trace?.busyMs],
  ['  ParseHTML', (r) => r.trace?.parseHtmlMs],
  ['  EvaluateScript / v8.run', (r) => r.trace?.evaluateScriptMs],
  ['  FunctionCall', (r) => r.trace?.functionCallMs],
  ['  v8 compile (JS)', (r) => r.trace?.v8CompileMs],
  ['  style + layout', (r) => r.trace?.layoutMs],
  ['  paint + commit', (r) => r.trace?.paintMs],
  ['  ParseAuthorStyleSheet', (r) => r.trace?.parseStyleMs],
]

const loaded = files.map((f) => ({ file: f, data: JSON.parse(readFileSync(f, 'utf-8')) }))
const rows = trace ? TRACE_ROWS : ROWS
console.log(`| ms ${trace ? 'on the main thread, up to FCP' : 'since navigation start'} | ${loaded.map((l) => l.file.split('/').pop().replace('.json', '')).join(' | ')} |`)
console.log(`| --- | ${loaded.map(() => '--:').join(' | ')} |`)
for (const [name, get] of rows) {
  console.log(`| ${name} | ${loaded.map((l) => fmt(l.data.results.map(get))).join(' | ')} |`)
}
if (!trace) {
  console.log('\nWebAssembly calls of round 1:')
  for (const l of loaded) {
    console.log(`- ${l.file.split('/').pop()}: ${l.data.results[0].snapshot.marks.wasm.map((w) => `${w.api}(${w.source.split('/').pop().slice(0, 28)}) ${Math.round(w.called)}→${Math.round(w.settled)}`).join('; ')}`)
    console.log(`  FCP paint: ${JSON.stringify({ ...l.data.results[0].snapshot.marks.fcpPaint, rootHtml: undefined })}`)
  }
}
