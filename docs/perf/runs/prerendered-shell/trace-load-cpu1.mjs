// trace-load.mjs of first-load-timing with the 4x CPU slowdown taken out (rate 1): `sed 's/rate: SLOW_4G.cpuSlowdown/rate: 1/'`. A diagnostic of docs/perf/prerendered-shell-prototype.md.
// Original header: // Where the time of one first load goes. Usage and method: docs/perf/first-load-timing.md.
//
//   node docs/perf/runs/first-load-timing/trace-load.mjs <dist> <out.json> --page /tools/json-formatter/ \
//        [--runs 5] [--mode plain|trace] [--ready <selector>] [--block-emoji] [--server e2e/perf/pages-server.ts]
//
// Serves <dist> through the harness's model of Cloudflare Pages (e2e/perf/pages-server.ts, or a copy named by
// --server), loads the page in a fresh mobile context under SLOW_4G (the same CDP throttle as e2e/perf/usable.ts), and
// writes, for each run, milliseconds since navigation start for: the document, each stylesheet, script and
// WebAssembly response, every WebAssembly API call, the first child of #root, FCP, LCP and the harness's "ready" for
// the page.
//
// `plain` adds only the page-side hooks. `trace` also records a Chromium trace and sums the main thread's busy time,
// by kind, up to FCP; tracing slows the page, so its totals are read as shares, not as the plain run's times.
// Run each mode in its own rounds: the numbers of one are never mixed with the other's.
import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    'block-emoji': { default: false, type: 'boolean' },
    mode: { default: 'plain', type: 'string' },
    page: { type: 'string' },
    ready: { type: 'string' },
    runs: { default: '5', type: 'string' },
    server: { default: 'e2e/perf/pages-server.ts', type: 'string' },
  },
})
const [dist, outPath] = positionals
if (!dist || !outPath || !values.page) throw new Error('usage: trace-load.mjs <dist> <out.json> --page <path> [--runs N] [--mode plain|trace]')
const runs = Number(values.runs)
const { startPagesServer } = await import(pathToFileURL(resolve(values.server)).href)
const { SLOW_4G } = await import(pathToFileURL(resolve('e2e/perf/throttle.ts')).href)
const { PERF_PAGES } = await import(pathToFileURL(resolve('e2e/perf/pages.ts')).href)
const { MOBILE, timeWhen } = await import(pathToFileURL(resolve('e2e/perf/dom.ts')).href)
// A page the harness does not list is ready when `--ready <selector>` has a visible match.
const target = values.ready
  ? { path: values.page, ready: { selector: values.ready } }
  : PERF_PAGES.find((p) => p.path === values.page)
if (!target) throw new Error(`no perf page at ${values.page}; give --ready <selector>`)

// Runs in the page before any of its scripts.
const HOOKS = () => {
  const marks = { fcpPaint: null, rootChild: null, wasm: [] }
  window.__marks = marks
  const wrap = (name) => {
    const original = WebAssembly[name]
    if (typeof original !== 'function') return
    WebAssembly[name] = function (...args) {
      const call = { api: name, bytes: null, called: performance.now(), settled: null, source: null }
      const first = args[0]
      call.source = typeof first === 'string' ? first : first instanceof Response ? first.url : first && first.byteLength !== undefined ? `bytes:${first.byteLength}` : 'promise'
      marks.wasm.push(call)
      const result = original.apply(this, args)
      Promise.resolve(result).then(() => (call.settled = performance.now()), () => (call.settled = -1))
      return result
    }
  }
  for (const name of ['compile', 'compileStreaming', 'instantiate', 'instantiateStreaming']) wrap(name)
  new PerformanceObserver((list) => {
    for (const entry of list.getEntries()) {
      if (entry.name === 'first-contentful-paint' && marks.fcpPaint === null) {
        const root = document.getElementById('root')
        marks.fcpPaint = {
          bodyText: document.body ? document.body.innerText.length : 0,
          rootChildren: root ? root.childElementCount : -1,
          rootHtml: root ? root.innerHTML.slice(0, 300) : '',
          rootText: root ? root.innerText.slice(0, 200) : '',
          titles: root ? [...root.querySelectorAll('h1, h2, h3, [role="status"], img, svg')].slice(0, 8).map((el) => `${el.tagName}:${(el.getAttribute('aria-label') || el.textContent || '').slice(0, 40)}`) : [],
          rootTextLength: root ? root.innerText.length : 0,
          time: entry.startTime,
        }
      }
    }
  }).observe({ buffered: true, type: 'paint' })
  const watch = () => {
    const root = document.getElementById('root')
    if (root && root.firstChild && marks.rootChild === null) marks.rootChild = performance.now()
    return marks.rootChild !== null
  }
  const observer = new MutationObserver(() => watch() && observer.disconnect())
  observer.observe(document, { childList: true, subtree: true })
  const lcp = []
  new PerformanceObserver((list) => {
    for (const entry of list.getEntries()) lcp.push({ size: entry.size, tag: entry.element ? entry.element.tagName : '', time: entry.startTime })
  }).observe({ buffered: true, type: 'largest-contentful-paint' })
  marks.lcp = lcp
}

const CATEGORIES = [
  '-*',
  'devtools.timeline',
  'disabled-by-default-devtools.timeline',
  'v8',
  'v8.wasm',
  'blink.user_timing',
  'loading',
].join(',')

/** Main-thread busy time up to `until` µs, by the kind of work, from complete ("X") events at top level of each task. */
const summariseTrace = (events, origin, until, from = origin) => {
  const rendererMain = events.find((e) => e.name === 'thread_name' && e.args?.name === 'CrRendererMain')
  const main = rendererMain && { pid: rendererMain.pid, tid: rendererMain.tid }
  const onMain = (e) => main && e.pid === main.pid && e.tid === main.tid
  const x = events.filter((e) => e.ph === 'X' && onMain(e))
  const inWindow = (e) => e.ts >= from && e.ts < until
  const sum = (names) =>
    x
      .filter((e) => inWindow(e) && names.includes(e.name))
      .reduce((n, e) => n + Math.min(e.dur, until - e.ts), 0) / 1000
  const tasks = x.filter((e) => inWindow(e) && e.name === 'RunTask')
  const wasmEvents = events.filter((e) => e.cat?.includes('v8.wasm') && e.ph !== 'M')
  const wasmByName = {}
  for (const e of wasmEvents) {
    const entry = (wasmByName[e.name] ??= { count: 0, first: null, last: null, totalMs: 0, thread: new Set() })
    entry.count += 1
    entry.thread.add(`${e.pid}:${e.tid}${onMain(e) ? ' (main)' : ''}`)
    entry.totalMs += (e.dur ?? 0) / 1000
    entry.first = Math.min(entry.first ?? Infinity, (e.ts - origin) / 1000)
    entry.last = Math.max(entry.last ?? 0, (e.ts - origin + (e.dur ?? 0)) / 1000)
  }
  for (const entry of Object.values(wasmByName)) entry.thread = [...entry.thread]
  const top = {}
  for (const e of x.filter((e) => inWindow(e) && e.name !== 'RunTask'))
    top[e.name] = (top[e.name] ?? 0) + Math.min(e.dur, until - e.ts) / 1000
  const topNames = Object.fromEntries(
    Object.entries(top)
      .sort((a, b) => b[1] - a[1])
      .slice(0, 25)
      .map(([k, v]) => [k, Math.round(v * 10) / 10]),
  )
  return {
    busyMs: tasks.reduce((n, e) => n + Math.min(e.dur, until - e.ts), 0) / 1000,
    evaluateScriptMs: sum(['EvaluateScript', 'v8.run']),
    functionCallMs: sum(['FunctionCall']),
    layoutMs: sum(['Layout', 'UpdateLayoutTree']),
    paintMs: sum(['Paint', 'PrePaint', 'Layerize', 'Commit']),
    parseHtmlMs: sum(['ParseHTML']),
    parseStyleMs: sum(['ParseAuthorStyleSheet']),
    tasks: tasks.length,
    topNames,
    v8CompileMs: sum(['v8.compile', 'V8.CompileCode', 'v8.compile.lazy']),
    wasmByName,
  }
}

const server = await startPagesServer(dist)
const browser = await chromium.launch({ args: [server.chromeFlag], channel: 'chromium' })
const results = []
try {
  for (let round = 1; round <= runs; round++) {
    const context = await browser.newContext(MOBILE)
    try {
      const page = await context.newPage()
      await page.addInitScript(HOOKS)
      // The loading saucer comes from fonts.gstatic.com, live (or, since #1204, from the build's own /assets/); --block-emoji
      // measures without it.
      if (values['block-emoji']) {
        await page.route('https://fonts.gstatic.com/s/e/notoemoji/**', (route) => route.abort())
        await page.route(/\/assets\/(?:flying-saucer|robot|thinking-face)-dxh[0-9a-f]+\.WEBP$/, (route) => route.abort())
      }
      const cdp = await context.newCDPSession(page)
      await cdp.send('Network.enable')
      await cdp.send('Network.emulateNetworkConditions', {
        downloadThroughput: (SLOW_4G.downloadKbps * 1024) / 8,
        latency: SLOW_4G.latencyMs,
        offline: false,
        uploadThroughput: (SLOW_4G.uploadKbps * 1024) / 8,
      })
      await cdp.send('Emulation.setCPUThrottlingRate', { rate: 1 })
      const traceEvents = []
      let tracing = null
      if (values.mode === 'trace') {
        cdp.on('Tracing.dataCollected', (e) => traceEvents.push(...e.value))
        tracing = new Promise((done) => cdp.once('Tracing.tracingComplete', done))
        await cdp.send('Tracing.start', { categories: CATEGORIES, transferMode: 'ReportEvents' })
      }
      await page.goto(`${server.origin}${target.path}`, { waitUntil: 'commit' })
      const ready = await timeWhen(page, target.ready)
      // Everything after ready that could still move LCP or add a request.
      await page.waitForTimeout(3000)
      const snapshot = await page.evaluate(() => {
        const nav = performance.getEntriesByType('navigation')[0].toJSON()
        const resources = performance.getEntriesByType('resource').map((r) => ({
          decodedBody: r.decodedBodySize,
          encodedBody: r.encodedBodySize,
          fetchStart: r.fetchStart,
          initiator: r.initiatorType,
          name: r.name,
          requestStart: r.requestStart,
          responseEnd: r.responseEnd,
          responseStart: r.responseStart,
          start: r.startTime,
          transfer: r.transferSize,
        }))
        const fcp = performance.getEntriesByName('first-contentful-paint')[0]
        return { fcp: fcp ? fcp.startTime : null, marks: window.__marks, nav, resources }
      })
      let trace = null
      if (tracing) {
        await cdp.send('Tracing.end')
        await tracing
        const start = traceEvents.find((e) => e.name === 'navigationStart' && e.args?.data?.documentLoaderURL?.endsWith(target.path))
        const origin = start ? start.ts : traceEvents.filter((e) => e.ts > 0).reduce((m, e) => Math.min(m, e.ts), Infinity)
        const fcpAt = origin + (snapshot.fcp ?? ready) * 1000
        const mainWasm = snapshot.resources.find((r) => /app_bg-dxh.*\.wasm/.test(r.name))
        const wasmDoneAt = origin + (mainWasm ? mainWasm.responseEnd : 0) * 1000
        trace = summariseTrace(traceEvents, origin, fcpAt)
        trace.originFound = !!start
        // The same sums for the two parts of that time: while the main module downloads, and after its last byte.
        trace.whileDownloading = summariseTrace(traceEvents, origin, wasmDoneAt)
        trace.afterDownload = summariseTrace(traceEvents, origin, fcpAt, wasmDoneAt)
      }
      const lcp = snapshot.marks.lcp.at(-1) ?? null
      results.push({ lcp, ready, round, snapshot, trace })
      process.stderr.write(`round ${round}/${runs}: fcp ${Math.round(snapshot.fcp)} lcp ${lcp ? Math.round(lcp.time) : '-'} ready ${Math.round(ready)}\n`)
    } finally {
      await context.close()
    }
  }
} finally {
  await browser.close()
  server.close()
}
writeFileSync(outPath, `${JSON.stringify({ blockEmoji: values['block-emoji'], dist, mode: values.mode, page: values.page, results, runs }, null, 1)}\n`)
