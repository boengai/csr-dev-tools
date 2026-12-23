// What is on the wire, from the DevTools protocol, not Resource Timing: every request the browser sends and every chunk of
// body it receives, under the same throttle as trace-load.mjs. Used to look for the cause of the main module arriving
// 48 to 95 ms later in the shell build (docs/perf/prerendered-shell-prototype.md "The main module arrives later").
//   node docs/perf/runs/prerendered-shell/network-events.mjs <dist> <out.json> [--page /tools/json-formatter/] [--runs 3]
import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { page: { default: '/tools/json-formatter/', type: 'string' }, runs: { default: '3', type: 'string' } },
})
const [dist, out] = positionals
const { startPagesServer } = await import(pathToFileURL(resolve('e2e/perf/pages-server.ts')).href)
const { SLOW_4G } = await import(pathToFileURL(resolve('e2e/perf/throttle.ts')).href)
const { MOBILE } = await import(pathToFileURL(resolve('e2e/perf/dom.ts')).href)
const server = await startPagesServer(dist)
const browser = await chromium.launch({ args: [server.chromeFlag], channel: 'chromium' })
const runs = []
try {
  for (let i = 0; i < Number(values.runs); i++) {
    const context = await browser.newContext(MOBILE)
    const page = await context.newPage()
    const cdp = await context.newCDPSession(page)
    await cdp.send('Network.enable')
    await cdp.send('Network.emulateNetworkConditions', {
      downloadThroughput: (SLOW_4G.downloadKbps * 1024) / 8,
      latency: SLOW_4G.latencyMs,
      offline: false,
      uploadThroughput: (SLOW_4G.uploadKbps * 1024) / 8,
    })
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: SLOW_4G.cpuSlowdown })
    const requests = new Map()
    let t0 = null
    const rel = (ts) => Math.round((ts - t0) * 1000)
    cdp.on('Network.requestWillBeSent', (e) => {
      t0 ??= e.timestamp
      requests.set(e.requestId, { chunks: [], priority: e.request.initialPriority, sent: rel(e.timestamp), type: e.type, url: e.request.url.replace(/^https:\/\/localhost:\d+/, '') })
    })
    cdp.on('Network.dataReceived', (e) => requests.get(e.requestId)?.chunks.push([rel(e.timestamp), e.dataLength]))
    cdp.on('Network.loadingFinished', (e) => {
      const r = requests.get(e.requestId)
      if (r) Object.assign(r, { encoded: e.encodedDataLength, finished: rel(e.timestamp) })
    })
    await page.goto(`${server.origin}${values.page}`, { waitUntil: 'commit' })
    await page.waitForTimeout(6000)
    const summary = [...requests.values()].map((r) => ({
      bytes: r.chunks.reduce((n, c) => n + c[1], 0),
      encoded: r.encoded,
      finished: r.finished,
      firstChunk: r.chunks[0]?.[0],
      priority: r.priority,
      sent: r.sent,
      type: r.type,
      url: r.url.slice(0, 110),
    }))
    // The main module's cumulative bytes by 100 ms, to see where its slope bends.
    const wasm = [...requests.values()].find((r) => /app_bg/.test(r.url))
    let total = 0
    const curve = {}
    for (const [t, n] of wasm?.chunks ?? []) {
      total += n
      curve[Math.floor(t / 100) * 100] = total
    }
    runs.push({ curve, summary })
    await context.close()
  }
} finally {
  await browser.close()
  server.close()
}
writeFileSync(out, `${JSON.stringify(runs, null, 1)}\n`)
