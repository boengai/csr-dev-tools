import { expect, type Locator, type Page, test } from '@playwright/test'

/**
 * The slider primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §2), on the Tool route of Password Generator, whose
 * "Length" (8 to 128, 16 to start) and "Count" (1 to 20, 1 to start) are the
 * slider with its number box. It reads only the DOM contract: the `slider` and
 * `spinbutton` roles with their names, and the values the two controls show.
 *
 * A Radix slider is a `span` with `aria-valuenow`, `aria-valuemin` and
 * `aria-valuemax`; a native range input has `value`, `min` and `max`, which its
 * role exposes as the same three. `read` takes either, so the journey is the
 * same for both builds.
 *
 * It checks what any build of the slider owes, and does not assert what a
 * native range does differently on purpose (ADR-0034 §2):
 * - how far PageUp and PageDown move: Radix takes ten steps, a browser's range
 *   a tenth of its span. The journey only checks that they move the right way,
 *   by more than an arrow does;
 * - Shift with an arrow, which Radix takes as ten steps and a range ignores.
 */

const ROUTE = '/tools/password-generator'

const slider = (page: Page, name: string): Locator => page.getByRole('slider', { exact: true, name })
const numberBox = (page: Page, name: string): Locator => page.getByRole('spinbutton', { exact: true, name })

/** Radix has `aria-valuenow`, a range input has `value`; either way it is what the role exposes. */
const read = (control: Locator, part: 'max' | 'min' | 'now'): Promise<string | null> =>
  control.evaluate((el, which) => {
    if (el instanceof HTMLInputElement) return which === 'now' ? el.value : el[which]
    return el.getAttribute(`aria-value${which}`)
  }, part)

const expectValue = async (page: Page, name: string, expected: number): Promise<void> => {
  await expect
    .poll(() => read(slider(page, name), 'now'), { message: `the ${name} slider shows ${expected}` })
    .toBe(String(expected))
  await expect(numberBox(page, name), `the ${name} number box shows ${expected}`).toHaveValue(String(expected))
}

/**
 * Resolves once `control` has held the same box for a few frames in a row.
 *
 * The Tool opens in a dialog that scales and slides into place over 200 ms, and
 * under load that runs long: the slider is visible, and its box still moving.
 * `locator.click()` waits for that; a click at coordinates read from
 * `boundingBox()` does not, and lands off the track it was measured on.
 */
const settled = (control: Locator): Promise<void> =>
  control.evaluate(
    (el) =>
      new Promise<void>((resolve, reject) => {
        const give = setTimeout(() => reject(new Error('the box never held still for five frames')), 10_000)
        const sample = (r: DOMRect): Array<number> => [r.x, r.y, r.width, r.height]
        let last = sample(el.getBoundingClientRect())
        let still = 0
        const frame = (): void => {
          const now = sample(el.getBoundingClientRect())
          still = now.every((v, i) => Math.abs(v - (last[i] ?? Number.NaN)) < 0.01) ? still + 1 : 0
          last = now
          if (still < 5) return void requestAnimationFrame(frame)
          clearTimeout(give)
          resolve()
        }
        requestAnimationFrame(frame)
      }),
  )

/** Presses `key` with focus on the slider, and checks that focus is still there. */
const press = async (page: Page, name: string, key: string): Promise<void> => {
  await page.keyboard.press(key)
  await expect(slider(page, name), `${key} leaves focus on the slider`).toBeFocused()
}

test.describe('Slider keyboard and focus journey', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(ROUTE)
    await expect(slider(page, 'Length')).toBeVisible({ timeout: 15_000 })
  })

  test('each slider is named by its label, with its range and starting value', async ({ page }) => {
    expect(await read(slider(page, 'Length'), 'min')).toBe('8')
    expect(await read(slider(page, 'Length'), 'max')).toBe('128')
    await expectValue(page, 'Length', 16)
    expect(await read(slider(page, 'Count'), 'min')).toBe('1')
    expect(await read(slider(page, 'Count'), 'max')).toBe('20')
    await expectValue(page, 'Count', 1)
    await expect(numberBox(page, 'Length'), 'the number box is named by the same label').toBeVisible()
  })

  test('Tab goes to the slider, then its number box, then the next slider, and Shift+Tab goes back', async ({
    page,
  }) => {
    await slider(page, 'Length').focus()
    await expect(slider(page, 'Length')).toBeFocused()
    await page.keyboard.press('Tab')
    await expect(numberBox(page, 'Length'), 'Tab: the number box').toBeFocused()
    await page.keyboard.press('Tab')
    await expect(slider(page, 'Count'), 'Tab: the next slider').toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(numberBox(page, 'Length'), 'Shift+Tab: the number box').toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(slider(page, 'Length'), 'Shift+Tab: the slider').toBeFocused()
  })

  test('the arrow keys move it by one step, and the number box follows', async ({ page }) => {
    await slider(page, 'Length').focus()
    await press(page, 'Length', 'ArrowRight')
    await expectValue(page, 'Length', 17)
    await expectValue(page, 'Count', 1)
    await press(page, 'Length', 'ArrowUp')
    await expectValue(page, 'Length', 18)
    await expectValue(page, 'Count', 1)
    await press(page, 'Length', 'ArrowLeft')
    await expectValue(page, 'Length', 17)
    await expectValue(page, 'Count', 1)
    await press(page, 'Length', 'ArrowDown')
    await expectValue(page, 'Length', 16)
    await expectValue(page, 'Count', 1)
  })

  test('Home and End go to the ends, and a key past an end changes nothing', async ({ page }) => {
    await slider(page, 'Length').focus()
    await press(page, 'Length', 'End')
    await expectValue(page, 'Length', 128)
    await press(page, 'Length', 'ArrowRight')
    await expectValue(page, 'Length', 128)
    await press(page, 'Length', 'ArrowUp')
    await expectValue(page, 'Length', 128)
    await press(page, 'Length', 'Home')
    await expectValue(page, 'Length', 8)
    await press(page, 'Length', 'ArrowLeft')
    await expectValue(page, 'Length', 8)
    await press(page, 'Length', 'ArrowDown')
    await expectValue(page, 'Length', 8)
  })

  test('PageUp raises it and PageDown lowers it, by more than an arrow does, and the number box follows', async ({
    page,
  }) => {
    await slider(page, 'Length').focus()
    await press(page, 'Length', 'PageUp')
    await expect.poll(async () => Number(await read(slider(page, 'Length'), 'now'))).toBeGreaterThan(17)
    const raised = Number(await read(slider(page, 'Length'), 'now'))
    expect(raised, 'PageUp stays within the range').toBeLessThanOrEqual(128)
    await expectValue(page, 'Length', raised)
    await press(page, 'Length', 'PageDown')
    await expectValue(page, 'Length', 16)
    // From 16 it must go down, which a fixed reset to 16 would not.
    await press(page, 'Length', 'PageDown')
    await expect.poll(async () => Number(await read(slider(page, 'Length'), 'now'))).toBeLessThan(15)
    const lowered = Number(await read(slider(page, 'Length'), 'now'))
    expect(lowered, 'PageDown stays within the range').toBeGreaterThanOrEqual(8)
    await expectValue(page, 'Length', lowered)
  })

  test('Escape changes nothing and leaves focus on the slider', async ({ page }) => {
    await slider(page, 'Length').focus()
    await press(page, 'Length', 'ArrowRight')
    await press(page, 'Length', 'Escape')
    await expectValue(page, 'Length', 17)
  })

  test('a value typed in the number box moves the slider, and focus stays in the box', async ({ page }) => {
    const box = numberBox(page, 'Length')
    await box.fill('50')
    await expect(box).toBeFocused()
    await expectValue(page, 'Length', 50)
  })

  test('a value typed past either end is held while typing and brought back when the box loses focus', async ({
    page,
  }) => {
    const box = numberBox(page, 'Length')
    await box.fill('999')
    await expect(box, 'the box keeps what was typed while it has focus').toHaveValue('999')
    await expect.poll(() => read(slider(page, 'Length'), 'now'), { message: 'the slider holds at 128' }).toBe('128')
    await page.keyboard.press('Tab')
    await expectValue(page, 'Length', 128)
    await box.fill('2')
    await expect(box, 'the box keeps what was typed while it has focus').toHaveValue('2')
    await expect.poll(() => read(slider(page, 'Length'), 'now'), { message: 'the slider holds at 8' }).toBe('8')
    await page.keyboard.press('Tab')
    await expectValue(page, 'Length', 8)
    // Emptied from a value that is not the minimum, so a box that ignores the clear shows.
    await box.fill('50')
    await expectValue(page, 'Length', 50)
    await box.fill('')
    await page.keyboard.press('Tab')
    await expectValue(page, 'Length', 8)
  })

  test('clicking the label focuses the number box, which the label names', async ({ page }) => {
    await page.getByText('Length', { exact: true }).click()
    await expect(numberBox(page, 'Length')).toBeFocused()
  })

  test('clicking the middle of the track moves the slider there and focuses it, and a key goes on from it', async ({
    page,
  }) => {
    const box = numberBox(page, 'Length')
    const row = box.locator('xpath=..')
    await settled(row)
    const rowBox = await row.boundingBox()
    const typed = await box.boundingBox()
    if (!rowBox || !typed) throw new Error('the row and its number box are on the page')
    // The track runs from the row's left edge to the number box, less the gap between them.
    const middle = (rowBox.x + typed.x) / 2
    await page.mouse.click(middle, typed.y + typed.height / 2)
    await expect(slider(page, 'Length'), 'a click on the track focuses the slider').toBeFocused()
    // 8 to 128: the middle is 68, give or take the gap and the thumb's width.
    await expect.poll(async () => Number(await read(slider(page, 'Length'), 'now'))).toBeGreaterThanOrEqual(64)
    const clicked = Number(await read(slider(page, 'Length'), 'now'))
    expect(clicked).toBeLessThanOrEqual(72)
    await expectValue(page, 'Length', clicked)
    await press(page, 'Length', 'ArrowRight')
    await expectValue(page, 'Length', clicked + 1)
  })
})
