import { expect, test } from '@playwright/test'

import { base64 } from './helpers/fixtures'
import { codeInputIn, copyButton, toast, toolSurface } from './helpers/selectors'

test.describe('Base64 Codec', () => {
  test('encodes text to base64', async ({ page }) => {
    await page.goto('/tools/base64-codec')

    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })
    await codeInputIn.fill(page, dialog, base64.valid.decoded)

    const output = dialog.locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 3000 })
  })
})

test.describe('URL Encoder/Decoder', () => {
  test('encodes URL string', async ({ page }) => {
    await page.goto('/tools/url-encoder-decoder')

    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })
    await codeInputIn.fill(page, dialog, 'hello world & foo=bar')

    const output = dialog.locator('pre[data-has-value]').first()
    await expect(output).toBeVisible({ timeout: 3000 })
  })
})

test.describe('URL Parser', () => {
  test('parses URL into components', async ({ page }) => {
    await page.goto('/tools/url-parser')

    const input = page
      .locator('fieldset')
      .filter({ has: page.locator('label:text-is("URL")') })
      .locator('input')
    await input.fill('https://example.com:8080/path?key=value#section')

    const output = toolSurface(page).locator('[data-slot="tool-output"]')
    await expect(output.getByText('example.com', { exact: true })).toBeVisible({ timeout: 3000 })
    await expect(output.getByText('Protocol', { exact: true })).toBeVisible()
    await expect(output.getByText('Hostname', { exact: true })).toBeVisible()
    await expect(output.getByText('Query: key', { exact: true })).toBeVisible()
  })

  test('shows an invalid URL in the status slot', async ({ page }) => {
    await page.goto('/tools/url-parser')

    const input = page
      .locator('fieldset')
      .filter({ has: page.locator('label:text-is("URL")') })
      .locator('input')
    await input.fill('not a url')

    await expect(toolSurface(page).locator('[data-slot="tool-status"]').getByRole('alert')).toContainText(
      'Invalid URL',
      { timeout: 3000 },
    )
  })

  test('copies a row to the clipboard', async ({ page, context }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write'])
    await page.goto('/tools/url-parser')

    const input = page
      .locator('fieldset')
      .filter({ has: page.locator('label:text-is("URL")') })
      .locator('input')
    await input.fill('https://example.com:8080/path?key=value#section')

    const output = toolSurface(page).locator('[data-slot="tool-output"]')
    await expect(output.getByText('example.com', { exact: true })).toBeVisible({ timeout: 3000 })

    await copyButton.byLabel(page, 'Hostname').click()

    await expect(toast.copied(page)).toBeVisible()
    expect(await page.evaluate(() => navigator.clipboard.readText())).toBe('example.com')
  })

  test('runs only the last of a burst of keystrokes, and clearing cancels the pending run', async ({ page }) => {
    // A cancelled run that fires anyway may throw rather than draw: any page error fails the test.
    const errors: Array<Error> = []
    page.on('pageerror', (error) => errors.push(error))
    await page.goto('/tools/url-parser')

    const input = page
      .locator('fieldset')
      .filter({ has: page.locator('label:text-is("URL")') })
      .locator('input')
    const output = toolSurface(page).locator('[data-slot="tool-output"]')
    const alert = toolSurface(page).locator('[data-slot="tool-status"]').getByRole('alert')
    // Every text the page draws, however briefly: the records keep the nodes added and
    // the text replaced, so a run the debounce should have dropped is seen even when the
    // next one replaces it before the observer is called.
    await page.evaluate(() => {
      const drawn: Array<string> = []
      ;(window as unknown as { drawn: Array<string> }).drawn = drawn
      new MutationObserver((records) => {
        for (const record of records) {
          if (record.oldValue) drawn.push(record.oldValue)
          if (record.target.textContent) drawn.push(record.target.textContent)
          for (const node of record.addedNodes) drawn.push(node.textContent ?? '')
        }
      }).observe(document.body, { characterData: true, characterDataOldValue: true, childList: true, subtree: true })
    })
    const drawn = () => page.evaluate(() => (window as unknown as { drawn: Array<string> }).drawn)
    // Types each value in turn, 50 ms apart: a pause a run with no debounce would take,
    // but well inside the 300 ms one. The page times the gaps, so a slow test runner does
    // not stretch them. The native setter is what typing goes through, so React sees it.
    // Resolves to how long after the last value the output came to show `text` (or, with
    // `shown` false, stopped showing it), timed by the page too (at most 2 s).
    const typeBurst = (values: Array<string>, text: string, shown: boolean) =>
      input.evaluate(
        async (field: HTMLInputElement, [burst, text, shown]) => {
          const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')?.set
          for (const [index, value] of burst.entries()) {
            if (index > 0) await new Promise((resolve) => setTimeout(resolve, 50))
            setValue?.call(field, value)
            field.dispatchEvent(new Event('input', { bubbles: true }))
          }
          const typed = performance.now()
          const shows = () => (document.querySelector('[data-slot="tool-output"]')?.textContent ?? '').includes(text)
          while (shows() !== shown && performance.now() - typed < 2000) {
            await new Promise((resolve) => requestAnimationFrame(resolve))
          }
          return performance.now() - typed
        },
        [values, text, shown] as const,
      )

    // Two values inside the 300 ms debounce: only the last one runs, once the typing
    // has paused for the debounce (less a frame for the timers' slack).
    const shownAfter = await typeBurst(['https://first.example', 'https://second.example'], 'second.example', true)
    expect(shownAfter).toBeGreaterThanOrEqual(280)
    await expect(output.getByText('second.example', { exact: true })).toBeVisible({ timeout: 3000 })
    expect((await drawn()).some((text) => text.includes('first.example'))).toBe(false)

    // A value cleared inside the debounce: the empty state shows at once, well before a
    // debounced run would, and the pending run never lands, neither as rows nor as an error.
    const clearedAfter = await typeBurst(['not a url', ''], 'second.example', false)
    expect(clearedAfter).toBeLessThan(150)
    await expect(output.getByText('second.example', { exact: true })).toHaveCount(0)
    await page.waitForTimeout(1000)
    await expect(alert).toHaveCount(0)
    await expect(output.getByText('Hostname', { exact: true })).toHaveCount(0)
    expect((await drawn()).some((text) => text.includes('Invalid URL'))).toBe(false)
    expect(errors).toEqual([])
  })
})
