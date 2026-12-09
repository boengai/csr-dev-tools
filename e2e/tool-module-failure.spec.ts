import { expect, type Page, type Route, test } from '@playwright/test'

import { parityHasHome, parityToolFilter } from './parity/tools'

/**
 * The URL Parser's module, as each build requests it: React's `lazy()` import
 * (its source module under Vite's dev server, its route chunk in a build), and
 * the Dioxus build's wasm-split module (`module_0_UrlParserEntry-*.wasm`).
 */
const URL_PARSER_MODULE = /UrlParser/

const CRASH = 'Something went wrong!'

/** The two ways the download fails: no answer, and a host that no longer has the file. */
const FAILURES: ReadonlyArray<readonly [string, (route: Route) => Promise<void>]> = [
  ['the request is aborted', (route) => route.abort()],
  ['the host answers 404', (route) => route.fulfill({ status: 404 })],
]

/**
 * Goes to `path` inside the running app, as a link would, without loading a
 * new document: both routers follow the history entry on `popstate`. A
 * document load would start a fresh app, which shows no crash whatever the
 * router does with one.
 */
const navigateInApp = async (page: Page, path: string): Promise<void> => {
  await page.evaluate((to) => {
    window.history.pushState(window.history.state, '', to)
    window.dispatchEvent(new PopStateEvent('popstate', { state: window.history.state }))
  }, path)
}

/** The screen has settled: no crash, and no flying saucer still loading a page. */
const expectSettled = async (page: Page): Promise<void> => {
  await expect(page.getByRole('main')).toBeVisible()
  await expect(page.getByRole('img', { name: 'flying-saucer' })).toHaveCount(0)
  await expect(page.getByText(CRASH)).toHaveCount(0)
}

test.describe('URL Parser', () => {
  for (const [how, fail] of FAILURES) {
    test(`a Tool whose module fails to download (${how}) shows the failure screen, and leaving it recovers`, async ({
      page,
    }) => {
      await page.route(URL_PARSER_MODULE, fail)
      await page.goto('/')
      const firstDocument = await page.evaluate(() => performance.timeOrigin)

      await navigateInApp(page, '/tools/url-parser')

      await expect(page.getByText(CRASH)).toBeVisible({ timeout: 15_000 })
      // Whether the message starts shown differs between the builds; the button toggles either way.
      const shown = await page.getByRole('button', { name: 'Hide Error' }).count()
      await page.getByRole('button', { name: shown > 0 ? 'Hide Error' : 'Show Error' }).click()
      await expect(page.getByRole('button', { name: shown > 0 ? 'Show Error' : 'Hide Error' })).toBeVisible()

      // Back, to the page it was opened from, in the same app: the crash goes.
      await page.goBack()
      await expect(page).toHaveURL(/\/$/)
      await expectSettled(page)
      if (parityHasHome()) {
        await expect(page.getByTestId('dashboard-widget').first()).toBeVisible()
      }

      // Straight from the crash to another Tool: the crash does not follow it.
      // The Dioxus build sends a Tool it has not ported home. React has every
      // Tool, whatever `PARITY_TOOLS` narrows the run to.
      await navigateInApp(page, '/tools/url-parser')
      await expect(page.getByText(CRASH)).toBeVisible({ timeout: 15_000 })
      await navigateInApp(page, '/tools/hash-generator')
      const ported = parityToolFilter()
      if (process.env.PARITY_BUILD !== 'dioxus' || !ported || ported.has('hash-generator')) {
        await expect(page.getByRole('heading', { level: 1, name: 'Hash Generator' })).toBeVisible()
      } else {
        await expect(page).toHaveURL(/\/$/)
      }
      await expectSettled(page)

      // All of it happened in the document loaded first.
      expect(await page.evaluate(() => performance.timeOrigin)).toBe(firstDocument)
    })
  }
})
