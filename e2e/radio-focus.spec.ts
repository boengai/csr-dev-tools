import { expect, type Locator, type Page, test } from '@playwright/test'

/**
 * The radio group primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §2). It reads only the DOM contract: the `radiogroup`
 * and `radio` roles, their accessible names and the checked state. Radix draws
 * a radio as a `button` with `aria-checked`, and a native
 * `<input type="radio">` has `checked`; the role exposes both as one state, so
 * the journey is the same for both builds.
 *
 * One Tool, Protobuf Codec's Decode dialog: a group of three radios (Base64,
 * Hex, Binary) named "Input Format" by the visible label beside it
 * (`aria-labelledby`, since `<label for>` cannot name a `radiogroup`), each
 * radio named by the text of its wrapping `<label>`, between a Select before it
 * and a button after it. The dialog is where the Tools' radios live, so
 * Escape is left to the dialog's own journey.
 *
 * It checks what any build of the radio group owes: roving focus (Tab reaches
 * one radio, the picked one), the four arrow keys moving focus and the pick
 * together and wrapping, Space and Enter changing nothing on a picked radio,
 * and clicks on the radio and on its label's text. Not asserted, because the
 * builds differ on purpose or the browsers do: a focus ring (neither build
 * draws one), where Tab lands when no radio is picked (no Tool has such a
 * group), and a disabled option (no Tool has one; the primitive's native tests
 * cover it).
 */

const ROUTE = '/tools/protobuf-codec'

/** The radios in reading order, as the Tool lists them. */
const OPTIONS = ['Base64', 'Hex', 'Binary'] as const
/** What the Decode dialog starts with. */
const STARTING = 'Base64'

const group = (page: Page): Locator => page.getByRole('radiogroup', { name: 'Input Format' })
const radio = (page: Page, name: string): Locator => group(page).getByRole('radio', { exact: true, name })

/** The name of the checked radio, or `null` when none is. */
const picked = async (page: Page): Promise<string | null> => {
  for (const name of OPTIONS) if (await radio(page, name).isChecked()) return name
  return null
}

const expectPicked = (page: Page, name: string, message: string): Promise<void> =>
  expect.poll(() => picked(page), { message }).toBe(name)

/**
 * Presses an arrow key the way a hand does, held for a moment. Radix moves focus in a timeout
 * after the keydown and picks the radio only while the key is still down, so a keydown and keyup
 * sent in one tick would move focus and pick nothing. A native radio picks on the keydown.
 */
const arrow = (page: Page, key: string): Promise<void> => page.keyboard.press(key, { delay: 50 })

/** Puts focus on the radio the visitor reaches with Tab: the picked one, from the Select before the group. */
const tabIntoGroup = async (page: Page, expected: string): Promise<void> => {
  await page.getByRole('combobox', { name: 'Message type' }).focus()
  await page.keyboard.press('Tab')
  await expect(radio(page, expected), 'Tab from the Select lands on the picked radio').toBeFocused()
}

test.describe('Radio group keyboard and focus journey: Protobuf Codec (Decode)', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(ROUTE)
    await page.getByRole('button', { name: /^Decode$/ }).click()
    await expect(group(page)).toBeVisible({ timeout: 15_000 })
  })

  test('there is one group of three radios, named by their text, in the Tool order, with one picked', async ({
    page,
  }) => {
    await expect(page.getByRole('radiogroup')).toHaveCount(1)
    await expect(group(page).getByRole('radio')).toHaveCount(OPTIONS.length)
    for (const name of OPTIONS) await expect(radio(page, name)).toBeVisible()
    await expect(group(page).getByRole('radio').first()).toHaveAccessibleName(OPTIONS[0])
    await expect(group(page).getByRole('radio').last()).toHaveAccessibleName(OPTIONS[OPTIONS.length - 1] ?? '')
    await expectPicked(page, STARTING, 'the dialog starts on Base64')
    for (const name of OPTIONS.filter((option) => option !== STARTING))
      await expect(radio(page, name)).not.toBeChecked()
  })

  test('Tab reaches the group once, on the picked radio, and leaves it; Shift+Tab comes back to the same radio', async ({
    page,
  }) => {
    await tabIntoGroup(page, STARTING)
    await page.keyboard.press('Tab')
    for (const name of OPTIONS) await expect(radio(page, name), `Tab leaves the group (${name})`).not.toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(radio(page, STARTING), 'Shift+Tab comes back to the picked radio').toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(page.getByRole('combobox', { name: 'Message type' }), 'Shift+Tab leaves for the Select').toBeFocused()
  })

  test('Tab enters on the radio an arrow key picked, not on the first one', async ({ page }) => {
    await tabIntoGroup(page, STARTING)
    await arrow(page, 'ArrowRight')
    await expect(radio(page, 'Hex')).toBeFocused()
    await page.keyboard.press('Tab')
    await page.keyboard.press('Shift+Tab')
    await expect(radio(page, 'Hex'), 'the group comes back to the picked radio').toBeFocused()
  })

  test('ArrowRight and ArrowDown move focus and the pick to the next radio, and wrap at the end', async ({ page }) => {
    await tabIntoGroup(page, STARTING)
    const keys = ['ArrowRight', 'ArrowDown', 'ArrowRight', 'ArrowDown']
    const expected = ['Hex', 'Binary', 'Base64', 'Hex']
    for (const [index, key] of keys.entries()) {
      await arrow(page, key)
      const name = expected[index] ?? ''
      await expect(radio(page, name), `${key} moves focus to ${name}`).toBeFocused()
      await expectPicked(page, name, `${key} picks ${name}`)
    }
  })

  test('ArrowLeft and ArrowUp move focus and the pick to the previous radio, and wrap at the start', async ({
    page,
  }) => {
    await tabIntoGroup(page, STARTING)
    const keys = ['ArrowLeft', 'ArrowUp', 'ArrowLeft', 'ArrowUp']
    const expected = ['Binary', 'Hex', 'Base64', 'Binary']
    for (const [index, key] of keys.entries()) {
      await arrow(page, key)
      const name = expected[index] ?? ''
      await expect(radio(page, name), `${key} moves focus to ${name}`).toBeFocused()
      await expectPicked(page, name, `${key} picks ${name}`)
    }
  })

  test('Space and Enter change nothing on the picked radio, and focus stays', async ({ page }) => {
    await tabIntoGroup(page, STARTING)
    await page.keyboard.press('Space')
    await expect(radio(page, STARTING), 'Space leaves focus on the radio').toBeFocused()
    await expectPicked(page, STARTING, 'Space on the picked radio keeps it picked')
    await page.keyboard.press('Enter')
    await expect(radio(page, STARTING), 'Enter leaves focus on the radio').toBeFocused()
    await expectPicked(page, STARTING, 'Enter changes nothing')
    // Still in the dialog: Enter is no submit.
    await expect(group(page)).toBeVisible()
  })

  test('a click picks a radio and focuses it, and the arrow keys go on from there', async ({ page }) => {
    await radio(page, 'Binary').click()
    await expectPicked(page, 'Binary', 'a click picks the radio')
    await expect(radio(page, 'Binary'), 'a click focuses the radio').toBeFocused()
    await arrow(page, 'ArrowLeft')
    await expect(radio(page, 'Hex')).toBeFocused()
    await expectPicked(page, 'Hex', 'ArrowLeft goes on from the clicked radio')
  })

  test('a click on the label text picks its radio', async ({ page }) => {
    await group(page).getByText('Hex', { exact: true }).click()
    await expectPicked(page, 'Hex', 'a click on the text picks the radio')
    await expect(radio(page, STARTING)).not.toBeChecked()
  })

  test('only one radio is picked at a time, through a mix of keys and clicks', async ({ page }) => {
    await tabIntoGroup(page, STARTING)
    await arrow(page, 'ArrowRight')
    await radio(page, 'Binary').click()
    await arrow(page, 'ArrowRight')
    await expectPicked(page, 'Base64', 'Binary, then ArrowRight wraps to Base64')
    const checked = await Promise.all(OPTIONS.map((name) => radio(page, name).isChecked()))
    expect(checked.filter(Boolean), 'exactly one radio is checked').toHaveLength(1)
  })
})
