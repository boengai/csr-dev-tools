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
    await page.goto('/tools/url-parser')

    const input = page
      .locator('fieldset')
      .filter({ has: page.locator('label:text-is("URL")') })
      .locator('input')
    const output = toolSurface(page).locator('[data-slot="tool-output"]')
    const alert = toolSurface(page).locator('[data-slot="tool-status"]').getByRole('alert')
    // Every output the page draws, however briefly, so a run the debounce should have
    // dropped is seen even if the next one replaces it at once.
    await page.evaluate(() => {
      const drawn: Array<string> = []
      ;(window as unknown as { drawn: Array<string> }).drawn = drawn
      new MutationObserver(() => {
        const text = document.querySelector('[data-slot="tool-output"]')?.textContent ?? ''
        if (text !== drawn.at(-1)) drawn.push(text)
      }).observe(document.body, { characterData: true, childList: true, subtree: true })
    })
    const drawn = () => page.evaluate(() => (window as unknown as { drawn: Array<string> }).drawn)

    // Two values well inside the 300 ms debounce: only the last one runs.
    await input.fill('https://first.example')
    await input.fill('https://second.example')
    await expect(output.getByText('second.example', { exact: true })).toBeVisible({ timeout: 3000 })
    expect((await drawn()).some((text) => text.includes('first.example'))).toBe(false)

    // A value cleared inside the debounce: the empty state shows at once, and the
    // pending run never lands, neither as rows nor as an error.
    await input.fill('not a url')
    await input.fill('')
    await expect(output.getByText('second.example', { exact: true })).toHaveCount(0)
    await page.waitForTimeout(1000)
    await expect(alert).toHaveCount(0)
    await expect(output.getByText('Hostname', { exact: true })).toHaveCount(0)
  })
})
