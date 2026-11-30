import { expect, type Locator, type Page, test } from '@playwright/test'

/**
 * The toast primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §4), with toasts raised by a real Copy. It reads only
 * the DOM contract and checks only what any build of the toast owes. These
 * differ between builds on purpose (ADR-0034 §4 and §9), so it does not assert
 * them:
 * - with a dialog open, whether F8 reaches the toasts, and whether Escape closes
 *   the toast or the dialog first;
 * - whether Escape pressed elsewhere on the page dismisses the newest toast;
 * - hover pause: on the page the list takes no pointer, so neither build pauses
 *   on hover, while React's toasts over a modal do. The checks that wait for a
 *   toast to expire park the mouse away from it first.
 *
 * On the page the Tool is Chmod Calculator: its Copy needs no input, and a
 * permission checkbox changes what it copies. Over a modal it is UUID
 * Generator, on the default dashboard, whose Copy also needs no input.
 */

const TOAST_TEXT = 'Copied to clipboard'

/** How long a check waits for a toast that is meant to expire, well past any build's lifetime. */
const EXPIRY_TIMEOUT = 10_000

const DIALOG = '[role="dialog"]'

const region = (page: Page): Locator => page.getByRole('region', { exact: true, name: 'Notifications (F8)' })
const list = (page: Page): Locator => region(page).getByRole('list')
const toasts = (page: Page): Locator => list(page).getByRole('listitem')

const pageCopy = (page: Page): Locator =>
  page.getByRole('button', { exact: true, name: 'Copy chmod command to clipboard' })

/** Somewhere the pointer rests on neither a toast nor a control. */
const parkMouse = (page: Page): Promise<void> => page.mouse.move(4, (page.viewportSize()?.height ?? 720) - 4)

/** Copies once and waits for one more toast. */
const raiseToast = async (page: Page, copy: Locator): Promise<Locator> => {
  const before = await toasts(page).count()
  await copy.click()
  await expect(toasts(page)).toHaveCount(before + 1)
  return toasts(page).filter({ hasText: TOAST_TEXT }).last()
}

/** Raises one toast with the pointer parked, and returns how long it stayed in the DOM. */
const measureLifetime = async (page: Page): Promise<number> => {
  await pageCopy(page).click()
  const started = Date.now()
  await parkMouse(page)
  await expect(toasts(page)).toHaveCount(1)
  await expect(toasts(page), 'an untouched toast leaves on its own').toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
  return Date.now() - started
}

test.describe('Toast keyboard and focus journey (on the page: Chmod Calculator)', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/chmod-calculator')
    await expect(pageCopy(page)).toBeVisible({ timeout: 15_000 })
    await expect(toasts(page)).toHaveCount(0)
  })

  test('a toast is announced once: its text sits in exactly one node', async ({ page }) => {
    await raiseToast(page, pageCopy(page))
    await expect(page.getByText(TOAST_TEXT, { exact: true })).toHaveCount(1)
    await expect(region(page)).toBeAttached()
  })

  test('a toast leaves the page on its own after its lifetime', async ({ page }) => {
    await measureLifetime(page)
    await expect(page.getByText(TOAST_TEXT, { exact: true }), 'no copy of the text is left behind').toHaveCount(0)
  })

  test('F8 moves focus to the list in the notifications region', async ({ page }) => {
    await raiseToast(page, pageCopy(page))
    await expect(pageCopy(page), 'focus starts on the Copy button').toBeFocused()
    await page.keyboard.press('F8')
    await expect(list(page)).toBeFocused()
  })

  test('Tab from the list moves to the newest toast, then to the older one', async ({ page }) => {
    const older = await (await raiseToast(page, pageCopy(page))).elementHandle()
    // A different permission set makes the second Copy a second toast, whatever a build does with repeats.
    await page.getByRole('checkbox', { exact: true, name: 'owner write permission' }).click()
    await raiseToast(page, pageCopy(page))
    await expect(toasts(page)).toHaveCount(2)
    expect(older, 'the older toast is still in the DOM').not.toBeNull()

    await page.keyboard.press('F8')
    await expect(list(page)).toBeFocused()

    await page.keyboard.press('Tab')
    await expect(page.locator(':focus'), 'Tab lands on a toast').toHaveRole('listitem')
    expect(
      await older!.evaluate((el) => el === document.activeElement),
      'the first Tab lands on the newest toast',
    ).toBe(false)

    await page.keyboard.press('Tab')
    expect(
      await older!.evaluate((el) => el === document.activeElement),
      'the second Tab lands on the older toast',
    ).toBe(true)
  })

  test('a focused toast does not expire, and does once focus leaves it', async ({ page }) => {
    const lifetime = await measureLifetime(page)

    const toast = await raiseToast(page, pageCopy(page))
    await page.keyboard.press('F8')
    await page.keyboard.press('Tab')
    await expect(toast).toBeFocused()

    // Proving a toast stays needs time to pass: twice the lifetime just measured, so it holds for any build's timer.
    await page.waitForTimeout(2 * lifetime)
    await expect(toast, 'the focused toast is still there after twice its lifetime').toBeVisible()

    await pageCopy(page).focus()
    await expect(toast, 'focus has left the toast').not.toBeFocused()
    await expect(toasts(page), 'the toast expires once focus has left it').toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
  })

  test('Escape on a focused toast removes it, and focus moves to the list', async ({ page }) => {
    const toast = await raiseToast(page, pageCopy(page))
    await page.keyboard.press('F8')
    await page.keyboard.press('Tab')
    await expect(toast).toBeFocused()

    await page.keyboard.press('Escape')
    await expect(toasts(page)).toHaveCount(0)
    await expect(list(page)).toBeFocused()
  })
})

test.describe('Toast over an open dialog (UUID Generator)', () => {
  const dialogCopy = (dialog: Locator): Locator =>
    dialog.getByRole('button', { exact: true, name: 'Copy all UUIDs to clipboard' })

  const openDialog = async (page: Page): Promise<Locator> => {
    await page.goto('/')
    const trigger = page.getByRole('button', { exact: true, name: 'Generate' })
    await expect(trigger).toBeVisible({ timeout: 15_000 })
    await trigger.click()
    const dialog = page.locator(DIALOG)
    await expect(dialog).toBeVisible()
    await expect(dialogCopy(dialog)).toBeEnabled()
    return dialog
  }

  // React marks the page outside a modal `aria-hidden`, so a role query can't find the toast there.
  const dialogToast = (page: Page): Locator => page.locator('li').filter({ hasText: TOAST_TEXT })

  test('a toast leaves on its own after its lifetime, and the dialog stays open', async ({ page }) => {
    const dialog = await openDialog(page)
    await dialogCopy(dialog).click()
    await parkMouse(page)
    await expect(page.getByText(TOAST_TEXT, { exact: true }), 'the toast text sits in exactly one node').toHaveCount(1)
    await expect(dialogToast(page), 'the toast leaves on its own').toHaveCount(0, { timeout: EXPIRY_TIMEOUT })
    await expect(dialog).toBeVisible()
  })

  test('clicking the toast keeps the dialog open and focus put; a click just beside it reaches the backdrop', async ({
    page,
  }) => {
    const dialog = await openDialog(page)
    const copy = dialogCopy(dialog)
    await copy.click()
    const toast = dialogToast(page)
    await expect(toast).toBeVisible()
    await expect(copy, 'focus starts on the Copy button').toBeFocused()

    // A locator click waits for the toast to stop moving, and fails if anything else would take the click.
    await toast.click()
    await expect(dialog, 'the dialog stays open').toBeVisible()
    await expect(copy, 'focus does not move').toBeFocused()

    // Just beside the toast, above the dialog's top edge: only the backdrop is there.
    const toastBox = await toast.boundingBox()
    const dialogBox = await dialog.boundingBox()
    expect(toastBox && dialogBox, 'the toast and the dialog both have a box').toBeTruthy()
    const beside = { x: toastBox!.x + toastBox!.width + 20, y: Math.min(toastBox!.y + 4, dialogBox!.y - 4) }
    expect(beside.y, 'the point is above the dialog').toBeLessThan(dialogBox!.y)
    expect(beside.y, 'the point is level with the toast').toBeGreaterThanOrEqual(toastBox!.y)
    expect(beside.y, 'the point is on the page').toBeGreaterThan(0)

    await page.mouse.click(beside.x, beside.y)
    await expect(page.locator(DIALOG), 'the backdrop took the click and closed the dialog').toHaveCount(0)
  })
})
