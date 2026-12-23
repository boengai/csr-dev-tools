// Captures the shell markup of one Tool page: #root's innerHTML at the first frame after Dioxus has rendered the shell
// and before the Tool's own module has filled the Tool surface.
//   node docs/perf/runs/prerendered-shell/capture-shell.mjs <dist> <out.html> [--page /tools/json-formatter/] [--width 412] [--height 823]
// Serves <dist> through the harness's model of Cloudflare Pages (e2e/perf/pages-server.ts), under SLOW_4G, and takes the
// snapshot from a MutationObserver callback that sees the first child of #root (a microtask after Dioxus's edit batch),
// so no later render can be in it. The Tool surface must not hold the editor (`.cm-content`) yet.
import { writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: {
    height: { default: '823', type: 'string' },
    page: { default: '/tools/json-formatter/', type: 'string' },
    width: { default: '412', type: 'string' },
  },
})
const [dist, out] = positionals
const { startPagesServer } = await import(pathToFileURL(resolve('e2e/perf/pages-server.ts')).href)
const { SLOW_4G } = await import(pathToFileURL(resolve('e2e/perf/throttle.ts')).href)
const server = await startPagesServer(dist)
const browser = await chromium.launch({ args: [server.chromeFlag], channel: 'chromium' })
try {
  const context = await browser.newContext({
    deviceScaleFactor: 1.75,
    hasTouch: true,
    isMobile: true,
    viewport: { height: Number(values.height), width: Number(values.width) },
  })
  const page = await context.newPage()
  // A throttled network keeps the Tool's module away long enough for the snapshot to be the loading state.
  const cdp = await context.newCDPSession(page)
  await cdp.send('Network.enable')
  await cdp.send('Network.emulateNetworkConditions', {
    downloadThroughput: (SLOW_4G.downloadKbps * 1024) / 8,
    latency: 50,
    offline: false,
    uploadThroughput: (SLOW_4G.uploadKbps * 1024) / 8,
  })
  await page.addInitScript(() => {
    const done = () => {
      const root = document.getElementById('root')
      if (!root || !root.firstChild || window.__shell) return
      window.__shell = {
        at: performance.now(),
        editor: !!document.querySelector('.cm-content'),
        html: root.innerHTML,
        rootAttrs: [...root.attributes].map((a) => `${a.name}=${a.value}`),
      }
    }
    new MutationObserver(done).observe(document, { childList: true, subtree: true })
  })
  await page.goto(`${server.origin}${values.page}`, { waitUntil: 'commit' })
  await page.waitForFunction(() => window.__shell, null, { polling: 50, timeout: 60000 })
  const shell = await page.evaluate(() => window.__shell)
  console.error(
    `captured at ${Math.round(shell.at)} ms, ${shell.html.length} chars, editor present: ${shell.editor}, root attrs: ${shell.rootAttrs}`,
  )
  writeFileSync(out, shell.html)
} finally {
  await browser.close()
  server.close()
}
