import { readFile } from 'node:fs/promises'

import { expect, type Page, test } from '@playwright/test'

import { test as fixtureTest } from './csp'
import { DIOXUS_ONLY } from './tags'

// The CSP fixture's own checks (docs/quality/gates.md → "CSP"). The Dioxus run
// resolves `@playwright/test` to the fixture (e2e/parity/csp.ts); the React
// run leaves these out by their tag.

test(`the app shell loads under the post-migration CSP ${DIOXUS_ONLY}`, async ({ page }) => {
  const response = await page.goto('/')
  expect(response?.headers()['content-security-policy']).toContain("script-src 'self' 'wasm-unsafe-eval'")
  await expect(page.locator('#app-shell')).toBeAttached()
})

// The stylesheet loads in the static head, so the first frame is styled (ADR-0034 §5);
// src/index.css's `#root` rule reaches the Dioxus mount element; and Tailwind scans the
// Rust sources: the shell's `isolate` appears nowhere in src/, so only that scan emits it.
// The served file is the committed one, byte for byte: dx minifying it would rewrite its
// `oklch()` colours (crates/ui/src/lib.rs).
test(`the app shell is styled by the stylesheet in the static head ${DIOXUS_ONLY}`, async ({ page }) => {
  const response = await page.goto('/')
  const head = /<head>([\s\S]*)<\/head>/.exec((await response?.text()) ?? '')?.[1] ?? ''
  expect(head.match(/<link rel="stylesheet"/g)).toHaveLength(1)
  const href = /<link rel="stylesheet" href="([^"]+)"/.exec(head)?.[1] ?? ''
  const served = await (await page.request.get(href)).text()
  expect(served).toBe(await readFile(new URL('../../crates/ui/assets/stylesheet.css', import.meta.url), 'utf8'))
  await expect(page.locator('#root > #app-shell')).toBeAttached()
  await expect(page.locator('#root')).toHaveCSS('display', 'flex')
  await expect(page.locator('#app-shell')).toHaveCSS('isolation', 'isolate')
})

/** Runs an inline script, and returns once the page has seen the violation (or after a
 * second without one). The fixture's listener runs first, so its report is on the wire
 * before this returns. */
const runInlineScript = (page: Page) =>
  page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        document.addEventListener('securitypolicyviolation', () => resolve(), { once: true })
        setTimeout(resolve, 1000)
        const script = document.createElement('script')
        script.textContent = 'void 0'
        document.head.append(script)
      }),
  )

// The must-fail check: an inline script is a violation, so the fixture must fail this test.
// Its body asserts nothing, so the fixture is the only thing that can fail it: if the CSP
// ever let the script run, or the fixture stopped reporting, the test would pass, and
// `test.fail()` would fail the run.
test(`the fixture fails a test that sees a violation ${DIOXUS_ONLY}`, async ({ page }) => {
  test.fail()
  await page.goto('/')
  await runInlineScript(page)
})

// The same, on a page of a context the test opens itself, as the screenshot tests do.
test(`the fixture fails a test that sees a violation in its own context ${DIOXUS_ONLY}`, async ({
  baseURL,
  browser,
}) => {
  test.fail()
  const context = await browser.newContext({ baseURL })
  const page = await context.newPage()
  await page.goto('/')
  await runInlineScript(page)
  await context.close()
})

// The same, for a violation inside a worker: it fires on the worker, not the page, so the
// page-level tests above would pass even if the fixture missed it. The server's own module
// worker (crates/gates/fixtures/csp/violating-worker.js) breaks the CSP with an `eval`,
// catches its own error and posts back that it is done, which is all this test waits for.
// It asserts nothing and throws nothing, so only the fixture can fail it; a worker that never
// starts ends the wait after a few seconds with no violation, and `test.fail()` fails the run.
test(`the fixture fails a test that sees a violation inside a worker ${DIOXUS_ONLY}`, async ({ page }) => {
  test.fail()
  await page.goto('/')
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        const worker = new Worker('/__csp-fixture/violating-worker.js', { type: 'module' })
        worker.addEventListener('message', () => resolve(), { once: true })
        setTimeout(resolve, 5000)
      }),
  )
})

// The worker test above would also pass if the page's own CSP had blocked the worker, since the
// page's violation fails it too. So this one proves where the report comes from: the worker's own
// violation is the only entry in the fixture's list, and is taken out so the fixture passes.
fixtureTest(`the fixture records a violation inside a worker ${DIOXUS_ONLY}`, async ({ cspViolations, page }) => {
  await page.goto('/')
  await page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        const worker = new Worker('/__csp-fixture/violating-worker.js', { type: 'module' })
        worker.addEventListener('message', () => resolve(), { once: true })
        setTimeout(resolve, 5000)
      }),
  )
  // The worker posts "done" a tenth of a second after the violation, but nothing orders the two
  // messages, so wait for the report.
  await expect.poll(() => cspViolations.length).toBe(1)
  expect(cspViolations[0]).toMatch(/^script-src blocked eval in the worker at .*violating-worker\.js$/)
  cspViolations.length = 0
})
