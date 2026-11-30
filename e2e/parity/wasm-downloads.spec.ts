import { cp, mkdtemp, readFile, rm } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

import { expect, type Page, test } from '@playwright/test'

import { stampBuild } from '../../scripts/dioxus/stamp-build'
import { PORTED } from './dioxus-journeys'

// The two-engine download test (docs/quality/gates.md → "CSP",
// docs/perf/wasm-early-fetch.md → The test): a Tool page starts its
// WebAssembly downloads before dx's loader has arrived, and each engine
// downloads each module once. The Dioxus run holds it in Chromium and WebKit,
// under the CSP fixture, so the inline script also has to run under the hash
// the CSP run serves.
//
// It runs over every ported Tool's page, so a port adds no spec. It also runs
// over a fixture page, which needs no ported Tool: the real stamper's page for
// one Tool, made from a copy of the build, and answered in place of that URL.
// The build itself never holds it. The app has no such Tool yet and goes home,
// but only after the main module has loaded.

const FIXTURE = 'hash-generator'
const FIXTURE_PATH = `/tools/${FIXTURE}/`
/** Long enough that an early request and the loader's own are in flight together. */
const HOLD_MS = 400
const MAIN = /^\/assets\/app_bg-dxh[0-9a-f]+\.wasm$/
const LOADER = /\/assets\/app-dxh[0-9a-f]+\.js$/

const hold = () => new Promise((resolve) => setTimeout(resolve, HOLD_MS))

/** dx's PascalCase for a Tool key, plus `Entry`, which names the Tool's module file. */
const entryOf = (key: string): string =>
  `${key.replace(/(^|-)([a-z0-9])/g, (_, __, first: string) => first.toUpperCase())}Entry`

/** The page the stamper writes for the fixture Tool, over a copy of the served build. */
const fixturePage = async (): Promise<string> => {
  const copy = await mkdtemp(join(tmpdir(), 'download-fixture-'))
  try {
    await cp(fileURLToPath(new URL('../../dist-dioxus', import.meta.url)), copy, { recursive: true })
    stampBuild(copy, [FIXTURE])
    return await readFile(join(copy, 'tools', FIXTURE, 'index.html'), 'utf8')
  } finally {
    await rm(copy, { force: true, recursive: true })
  }
}

/**
 * Answers the fixture's URL with its stamped page, under the headers the server
 * sends. `alsoEarly` is one more module for the page to fetch early.
 */
const serveFixture = async (page: Page, alsoEarly?: string): Promise<void> => {
  const stamped = await fixturePage()
  const body = alsoEarly
    ? stamped.replace(/<meta name="wasm-early-fetch" content="[^"]*(?=")/, (meta) => `${meta} ${alsoEarly}`)
    : stamped
  const csp = (await page.request.get('/')).headers()['content-security-policy'] ?? ''
  await page.route(
    (url) => url.pathname === FIXTURE_PATH,
    (route) =>
      route.fulfill({
        body,
        headers: { 'content-security-policy': csp, 'content-type': 'text/html; charset=utf-8' },
      }),
  )
}

/**
 * Loads `path` and says what it downloaded: each wasm module's request count,
 * and whether the main one was asked for before the loader arrived. Responses
 * are held, so both requests of a double download are in flight together and
 * neither can be answered from the other's cache entry; holding the loader
 * tells a download the page started from one the loader started.
 */
const download = async (page: Page, path: string, andRoute?: () => Promise<unknown>) => {
  const requests: Array<string> = []
  let loaderArrived = false
  let mainBeforeLoader = false
  page.on('request', (request) => {
    const { pathname } = new URL(request.url())
    if (!pathname.endsWith('.wasm')) return
    requests.push(pathname)
    if (MAIN.test(pathname) && !loaderArrived) mainBeforeLoader = true
  })
  await page.route(/\.wasm$/, async (route) => {
    await hold()
    await route.continue()
  })
  await page.route(LOADER, async (route) => {
    await hold()
    loaderArrived = true
    await route.continue()
  })
  // The last route added is asked first.
  await andRoute?.()

  await page.goto(path)
  // The app renders it, so the main module has run.
  await expect(page.locator('#app-shell')).toBeAttached()
  await page.waitForLoadState('networkidle')

  /** Read after any later request, too. */
  const counts = (): Record<string, number> =>
    Object.fromEntries([...new Set(requests)].map((url) => [url, requests.filter((other) => other === url).length]))
  const main = Object.keys(counts()).find((url) => MAIN.test(url)) ?? ''
  return { counts, main, mainBeforeLoader }
}

const onceEach = (counts: Record<string, number>) => Object.fromEntries(Object.keys(counts).map((url) => [url, 1]))

/**
 * Waits until the loader has asked for every module the page fetched early. A
 * count cannot show it: a module fetched early and never asked for is requested
 * once, too. The script puts the browser's own `fetch` back only when its last
 * early response is claimed. A page with no early fetch never replaced it, so
 * this says something only beside `mainBeforeLoader`.
 */
const expectAllClaimed = (page: Page): Promise<void> =>
  expect
    .poll(() => page.evaluate(() => Function.prototype.toString.call(window.fetch).includes('[native code]')), {
      message: 'the loader asked for every module fetched early',
    })
    .toBe(true)

test('the fixture Tool page downloads each module once, the main one before the loader arrives', async ({ page }) => {
  await serveFixture(page)

  const { counts, main, mainBeforeLoader } = await download(page, FIXTURE_PATH)

  expect(main, 'the main module was requested').not.toBe('')
  expect(mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  expect(counts()).toEqual(onceEach(counts()))
})

/** Answers the first request for the main module, the early one, with a 503, as a host's passing error would. */
const failFirstMain = async (page: Page): Promise<void> => {
  let failed = false
  await page.route(
    (url) => MAIN.test(url.pathname),
    async (route) => {
      if (failed) return route.fallback()
      failed = true
      await hold()
      await route.fulfill({ status: 503 })
    },
  )
}

// Without the early fetch, the loader makes its own request, later. So a failed
// early one must not be the answer it gets.
test('a failed early request is not handed to the loader, which makes its own', async ({ page }) => {
  await serveFixture(page)

  // `download` waits for the app to render.
  const { counts, main, mainBeforeLoader } = await download(page, FIXTURE_PATH, () => failFirstMain(page))

  expect(mainBeforeLoader, 'the request that failed was the early one').toBe(true)
  expect(counts()[main]).toBe(2)
})

// The two probes: each assertion of the first test can come out the other way.
test('the home page, with no early fetch, asks for the main module only after the loader', async ({ page }) => {
  const { main, mainBeforeLoader } = await download(page, '/')

  expect(main, 'the main module was requested').not.toBe('')
  expect(mainBeforeLoader).toBe(false)
})

test('a second download of a module is counted', async ({ page }) => {
  await serveFixture(page)
  const { counts, main } = await download(page, FIXTURE_PATH)

  await page.evaluate((url) => fetch(url).then((response) => response.arrayBuffer()), main)

  expect(counts()[main]).toBe(2)
})

/** What a ported Tool's page must do, on the page `download` loaded and what it saw. */
const judgeToolPage = async (
  page: Page,
  key: string,
  { counts, mainBeforeLoader }: Awaited<ReturnType<typeof download>>,
) => {
  const entry = entryOf(key)
  const ownModule = new RegExp(`/module_\\d+_${entry}-dxh`)
  expect(
    Object.keys(counts()).some((url) => ownModule.test(url)),
    `${entry}'s module was requested`,
  ).toBe(true)
  expect(mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  expect(counts()).toEqual(onceEach(counts()))
}

// The case a count cannot see: a Tool module fetched early and never used is requested once, too.
// The app has no such module, so no loader asks for it.
test("a Tool module fetched early that the loader never asks for fails a ported Tool's checks", async ({ page }) => {
  const unasked = `/assets/module_9999_${entryOf(FIXTURE)}-dxh0.wasm`
  await serveFixture(page, unasked)

  const seen = await download(page, FIXTURE_PATH, () =>
    page.route(
      (url) => url.pathname === unasked,
      (route) => route.fulfill({ body: '', contentType: 'application/wasm' }),
    ),
  )

  expect(seen.counts()[unasked], 'the page fetched it early').toBe(1)
  await expect(judgeToolPage(page, FIXTURE, seen)).rejects.toThrow('the loader asked for every module fetched early')
})

for (const key of PORTED) {
  test(`${key} downloads each module once, the main one before the loader arrives`, async ({ page }) => {
    await judgeToolPage(page, key, await download(page, `/tools/${key}/`))
  })
}
