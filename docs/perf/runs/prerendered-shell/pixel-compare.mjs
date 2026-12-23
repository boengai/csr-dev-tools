// Do the static shell and Dioxus's own first render line up pixel for pixel?
//   node docs/perf/runs/prerendered-shell/pixel-compare.mjs <base-dist> <shell-dist> <out-dir> [--page /tools/json-formatter/]
//
// Three states of the loading page, at two viewports (mobile 412x823 at 1.75x, desktop 1280x800 at 1x), each a screenshot
// of the whole viewport:
//   A. base build, Dioxus running, the Tool's module held back so the page stays in the loading state;
//   B. shell build, the main module and app.js refused, so only the static markup is on screen;
//   C. shell build, Dioxus running, the Tool's module held back (after the hand-over).
// A against B says whether the static markup is what Dioxus paints. A against C says whether the hand-over leaves
// anything behind. Fonts and the loading emoji are replaced the same way in all three (Google Fonts refused, so every
// run uses the fallback face; the emoji request answered with a transparent GIF), and a request held back is simply
// never answered. The images are compared in a Chromium page with a canvas: every channel of every pixel.
import { mkdirSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { parseArgs } from 'node:util'

import { chromium } from '@playwright/test'

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { page: { default: '/tools/json-formatter/', type: 'string' } },
})
const [baseDist, shellDist, out] = positionals
mkdirSync(out, { recursive: true })
const { startPagesServer } = await import(pathToFileURL(resolve('e2e/perf/pages-server.ts')).href)
const GIF = Buffer.from('R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7', 'base64')
const VIEWPORTS = {
  desktop: { deviceScaleFactor: 1, hasTouch: false, isMobile: false, viewport: { height: 800, width: 1280 } },
  mobile: { deviceScaleFactor: 1.75, hasTouch: true, isMobile: true, viewport: { height: 823, width: 412 } },
}

const shoot = async (browser, dist, state, viewport) => {
  const server = await startPagesServer(dist)
  const context = await browser.newContext({ ...VIEWPORTS[viewport], ignoreHTTPSErrors: true })
  const page = await context.newPage()
  try {
    await page.route(/fonts\.(googleapis|gstatic)\.com\/(?!s\/e\/)/, (route) => route.abort())
    await page.route(/fonts\.gstatic\.com\/s\/e\//, (route) => route.fulfill({ body: GIF, contentType: 'image/gif' }))
    // The Tool's module and its editor bridge: never answered.
    await page.route(/module_\d+_JsonFormatterEntry|bridge-codemirror/, () => {})
    if (state === 'static') await page.route(/\/assets\/(app_bg|app-).*\.(wasm|js)$/, (route) => route.abort())
    await page.goto(`${server.origin}${values.page}`, { waitUntil: 'load' })
    if (state === 'static') {
      await page.waitForTimeout(1500)
    } else {
      // Dioxus's own nodes are in: #root has a <header> that is not the static shell's.
      await page.waitForFunction(() => document.querySelectorAll('#root header').length >= 1 && !!document.querySelector('#root [data-dioxus-id]'))
      await page.waitForTimeout(1500)
    }
    const facts = await page.evaluate(() => {
      const root = document.getElementById('root')
      return {
        rootChildren: [...root.children].map((c) => `${c.tagName.toLowerCase()}${c.hasAttribute('data-static-shell') ? '[static]' : ''}:${getComputedStyle(c).display}`),
        visibleHeaders: [...document.querySelectorAll('header')].filter((h) => h.getClientRects().length > 0).length,
        visibleMains: [...document.querySelectorAll('main')].filter((h) => h.getClientRects().length > 0).length,
        ids: [...document.querySelectorAll('[id]')].map((e) => e.id).filter((id, i, all) => all.indexOf(id) !== i),
        scroll: [document.documentElement.scrollWidth, document.documentElement.scrollHeight],
      }
    })
    const png = await page.screenshot()
    writeFileSync(join(out, `${state}-${viewport}.png`), png)
    return { facts, png }
  } finally {
    await context.close()
    server.close()
  }
}

const browser = await chromium.launch({ channel: 'chromium' })
const result = {}
try {
  const diffPage = await (await browser.newContext()).newPage()
  await diffPage.setContent('<canvas id="a"></canvas><canvas id="b"></canvas>')
  const diff = async (a, b) =>
    diffPage.evaluate(
      async ([x, y]) => {
        const load = (b64) =>
          new Promise((ok) => {
            const img = new Image()
            img.onload = () => ok(img)
            img.src = `data:image/png;base64,${b64}`
          })
        const [ia, ib] = await Promise.all([load(x), load(y)])
        if (ia.width !== ib.width || ia.height !== ib.height) return { sizeA: [ia.width, ia.height], sizeB: [ib.width, ib.height], differing: -1 }
        const data = (img, id) => {
          const c = document.getElementById(id)
          c.width = img.width
          c.height = img.height
          const g = c.getContext('2d')
          g.drawImage(img, 0, 0)
          return g.getImageData(0, 0, img.width, img.height).data
        }
        const da = data(ia, 'a')
        const db = data(ib, 'b')
        let differing = 0
        let maxChannel = 0
        let box = null
        for (let i = 0; i < da.length; i += 4) {
          const d = Math.max(Math.abs(da[i] - db[i]), Math.abs(da[i + 1] - db[i + 1]), Math.abs(da[i + 2] - db[i + 2]), Math.abs(da[i + 3] - db[i + 3]))
          if (d > 0) {
            differing++
            maxChannel = Math.max(maxChannel, d)
            const p = i / 4
            const px = p % ia.width
            const py = Math.floor(p / ia.width)
            box = box ? [Math.min(box[0], px), Math.min(box[1], py), Math.max(box[2], px), Math.max(box[3], py)] : [px, py, px, py]
          }
        }
        return { differing, maxChannel, box, pixels: ia.width * ia.height, size: [ia.width, ia.height] }
      },
      [a.toString('base64'), b.toString('base64')],
    )
  for (const viewport of Object.keys(VIEWPORTS)) {
    const A = await shoot(browser, baseDist, 'base-dioxus', viewport)
    const B = await shoot(browser, shellDist, 'static', viewport)
    const C = await shoot(browser, shellDist, 'shell-dioxus', viewport)
    result[viewport] = {
      'A base (Dioxus) vs B static shell': await diff(A.png, B.png),
      'A base (Dioxus) vs C shell build after hand-over': await diff(A.png, C.png),
      facts: { A: A.facts, B: B.facts, C: C.facts },
    }
  }
} finally {
  await browser.close()
}
writeFileSync(join(out, 'pixel-compare.json'), `${JSON.stringify(result, null, 1)}\n`)
console.log(JSON.stringify(result, null, 1))
