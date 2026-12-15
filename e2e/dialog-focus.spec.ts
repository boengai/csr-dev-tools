import { expect, type Locator, type Page, test } from '@playwright/test'

import { DIOXUS_ONLY } from './parity/tags'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The dialog primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility), on a Tool dialog opened from its dashboard tile. It reads
 * only the DOM contract and checks only what any build of the dialog owes: the
 * Tool's Tab order between the close dot and the wrap is not part of it.
 *
 * The Tool is Unix Timestamp: it is on the default dashboard and has several
 * plain fields. A Tool whose only other field is a code editor would leave the
 * close dot as React's one Tab stop, and the Tab checks would prove nothing.
 */

/** More presses than the dialog has Tab stops; a date or time input takes one per segment. */
const MAX_TABS = 40

// CSS selectors also match hidden nodes, which `getByRole` skips: a closed dialog must leave the DOM.
const DIALOG = '[role="dialog"]'
const ANY_TOOL_SURFACE = `${DIALOG}, [data-slot="tool-surface"]`

const tileTrigger = (page: Page): Locator => page.getByRole('button', { exact: true, name: 'Convert' })

const closeDotIn = (dialog: Locator): Locator => dialog.getByRole('button', { exact: true, name: 'Close dialog' })

const openFromTile = async (page: Page): Promise<Locator> => {
  const trigger = tileTrigger(page)
  await trigger.focus()
  await expect(trigger).toBeFocused()
  await page.keyboard.press('Enter')
  const dialog = page.locator(DIALOG)
  await expect(dialog).toBeVisible()
  await expect(dialog, 'focus lands on the dialog itself, not on a control in it').toBeFocused()
  return dialog
}

const pressInDialog = async (page: Page, key: 'Shift+Tab' | 'Tab'): Promise<void> => {
  await page.keyboard.press(key)
  // `:focus-within`, not `:focus`: on a date input's picker button, inside its shadow root, the input
  // itself does not match `:focus`.
  await expect(page.locator(`${DIALOG}:focus-within`), `${key} keeps focus in the dialog`).toHaveCount(1)
}

const expectClosed = async (page: Page): Promise<void> => {
  await expect(page.locator(ANY_TOOL_SURFACE), 'the dialog is gone from the DOM').toHaveCount(0)
  await expect(tileTrigger(page), 'focus is back on the trigger').toBeFocused()
}

const hasFocus = (locator: Locator): Promise<boolean> => locator.evaluate((el) => el === document.activeElement)

/** Whether focus is on the dialog's last Tab stop in DOM order: a rendered, enabled control with a non-negative tabIndex. */
const isOnLastStop = (dialog: Locator): Promise<boolean> =>
  dialog.evaluate((root) => {
    const stops = [
      ...root.querySelectorAll<HTMLElement>('a[href], button, input, select, textarea, [tabindex]'),
    ].filter((el) => el.tabIndex >= 0 && !el.matches(':disabled') && el.getClientRects().length > 0)
    return stops.length > 0 && stops[stops.length - 1] === document.activeElement
  })

test.describe('Dialog keyboard and focus journey (Unix Timestamp)', () => {
  // The dialog opens from the Unix Timestamp tile on the dashboard.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  test.beforeEach(async ({ page }) => {
    await page.goto('/')
    await expect(tileTrigger(page)).toBeVisible({ timeout: 15_000 })
    await expect(page.locator(ANY_TOOL_SURFACE)).toHaveCount(0)
  })

  test('opens from the keyboard with focus on the dialog, and Tab wraps inside it', async ({ page }) => {
    const dialog = await openFromTile(page)
    const closeDot = closeDotIn(dialog)

    await pressInDialog(page, 'Tab')
    await expect(closeDot, 'the close dot is the first Tab stop').toBeFocused()

    // Forwards: past the last stop, focus comes round to the close dot again.
    await pressInDialog(page, 'Tab')
    await expect(closeDot, 'the dialog has a second Tab stop').not.toBeFocused()
    let wrapped = false
    let wrappedFromLastStop = false
    for (let presses = 0; presses < MAX_TABS && !wrapped; presses++) {
      const onLastStop = await isOnLastStop(dialog)
      await pressInDialog(page, 'Tab')
      wrapped = await hasFocus(closeDot)
      wrappedFromLastStop = wrapped && onLastStop
    }
    expect(wrapped, `Tab comes back round to the close dot within ${MAX_TABS} presses`).toBe(true)
    expect(wrappedFromLastStop, 'Tab wraps to the close dot only from the last Tab stop').toBe(true)

    // Both edges: backwards off the first stop goes to the last stop, not the container, and forwards from there comes back.
    await pressInDialog(page, 'Shift+Tab')
    expect(await isOnLastStop(dialog), 'Shift+Tab off the close dot lands on the last Tab stop').toBe(true)
    await pressInDialog(page, 'Tab')
    await expect(closeDot).toBeFocused()
  })

  test('Shift+Tab straight after opening stays inside the dialog', async ({ page }) => {
    await openFromTile(page)
    await pressInDialog(page, 'Shift+Tab')
    await pressInDialog(page, 'Shift+Tab')
  })

  test('Escape closes the dialog and returns focus to the trigger', async ({ page }) => {
    await openFromTile(page)
    await page.keyboard.press('Escape')
    await expectClosed(page)
  })

  test('Escape from a field inside the dialog closes it and returns focus to the trigger', async ({ page }) => {
    const dialog = await openFromTile(page)
    await pressInDialog(page, 'Tab')
    await pressInDialog(page, 'Tab')
    await expect(closeDotIn(dialog), 'focus has moved past the close dot').not.toBeFocused()
    expect(await hasFocus(dialog), 'focus is on a field, not the container').toBe(false)
    await page.keyboard.press('Escape')
    await expectClosed(page)
  })

  test('the close dot closes the dialog and returns focus to the trigger', async ({ page }) => {
    const dialog = await openFromTile(page)
    await closeDotIn(dialog).click()
    await expectClosed(page)
  })

  for (const key of ['Enter', 'Space'] as const) {
    test(`${key} on the focused close dot closes the dialog and returns focus to the trigger`, async ({ page }) => {
      const dialog = await openFromTile(page)
      await pressInDialog(page, 'Tab')
      await expect(closeDotIn(dialog), 'the close dot is the first Tab stop').toBeFocused()
      await page.keyboard.press(key)
      await expectClosed(page)
    })
  }

  test('a backdrop click closes the dialog and returns focus to the trigger', async ({ page }) => {
    const dialog = await openFromTile(page)
    // By position, since the backdrop has no contract hook: the page's top left corner, outside the dialog.
    const corner = { x: 4, y: 4 }
    const box = await dialog.boundingBox()
    expect(box && box.x > corner.x && box.y > corner.y, 'the corner is outside the dialog').toBe(true)
    await page.mouse.click(corner.x, corner.y)
    await expectClosed(page)
  })

  // A ux-improvement (#321): React's inline box-shadow hides the ring, so React fails this by design.
  test('a button shows a ring on keyboard focus and none on a mouse press', { tag: DIOXUS_ONLY }, async ({ page }) => {
    const RING = /0px 0px 0px 2px/
    const tile = tileTrigger(page)
    await tile.focus()
    await page.keyboard.press('Shift+Tab')
    await page.keyboard.press('Tab')
    await expect(tile, 'Tab reaches the button').toBeFocused()
    await expect(tile, 'the keyboard focus draws a ring').toHaveCSS('box-shadow', RING)

    await page.keyboard.press('Shift+Tab')
    await expect(tile).not.toBeFocused()
    await tile.hover()
    await page.mouse.down()
    await expect(tile, 'a mouse press focuses it').toBeFocused()
    await expect(tile, 'and draws no ring').not.toHaveCSS('box-shadow', RING)
    await page.mouse.up()
  })
})
