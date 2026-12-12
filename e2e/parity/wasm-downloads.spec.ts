import { cp, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

import { expect, type Page, test } from '@playwright/test'

import { stampBuild } from '../../scripts/dioxus/stamp-build'
import { PORTED } from './dioxus-journeys'

// The two-engine download test (docs/quality/gates.md → "CSP",
// docs/perf/wasm-early-fetch.md → The test): a Tool page starts its main
// module before dx's loader has arrived, the modules and the CodeMirror bridge
// that follow it once the main module's body is in, and each engine downloads
// each of them once. The Dioxus run holds it in Chromium and WebKit, under the
// CSP fixture, so the inline script also has to run under the hash the CSP run
// serves.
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
/** What the test counts and holds: every module, and the bridge. */
const HELD = /\.wasm$|\/bridge-codemirror(?:-lang)?-dxh[0-9a-f]+\.js$/
const LOADER_HOLD_MS = 3000

const hold = () => new Promise((resolve) => setTimeout(resolve, HOLD_MS))

/** dx's PascalCase for a Tool key, plus `Entry`, which names the Tool's module file. */
const entryOf = (key: string): string =>
  `${key.replace(/(^|-)([a-z0-9])/g, (_, __, first: string) => first.toUpperCase())}Entry`

/** The page the stamper writes for the fixture Tool, over a copy of the served build. */
const fixturePage = async (): Promise<string> => {
  const copy = await mkdtemp(join(tmpdir(), 'download-fixture-'))
  try {
    await cp(fileURLToPath(new URL('../../dist-dioxus', import.meta.url)), copy, { recursive: true })
    // The stamper starts from dx's page and adds an early fetch of its own. The served build's home
    // page has one already once the stamper gives it one, and a second would make every request twice.
    const home = join(copy, 'index.html')
    await writeFile(
      home,
      (await readFile(home, 'utf8')).replace(/<meta name="wasm-early-fetch"[^>]*><script>[\s\S]*?<\/script>/, ''),
    )
    stampBuild(copy, [FIXTURE])
    return await readFile(join(copy, 'tools', FIXTURE, 'index.html'), 'utf8')
  } finally {
    await rm(copy, { force: true, recursive: true })
  }
}

/**
 * Answers the fixture's URL with its stamped page, under the headers the server
 * sends. `alsoEarly` is one more module for the page to fetch early, and
 * `rewrite` changes the page first.
 */
const serveFixture = async (
  page: Page,
  { alsoEarly, rewrite }: { alsoEarly?: string; rewrite?: (html: string) => string } = {},
): Promise<void> => {
  const stamped = await fixturePage()
  const named = alsoEarly
    ? stamped.replace(/<meta name="wasm-early-fetch" content="[^"]*(?=")/, (meta) => `${meta} ${alsoEarly}`)
    : stamped
  const body = rewrite ? rewrite(named) : named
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
 * Loads `path` and says what it downloaded: each module's and bridge's request
 * count, the responses that were not OK, when each was first requested, whether the main module was asked for
 * before the loader arrived, and when it answered. Responses are held, so both
 * requests of a double download are in flight together and neither can be
 * answered from the other's cache entry; holding the loader tells a download
 * the page started from one the loader started.
 */
const download = async (
  page: Page,
  path: string,
  { andRoute, loaderHoldMs = HOLD_MS }: { andRoute?: () => Promise<unknown>; loaderHoldMs?: number } = {},
) => {
  const requests: Array<string> = []
  const firstAt: Record<string, number> = {}
  let loaderArrived = false
  let mainBeforeLoader = false
  const notOk: Array<string> = []
  let mainAnsweredAt = Number.POSITIVE_INFINITY
  let loaderArrivedAt = Number.POSITIVE_INFINITY
  page.on('request', (request) => {
    const { pathname } = new URL(request.url())
    if (!HELD.test(pathname)) return
    requests.push(pathname)
    firstAt[pathname] ??= Date.now()
    if (MAIN.test(pathname) && !loaderArrived) mainBeforeLoader = true
  })
  page.on('response', (response) => {
    const { pathname } = new URL(response.url())
    if (MAIN.test(pathname)) mainAnsweredAt = Math.min(mainAnsweredAt, Date.now())
    if (HELD.test(pathname) && !response.ok()) notOk.push(`${response.status()} ${pathname}`)
  })
  await page.route(HELD, async (route) => {
    await hold()
    await route.continue()
  })
  await page.route(LOADER, async (route) => {
    await new Promise((resolve) => setTimeout(resolve, loaderHoldMs))
    loaderArrived = true
    loaderArrivedAt = Math.min(loaderArrivedAt, Date.now())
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
  return {
    counts,
    firstAt,
    loaderArrivedAt: () => loaderArrivedAt,
    main,
    mainAnsweredAt: () => mainAnsweredAt,
    mainBeforeLoader,
    notOk: () => notOk,
  }
}

const onceEach = (counts: Record<string, number>) => Object.fromEntries(Object.keys(counts).map((url) => [url, 1]))

/**
 * Each module and bridge was requested once, and that request was answered OK: a request that got a
 * 503 is no download, though it is counted once, and a module the loader then never gets fails the page.
 */
const expectEachOnce = ({ counts, notOk }: Pick<Awaited<ReturnType<typeof download>>, 'counts' | 'notOk'>) => {
  expect(counts()).toEqual(onceEach(counts()))
  expect(notOk(), 'every request that was counted was answered with an OK status').toEqual([])
}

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

  const seen = await download(page, FIXTURE_PATH)

  expect(seen.main, 'the main module was requested').not.toBe('')
  expect(seen.mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  expectEachOnce(seen)
})

/** The Tool's own module, which the fixture's page names for after the main one. */
const FIXTURE_MODULE = new RegExp(`/module_\\d+_${entryOf(FIXTURE)}-dxh[0-9a-f]+\\.wasm$`)

/** When each module that is not the main one was first requested, and whether that was before the loader came. */
const followers = (seen: Awaited<ReturnType<typeof download>>) =>
  Object.entries(seen.firstAt).filter(([url]) => !MAIN.test(url))

// The loader is held for three seconds, so the app cannot ask for anything in that time: a module
// requested then was requested by the page's own script, and it was after the main module's answer.
test('the modules after the main one are requested by the page once the main module has answered', async ({ page }) => {
  await serveFixture(page)

  const seen = await download(page, FIXTURE_PATH, { loaderHoldMs: LOADER_HOLD_MS })

  const module = followers(seen).find(([url]) => FIXTURE_MODULE.test(url))
  expect(module, "the Tool's module was requested").toBeDefined()
  expect(module?.[1], 'after the main module answered').toBeGreaterThanOrEqual(seen.mainAnsweredAt())
})

// The probe: the same page with the Tool's module first in the meta, which is started at once.
test("a page that starts the Tool's module first requests it before the main module has answered", async ({ page }) => {
  await serveFixture(page, {
    rewrite: (html) =>
      html.replace(
        /(<meta name="wasm-early-fetch" content=")([^ "]*)( ?)([^"]*)(" data-size="\d+")(?: data-later="([^"]*)")?/,
        (_, open: string, main: string, __: string, ___: string, close: string, later = '') =>
          `${open}${later} ${main}${close}`,
      ),
  })

  const seen = await download(page, FIXTURE_PATH, { loaderHoldMs: LOADER_HOLD_MS })

  const module = followers(seen).find(([url]) => FIXTURE_MODULE.test(url))
  expect(module, "the Tool's module was requested").toBeDefined()
  expect(module?.[1]).toBeLessThan(seen.mainAnsweredAt())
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
  const { counts, main, mainBeforeLoader } = await download(page, FIXTURE_PATH, {
    andRoute: () => failFirstMain(page),
  })

  expect(mainBeforeLoader, 'the request that failed was the early one').toBe(true)
  expect(counts()[main]).toBe(2)
})

// The two probes: each assertion of the first test can come out the other way.
test('a page with no early fetch asks for the main module only after the loader', async ({ page }) => {
  await serveFixture(page, {
    rewrite: (html) => html.replace(/<meta name="wasm-early-fetch"[^>]*><script>[\s\S]*?<\/script>/, ''),
  })

  const { main, mainBeforeLoader } = await download(page, FIXTURE_PATH)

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
const judgeToolPage = async (page: Page, key: string, seen: Awaited<ReturnType<typeof download>>) => {
  const { counts, mainBeforeLoader } = seen
  const entry = entryOf(key)
  const ownModule = new RegExp(`/module_\\d+_${entry}-dxh`)
  expect(
    Object.keys(counts()).some((url) => ownModule.test(url)),
    `${entry}'s module was requested`,
  ).toBe(true)
  expect(mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  // That counts the CodeMirror bridge too: the page fetches it early and the app then imports it.
  expectEachOnce(seen)
}

// The case a count cannot see: a Tool module fetched early and never used is requested once, too.
// The app has no such module, so no loader asks for it.
test("a Tool module fetched early that the loader never asks for fails a ported Tool's checks", async ({ page }) => {
  const unasked = `/assets/module_9999_${entryOf(FIXTURE)}-dxh0.wasm`
  await serveFixture(page, { alsoEarly: unasked })

  const seen = await download(page, FIXTURE_PATH, {
    andRoute: () =>
      page.route(
        (url) => url.pathname === unasked,
        (route) => route.fulfill({ body: '', contentType: 'application/wasm' }),
      ),
  })

  expect(seen.counts()[unasked], 'the page fetched it early').toBe(1)
  await expect(judgeToolPage(page, FIXTURE, seen)).rejects.toThrow('the loader asked for every module fetched early')
})

// `data-skip-when-stored`: a visitor with a saved dashboard layout may show other Tools than the
// defaults, so the module the stamper names under `data-skip` (the home page's combined widgets
// module) is not fetched for them early. The fixture page holds the attributes with a module the
// app never asks for, so each case reads the script alone.
const SKIPPED = `/assets/module_9998_${entryOf(FIXTURE)}-dxh0.wasm`

/**
 * The fixture page naming `SKIPPED` in `data-later`, as the stamper names the module over the default
 * widgets, and skipped for a visitor with a value saved under `feature_layout`.
 */
const serveSkippable = async (page: Page): Promise<void> => {
  await serveFixture(page, {
    rewrite: (html) => {
      const named = html.includes(' data-later="')
        ? html.replace(' data-later="', ` data-later="${SKIPPED} `)
        : html.replace('<meta name="wasm-early-fetch"', `<meta name="wasm-early-fetch" data-later="${SKIPPED}"`)
      return named.replace(
        '<meta name="wasm-early-fetch"',
        `<meta name="wasm-early-fetch" data-skip-when-stored="feature_layout" data-skip="${SKIPPED}"`,
      )
    },
  })
}

const answerSkipped = (page: Page) =>
  page.route(
    (url) => url.pathname === SKIPPED,
    (route) => route.fulfill({ body: '', contentType: 'application/wasm' }),
  )

test('a page with a saved layout leaves the module it may skip alone, and fetches the rest early', async ({ page }) => {
  await serveSkippable(page)
  await page.addInitScript(() => localStorage.setItem('feature_layout', '{}'))

  const seen = await download(page, FIXTURE_PATH, { andRoute: () => answerSkipped(page) })

  expect(seen.counts()[SKIPPED], 'the module it may skip was not requested').toBeUndefined()
  expect(seen.mainBeforeLoader, 'the main module was still requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  expectEachOnce(seen)
})

// The probe: the same page for a first-time visitor fetches it early, once.
test('a page with no saved layout fetches the module it may skip, once', async ({ page }) => {
  await serveSkippable(page)

  const seen = await download(page, FIXTURE_PATH, { andRoute: () => answerSkipped(page) })

  expect(seen.counts()[SKIPPED]).toBe(1)
})

// A request answered with an error is counted once, but it is no download: a Tool module that gets a
// 503 the one time it is asked for must fail the check, not pass it as downloaded once.
test('a module requested once and answered with a 503 fails the each-module-once check', async ({ page }) => {
  await serveSkippable(page)

  const seen = await download(page, FIXTURE_PATH, {
    andRoute: () =>
      page.route(
        (url) => url.pathname === SKIPPED,
        (route) => route.fulfill({ status: 503 }),
      ),
  })

  expect(seen.counts()[SKIPPED], 'the page fetched it early, once').toBe(1)
  expect(() => expectEachOnce(seen)).toThrow('every request that was counted was answered with an OK status')
})

// Only a module that comes after the main one can be skipped: naming the main module under
// `data-skip` leaves it fetched, and early.
test('a page that names the main module under data-skip still starts it before the loader', async ({ page }) => {
  await serveFixture(page, {
    rewrite: (html) => {
      const main = /<meta name="wasm-early-fetch" content="([^ "]+)/.exec(html)?.[1] ?? ''
      return html.replace(
        '<meta name="wasm-early-fetch"',
        `<meta name="wasm-early-fetch" data-skip-when-stored="feature_layout" data-skip="${main}"`,
      )
    },
  })
  await page.addInitScript(() => localStorage.setItem('feature_layout', '{}'))

  const seen = await download(page, FIXTURE_PATH)

  expect(seen.mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  await expectAllClaimed(page)
  expectEachOnce(seen)
})

// Storage that cannot be read is no saved layout: the page must not lose its early fetch to it.
test('a page whose storage cannot be read fetches the module it may skip', async ({ page }) => {
  await serveSkippable(page)
  await page.addInitScript(() => {
    Storage.prototype.getItem = () => {
      throw new Error('storage is blocked')
    }
  })

  const seen = await download(page, FIXTURE_PATH, { andRoute: () => answerSkipped(page) })

  expect(seen.counts()[SKIPPED]).toBe(1)
})

for (const key of PORTED) {
  test(`${key} downloads each module once, the main one before the loader arrives`, async ({ page }) => {
    await judgeToolPage(page, key, await download(page, `/tools/${key}/`))
  })
}

// The home page fetches nothing early until the stamper gives it a meta, and is judged from then on.
test('the home page starts the main module before the loader, and the dashboard and its widgets after the main one', async ({
  page,
}) => {
  const stamped = (await (await page.request.get('/')).text()).includes('name="wasm-early-fetch"')
  test.skip(!stamped, 'the home page has no early fetch yet')

  const seen = await download(page, '/', { loaderHoldMs: LOADER_HOLD_MS })

  expect(seen.mainBeforeLoader, 'the main module was requested before the loader arrived').toBe(true)
  const dashboard = Object.entries(seen.firstAt).find(([url]) => /\/module_\d+_DashboardEntry-dxh/.test(url))
  expect(dashboard, "the dashboard's module was requested").toBeDefined()
  expect(dashboard?.[1], 'before the loader arrived').toBeLessThan(seen.loaderArrivedAt())
  expect(dashboard?.[1], 'after the main module answered').toBeGreaterThanOrEqual(seen.mainAnsweredAt())
  await expectAllClaimed(page)
  expectEachOnce(seen)
})

// The home page's one module over the six default widgets (crates/bundles/home-widgets): a first
// visit starts it with the page, after the main module, as the dashboard's. A saved layout does not
// start it, and a layout that still shows three of the six asks for it when the dashboard does.
const WIDGETS_MODULE = /\/module_\d+_HomeWidgetsEntry-dxh[0-9a-f]+\.wasm$/
const SHARED = { 0: 'json-formatter', 1: 'uuid-generator', 2: 'base64-codec', 3: null, 4: null, 5: null }
const OTHERS = { 0: 'hash-generator', 1: 'url-parser', 2: null, 3: null, 4: null, 5: null }

/** A saved dashboard layout (`feature_layout`, version 2) before the page's own scripts run. */
const saveLayout = async (page: Page, value: Record<number, string | null>): Promise<void> => {
  await page.addInitScript(
    (layout: string) => localStorage.setItem('feature_layout', layout),
    JSON.stringify({ state: { value }, version: 2 }),
  )
}

const widgetsModule = (seen: Awaited<ReturnType<typeof download>>) =>
  Object.entries(seen.firstAt).find(([url]) => WIDGETS_MODULE.test(url))

const dashboardModule = (seen: Awaited<ReturnType<typeof download>>) =>
  Object.entries(seen.firstAt).find(([url]) => /\/module_\d+_DashboardEntry-dxh/.test(url))

/** Skips the case unless the build ships the module: a build that does must have a home page that names it. */
const skipUnlessBuildHasWidgets = async (): Promise<void> => {
  const assets = await readdir(fileURLToPath(new URL('../../dist-dioxus/assets', import.meta.url)))
  test.skip(
    !assets.some((file) => /^module_\d+_HomeWidgetsEntry-dxh[0-9a-f]+\.wasm$/.test(file)),
    'the build has no module over the default widgets',
  )
}

test('the home page starts the default widgets module with the page, after the main module, for a first visit', async ({
  page,
}) => {
  await skipUnlessBuildHasWidgets()

  const seen = await download(page, '/', { loaderHoldMs: LOADER_HOLD_MS })

  const module = widgetsModule(seen)
  expect(module, 'the default widgets module was requested').toBeDefined()
  expect(module?.[1], 'before the loader arrived').toBeLessThan(seen.loaderArrivedAt())
  expect(module?.[1], 'after the main module answered').toBeGreaterThanOrEqual(seen.mainAnsweredAt())
  expectEachOnce(seen)
})

test('the home page does not download the default widgets module for a layout of other Tools', async ({ page }) => {
  await skipUnlessBuildHasWidgets()
  await saveLayout(page, OTHERS)

  const seen = await download(page, '/', { loaderHoldMs: LOADER_HOLD_MS })

  // What the page starts early is still started: the dashboard's module, before the loader.
  expect(dashboardModule(seen)?.[1], "the dashboard's module was started before the loader").toBeLessThan(
    seen.loaderArrivedAt(),
  )
  expect(widgetsModule(seen), 'no widget of it is open').toBeUndefined()
  expectEachOnce(seen)
})

test('the home page downloads the default widgets module once for a layout of three of its Tools, when the dashboard asks', async ({
  page,
}) => {
  await skipUnlessBuildHasWidgets()
  await saveLayout(page, SHARED)

  // The loader is held, so a module requested before it arrived was the page's own early fetch.
  const seen = await download(page, '/', { loaderHoldMs: LOADER_HOLD_MS })

  expect(dashboardModule(seen)?.[1], "the dashboard's module was started before the loader").toBeLessThan(
    seen.loaderArrivedAt(),
  )
  const module = widgetsModule(seen)
  expect(module, 'the dashboard asked for it').toBeDefined()
  expect(module?.[1], 'the page did not start it').toBeGreaterThanOrEqual(seen.loaderArrivedAt())
  // The saved layout was read: its three Tools come from the shared module, not their own.
  expect(
    Object.keys(seen.counts()).filter((url) => /_(JsonFormatter|UuidGenerator|Base64Codec)Entry-/.test(url)),
  ).toEqual([])
  expectEachOnce(seen)
})
