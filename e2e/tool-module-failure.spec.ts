import { expect, test } from '@playwright/test'

import { parityToolFilter } from './parity/tools'

/**
 * The URL Parser's module, as each build requests it: React's `lazy()` import
 * (its source module under Vite's dev server, its route chunk in a build), and
 * the Dioxus build's wasm-split module (`module_0_UrlParserEntry-*.wasm`).
 */
const URL_PARSER_MODULE = /UrlParser/

test.describe('URL Parser', () => {
  test('a Tool whose module fails to download shows the failure screen, and leaving it recovers', async ({ page }) => {
    await page.route(URL_PARSER_MODULE, (route) => route.abort())
    await page.goto('/')

    await page.goto('/tools/url-parser')

    await expect(page.getByText('Something went wrong!')).toBeVisible({ timeout: 15_000 })
    // Whether the message starts shown differs between the builds; the button toggles either way.
    const shown = await page.getByRole('button', { name: 'Hide Error' }).count()
    await page.getByRole('button', { name: shown > 0 ? 'Hide Error' : 'Show Error' }).click()
    await expect(page.getByRole('button', { name: shown > 0 ? 'Show Error' : 'Hide Error' })).toBeVisible()

    // Back, to the page it was opened from: the app renders again, with no crash on screen.
    await page.goBack()
    await expect(page).toHaveURL(/\/$/)
    await expect(page.getByRole('main')).toBeVisible()
    await expect(page.getByText('Something went wrong!')).toHaveCount(0)

    // Straight to another Tool: the crash does not follow it. A build with no
    // other Tool ported goes home instead, so only check its screen for a crash.
    const ported = parityToolFilter()
    if (!ported || ported.has('hash-generator')) {
      await page.goto('/tools/hash-generator')
      await expect(page.getByRole('heading', { level: 1, name: 'Hash Generator' })).toBeVisible()
    }
    await expect(page.getByText('Something went wrong!')).toHaveCount(0)
  })
})
