// One throttled load of a Tool page with a screencast and a log of the hand-over.
//   node docs/perf/runs/prerendered-shell/filmstrip.mjs <dist> <out-dir> [--page /tools/json-formatter/] [--ready <selector>]
// Same throttle as e2e/perf/usable.ts (SLOW_4G, 4x CPU, Lighthouse's mobile device). Writes into <out-dir>:
//   frames/NNNN-<ms>.jpg   every frame Chromium's compositor produced (Page.startScreencast), named by its time in ms
//                          since navigation start; a screencast emits a frame only when the picture changed
//   log.json               layout shifts (with the nodes that moved), the page's own paint entries, the per-frame state
//                          of the hand-over (is the static shell on screen, are Dioxus's nodes in), Ready.
// The screencast adds work to the page, so its load is not one of the timed runs.
import { mkdirSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    page: { default: '/tools/json-formatter/', type: 'string' },
    ready: { default: '[data-slot="tool-surface"] .cm-content', type: 'string' },
  },
})
const [dist, out] = positionals
mkdirSync(join(out, 'frames'), { recursive: true })
const { startPagesServer } = await import(pathToFileURL(resolve('e2e/perf/pages-server.ts')).href)
const { SLOW_4G } = await import(pathToFileURL(resolve('e2e/perf/throttle.ts')).href)
const { MOBILE, timeWhen } = await import(pathToFileURL(resolve('e2e/perf/dom.ts')).href)

const HOOKS = () => {
  const log = { frames: [], paints: [], shifts: [] }
  window.__log = log
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) {
      log.shifts.push({
        hadRecentInput: e.hadRecentInput,
        sources: (e.sources ?? []).map((s) => ({
          from: [s.previousRect.x, s.previousRect.y, s.previousRect.width, s.previousRect.height].map(Math.round),
          node: s.node ? `${s.node.nodeName.toLowerCase()}${s.node.className ? `.${String(s.node.className).split(' ')[0]}` : ''}` : null,
          to: [s.currentRect.x, s.currentRect.y, s.currentRect.width, s.currentRect.height].map(Math.round),
        })),
        time: e.startTime,
        value: e.value,
      })
    }
  }).observe({ buffered: true, type: 'layout-shift' })
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) log.paints.push({ name: e.name, time: e.startTime })
  }).observe({ buffered: true, type: 'paint' })
  new PerformanceObserver((list) => {
    for (const e of list.getEntries()) log.paints.push({ name: 'lcp', size: e.size, tag: e.element?.tagName, time: e.startTime })
  }).observe({ buffered: true, type: 'largest-contentful-paint' })
  let last = ''
  const tick = () => {
    const root = document.getElementById('root')
    if (root) {
      const wrapper = root.querySelector(':scope > [data-static-shell]')
      const staticShown = !!wrapper && getComputedStyle(wrapper).display !== 'none'
      const dioxus = !!root.querySelector('[data-dioxus-id]')
      const headers = [...document.querySelectorAll('header')].filter((h) => h.getClientRects().length > 0)
      const header = headers[0]?.getBoundingClientRect()
      const state = `${staticShown ? 'static' : '-'} ${dioxus ? 'dioxus' : '-'} headers:${headers.length} h:${header ? Math.round(header.height) : 0} children:${root.childElementCount} editor:${!!document.querySelector('.cm-content')}`
      if (state !== last) {
        log.frames.push({ state, time: performance.now() })
        last = state
      }
    }
    requestAnimationFrame(tick)
  }
  requestAnimationFrame(tick)
}

const server = await startPagesServer(dist)
const browser = await chromium.launch({ args: [server.chromeFlag], channel: 'chromium' })
try {
  const context = await browser.newContext(MOBILE)
  const page = await context.newPage()
  await page.addInitScript(HOOKS)
  const cdp = await context.newCDPSession(page)
  await cdp.send('Network.enable')
  await cdp.send('Network.emulateNetworkConditions', {
    downloadThroughput: (SLOW_4G.downloadKbps * 1024) / 8,
    latency: SLOW_4G.latencyMs,
    offline: false,
    uploadThroughput: (SLOW_4G.uploadKbps * 1024) / 8,
  })
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: SLOW_4G.cpuSlowdown })
  const frames = []
  cdp.on('Page.screencastFrame', (f) => {
    frames.push({ data: f.data, epochMs: f.metadata.timestamp * 1000 })
    cdp.send('Page.screencastFrameAck', { sessionId: f.sessionId }).catch(() => {})
  })
  await cdp.send('Page.startScreencast', { everyNthFrame: 1, format: 'jpeg', maxHeight: 823, maxWidth: 412, quality: 85 })
  await page.goto(`${server.origin}${values.page}`, { waitUntil: 'commit' })
  const ready = await timeWhen(page, { selector: values.ready })
  await page.waitForTimeout(1500)
  await cdp.send('Page.stopScreencast')
  const snapshot = await page.evaluate(() => ({
    log: window.__log,
    origin: performance.timeOrigin,
    shells: document.querySelectorAll('[data-static-shell]').length,
  }))
  frames.forEach((f, i) => {
    const ms = Math.round(f.epochMs - snapshot.origin)
    writeFileSync(join(out, 'frames', `${String(i).padStart(4, '0')}-${ms}.jpg`), Buffer.from(f.data, 'base64'))
  })
  writeFileSync(
    join(out, 'log.json'),
    `${JSON.stringify({ frames: frames.map((f) => Math.round(f.epochMs - snapshot.origin)), log: snapshot.log, ready, staticShellsLeft: snapshot.shells }, null, 1)}\n`,
  )
  console.error(`ready ${Math.round(ready)} ms, ${frames.length} frames, ${snapshot.log.shifts.length} layout shifts, state changes: ${snapshot.log.frames.map((f) => `${Math.round(f.time)}: ${f.state}`).join(' | ')}`)
} finally {
  await browser.close()
  server.close()
}
