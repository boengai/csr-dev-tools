import { expect, type Locator, type Page, test } from '@playwright/test'

import { DIOXUS_ONLY } from './parity/tags'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The switch primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §2). It reads only the DOM contract: the `switch`
 * role, its accessible name and its checked state, which Radix's `button` with
 * `aria-checked` and a native `<input type="checkbox" role="switch">` both
 * expose.
 *
 * The one switch on the site is "Background animation" in the Settings dialog,
 * so the journey opens that dialog from the header's gear, and also checks what
 * the switch turns on: the stars behind the page.
 *
 * Unlike the checkbox, Enter toggles a switch: Radix's is a button.
 */

const gear = (page: Page): Locator => page.getByRole('button', { exact: true, name: 'Settings' })
const dialog = (page: Page): Locator => page.getByRole('dialog', { name: 'Settings' })
const toggle = (page: Page): Locator => page.getByRole('switch', { name: /^Background animation/ })
const closeDot = (page: Page): Locator => dialog(page).getByRole('button', { name: 'Close dialog' })
const stars = (page: Page): Locator => page.locator('main > section > div')

/** Between 12 and 31 stars, a count the build picks at random, in a layer that shows. */
const expectStars = async (page: Page): Promise<void> => {
  await expect(page.locator('main > section'), 'the star layer shows').toBeVisible()
  await expect.poll(() => stars(page).count()).toBeGreaterThanOrEqual(12)
  expect(await stars(page).count()).toBeLessThanOrEqual(31)
}

const open = async (page: Page): Promise<void> => {
  await gear(page).click()
  await expect(toggle(page)).toBeVisible()
}

const close = async (page: Page): Promise<void> => {
  await page.keyboard.press('Escape')
  // The attribute, not the role: a dialog that is only hidden has no role to find.
  await expect(page.locator('[role="dialog"]'), 'the dialog is gone from the DOM').toHaveCount(0)
}

/** Presses `key` with focus on the switch, and checks that focus is still there. */
const press = async (page: Page, key: string): Promise<void> => {
  await page.keyboard.press(key)
  await expect(toggle(page), `${key} leaves focus on the switch`).toBeFocused()
}

test.describe('Switch keyboard and focus journey: Settings', () => {
  // The switch's one call site is opened from the home page.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  test.beforeEach(async ({ page }) => {
    await page.goto('/')
    await expect(gear(page)).toBeVisible({ timeout: 15_000 })
  })

  test('it is named by its label, starts off, and is the only switch', async ({ page }) => {
    await open(page)
    await expect(toggle(page)).not.toBeChecked()
    await expect(page.getByRole('switch')).toHaveCount(1)
    await expect(stars(page)).toHaveCount(0)
  })

  test('opened with the keyboard: Tab reaches it, Space and Enter toggle it, and Escape returns to the gear', async ({
    page,
  }) => {
    await gear(page).focus()
    await page.keyboard.press('Enter')
    await expect(dialog(page)).toBeFocused()
    await page.keyboard.press('Tab')
    await expect(closeDot(page), 'Tab: the close dot').toBeFocused()
    await page.keyboard.press('Tab')
    await expect(toggle(page), 'Tab: the switch').toBeFocused()

    await press(page, 'Space')
    await expect(toggle(page)).toBeChecked()
    await press(page, 'Space')
    await expect(toggle(page)).not.toBeChecked()
    await press(page, 'Enter')
    await expect(toggle(page)).toBeChecked()
    await press(page, 'Enter')
    await expect(toggle(page)).not.toBeChecked()

    await page.keyboard.press('Shift+Tab')
    await expect(closeDot(page), 'Shift+Tab leaves it for the close dot').toBeFocused()
    await page.keyboard.press('Tab')
    await expect(toggle(page), 'Tab comes back to it').toBeFocused()

    await close(page)
    await expect(gear(page)).toBeFocused()
  })

  // A ux-improvement (#1007): React's dialog has no such link.
  test(
    'a Licences link opens the font notice in a new tab, and Tab reaches it after the switch',
    { tag: DIOXUS_ONLY },
    async ({ page }) => {
      await open(page)
      const link = dialog(page).getByRole('link', { exact: true, name: 'Licences' })
      await expect(link).toHaveAttribute('href', '/licenses/fonts/NOTICE.txt')
      await expect(link).toHaveAttribute('target', '_blank')
      await expect(link).toHaveAttribute('rel', /noopener/)

      // The file itself, not the home page the host falls back to for a path it has none for.
      const notice = await page.request.get('/licenses/fonts/NOTICE.txt')
      expect(notice.ok()).toBe(true)
      const text = await notice.text()
      expect(text).toMatch(/^Fonts embedded in CSR Dev Tools/)
      expect(text).not.toMatch(/<html/i)

      await toggle(page).focus()
      await page.keyboard.press('Tab')
      await expect(link, 'Tab: the link').toBeFocused()
      await page.keyboard.press('Tab')
      await expect(closeDot(page), 'Tab wraps to the close dot').toBeFocused()

      const opened = page.context().waitForEvent('page')
      await link.click()
      await opened
      await expect(dialog(page), 'the app and its dialog stay where they were').toBeVisible()
    },
  )

  test('clicking the switch or its label toggles it', async ({ page }) => {
    await open(page)
    await toggle(page).click()
    await expect(toggle(page)).toBeChecked()
    await dialog(page).getByText('Background animation', { exact: true }).click()
    await expect(toggle(page)).not.toBeChecked()
    await dialog(page).getByText('Twinkle stars effect').click()
    await expect(toggle(page)).toBeChecked()
  })

  test('on shows the stars and off takes them away, and the choice outlives a reload', async ({ page }) => {
    await open(page)
    await toggle(page).click()
    await expectStars(page)
    await close(page)
    await open(page)
    await expect(toggle(page)).toBeChecked()

    await page.reload()
    await expectStars(page)
    await open(page)
    await expect(toggle(page)).toBeChecked()
    await toggle(page).click()
    await expect(toggle(page)).not.toBeChecked()
    await expect(stars(page)).toHaveCount(0)

    await page.reload()
    await expect(gear(page)).toBeVisible({ timeout: 15_000 })
    await open(page)
    await expect(toggle(page)).not.toBeChecked()
    await expect(stars(page)).toHaveCount(0)
  })
})
