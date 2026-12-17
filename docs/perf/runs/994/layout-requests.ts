// What the home page downloads for a saved layout: every `.wasm` and bridge request until
// the six widgets show their headings, with the response sizes on the wire (brotli).
// Prototype for #994. Usage: node docs/perf/runs/994/layout-requests.ts <dist> '<json or "none">'
// The layout is the array of six Tool keys (null for a closed widget) written under
// `feature_layout` the way persist's `Layout` stores it (`{state: {value: {position: key}}, version: 2}`).
import { chromium } from '@playwright/test'

import { startPagesServer } from '../../../../e2e/perf/pages-server.ts'

const [dist, spec] = process.argv.slice(2)
if (!dist || !spec) throw new Error('usage: layout-requests.ts <dist> <json array of six keys | none>')

const server = await startPagesServer(dist)
const browser = await chromium.launch({ args: [server.chromeFlag], channel: 'chromium' })
const context = await browser.newContext({ viewport: { height: 823, width: 412 } })
const page = await context.newPage()
const errors: Array<string> = []
page.on('pageerror', (e) => errors.push(`pageerror: ${e.message}`))
page.on('console', (m) => (m.type() === 'error' || m.type() === 'warning') && errors.push(`${m.type()}: ${m.text()}`))
const requests: Array<{ bytes: number; url: string }> = []
page.on('response', async (response) => {
  const url = new URL(response.url())
  if (!/\.(wasm|js)$/.test(url.pathname) || !url.pathname.startsWith('/assets/')) return
  const length = Number(response.headers()['content-length'] ?? 0)
  requests.push({ bytes: length, url: url.pathname.replace('/assets/', '') })
})

if (spec !== 'none') {
  const keys: Array<string | null> = JSON.parse(spec)
  const slots = Object.fromEntries(keys.map((key, i) => [String(i), key]))
  // Written as the app's own store would, so the first visit already has a saved layout.
  await page.addInitScript(
    ({ slots }) => {
      if (localStorage.getItem('feature_layout') === null)
        localStorage.setItem('feature_layout', JSON.stringify({ state: { value: slots }, version: 2 }))
    },
    { slots },
  )
}
await page.goto(`${server.origin}/`, { waitUntil: 'commit' })
const opened = keys_open(spec)
await page.waitForFunction(
  (count) => document.querySelectorAll('[data-testid="dashboard-widget"] h3').length >= count,
  opened,
  { timeout: 60_000 },
)
await page.waitForLoadState('networkidle')
const stored = await page.evaluate(() => localStorage.getItem('feature_layout'))
console.log(JSON.stringify({ errors, headings: await page.locator('[data-testid="dashboard-widget"] h3').allTextContents(), requests, stored }, null, 1))
await browser.close()
server.close()

function keys_open(spec: string): number {
  return spec === 'none' ? 6 : (JSON.parse(spec) as Array<string | null>).filter(Boolean).length
}
