import { expect, type Locator, type Page, test } from '@playwright/test'

/**
 * The checkbox primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §2). It reads only the DOM contract: the `checkbox`
 * role, its accessible name and its checked state. Radix draws a checkbox as a
 * `button` with `aria-checked`, and a native `<input type="checkbox">` has
 * `checked`; the role exposes both as the same state, so the journey is the same
 * for both builds.
 *
 * Two Tools, each for what the other cannot show:
 * - Chmod Calculator: nine checkboxes in a grid, each named by an `aria-label`
 *   alone, and a state that is the owner's, which the octal box and the presets
 *   change from outside the checkbox;
 * - YAML Formatter: one named by the text of a wrapping `<label>`.
 *
 * It checks what any build of the checkbox owes. Enter is checked as doing
 * nothing: Radix keeps a checkbox off Enter on purpose, and a native one has no
 * Enter action outside a form. Not asserted, because the builds differ on
 * purpose or the browsers do: a focus ring (neither build draws one) and which
 * element a Tab leaves the grid for.
 */

const CHMOD = '/tools/chmod-calculator'
const YAML = '/tools/yaml-formatter'

const GROUPS = ['owner', 'group', 'other'] as const
const PERMS = ['read', 'write', 'execute'] as const

/** The grid's checkboxes in reading order, as they are named. */
const GRID = GROUPS.flatMap((group) => PERMS.map((perm) => `${group} ${perm} permission`))

const box = (page: Page, name: string): Locator => page.getByRole('checkbox', { exact: true, name })
const octal = (page: Page): Locator => page.getByPlaceholder('755')
const symbolic = (page: Page): Locator => page.getByPlaceholder('rwxr-xr-x')

/** What 755 checks, in the grid's order. */
const STARTING = [true, true, true, true, false, true, true, false, true]

/** Reads the whole grid, so a check that one box changed also says that no other did. */
const readGrid = (page: Page): Promise<Array<boolean>> => Promise.all(GRID.map((name) => box(page, name).isChecked()))

const expectGrid = (page: Page, expected: Array<boolean>, message: string): Promise<void> =>
  expect.poll(() => readGrid(page), { message }).toEqual(expected)

/** Presses `key` with focus on the checkbox named `name`, and checks that focus is still there. */
const press = async (page: Page, name: string, key: string): Promise<void> => {
  await page.keyboard.press(key)
  await expect(box(page, name), `${key} leaves focus on the checkbox`).toBeFocused()
}

test.describe('Checkbox keyboard and focus journey: Chmod Calculator', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(CHMOD)
    await expect(box(page, GRID[0] ?? '')).toBeVisible({ timeout: 15_000 })
  })

  test('there are nine, each named by its group and permission, and they start as 755 sets them', async ({ page }) => {
    await expect(page.getByRole('checkbox')).toHaveCount(9)
    for (const name of GRID) await expect(box(page, name)).toBeVisible()
    await expectGrid(page, STARTING, 'the grid starts as 755')
  })

  test('Tab goes from one checkbox to the next in reading order, and Shift+Tab goes back', async ({ page }) => {
    // The first box is entered with Tab, from the symbolic box before it, not focused by a call.
    await symbolic(page).focus()
    await page.keyboard.press('Tab')
    await expect(box(page, 'owner read permission'), 'Tab: from the symbolic box into the grid').toBeFocused()
    for (const name of GRID.slice(1)) {
      await page.keyboard.press('Tab')
      await expect(box(page, name), `Tab: ${name}`).toBeFocused()
    }
    // The grid is no trap: Tab leaves the last box, and Shift+Tab comes back to it.
    const last = GRID[GRID.length - 1] ?? ''
    await page.keyboard.press('Tab')
    await expect(box(page, last), 'Tab leaves the last box').not.toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(box(page, last), 'Shift+Tab comes back to the last box').toBeFocused()
    for (const name of GRID.slice(0, -1).reverse()) {
      await page.keyboard.press('Shift+Tab')
      await expect(box(page, name), `Shift+Tab: ${name}`).toBeFocused()
    }
    await page.keyboard.press('Shift+Tab')
    await expect(symbolic(page), 'Shift+Tab leaves the first box for the symbolic box').toBeFocused()
  })

  test('Space checks and unchecks it, focus stays, and what follows the grid follows it', async ({ page }) => {
    await box(page, 'owner execute permission').focus()
    await press(page, 'owner execute permission', 'Space')
    await expect(box(page, 'owner execute permission')).not.toBeChecked()
    await expectGrid(
      page,
      STARTING.map((on, i) => (i === 2 ? false : on)),
      'only owner execute changed',
    )
    await expect(octal(page)).toHaveValue('655')
    await expect(symbolic(page)).toHaveValue('rw-r-xr-x')

    await press(page, 'owner execute permission', 'Space')
    await expect(box(page, 'owner execute permission')).toBeChecked()
    await expectGrid(page, STARTING, 'it is back to 755')
    await expect(octal(page)).toHaveValue('755')
    await expect(symbolic(page)).toHaveValue('rwxr-xr-x')
  })

  test('Enter changes nothing, and focus stays', async ({ page }) => {
    await box(page, 'group write permission').focus()
    await press(page, 'group write permission', 'Enter')
    await expectGrid(page, STARTING, 'Enter did not toggle it')
    await expect(octal(page)).toHaveValue('755')
  })

  test('Escape changes nothing, and focus stays', async ({ page }) => {
    await box(page, 'group write permission').focus()
    await press(page, 'group write permission', 'Space')
    await expect(box(page, 'group write permission')).toBeChecked()
    await press(page, 'group write permission', 'Escape')
    await expect(box(page, 'group write permission')).toBeChecked()
    await expect(octal(page)).toHaveValue('775')
  })

  test('a click checks it and focuses it, and a key goes on from there', async ({ page }) => {
    await box(page, 'other write permission').click()
    await expect(box(page, 'other write permission')).toBeChecked()
    await expect(octal(page)).toHaveValue('757')
    await expect(box(page, 'other write permission'), 'the click focused it').toBeFocused()
    await press(page, 'other write permission', 'Space')
    await expect(box(page, 'other write permission')).not.toBeChecked()
    await expect(octal(page)).toHaveValue('755')
  })

  test('a checkbox follows the owner: a preset and the octal box set the whole grid', async ({ page }) => {
    await page.getByRole('button', { name: '400' }).click()
    await expectGrid(page, [true, false, false, false, false, false, false, false, false], 'the 400 preset')
    await octal(page).fill('644')
    await expectGrid(page, [true, true, false, true, false, false, true, false, false], 'octal 644')
    await page.getByRole('button', { name: '777' }).click()
    await expectGrid(
      page,
      GRID.map(() => true),
      'the 777 preset',
    )
    // A box the preset changed (644 had it off) still takes the next key.
    await box(page, 'other execute permission').focus()
    await press(page, 'other execute permission', 'Space')
    await expect(box(page, 'other execute permission')).not.toBeChecked()
    await expect(octal(page)).toHaveValue('776')
    await expect(symbolic(page)).toHaveValue('rwxrwxrw-')
  })
})

test.describe('Checkbox keyboard and focus journey: YAML Formatter', () => {
  const sortKeys = (page: Page): Locator => box(page, 'Sort Keys')

  test.beforeEach(async ({ page }) => {
    await page.goto(YAML)
    await expect(sortKeys(page)).toBeVisible({ timeout: 15_000 })
  })

  test('it is named by the text of its label, and starts unchecked', async ({ page }) => {
    await expect(sortKeys(page)).not.toBeChecked()
    await expect(page.getByRole('checkbox')).toHaveCount(1)
  })

  test('Tab enters it from the Indent select, and Space checks and unchecks it, focus staying', async ({ page }) => {
    await page.getByRole('combobox', { name: 'Indent' }).focus()
    await page.keyboard.press('Tab')
    await expect(sortKeys(page), 'Tab: from Indent into the checkbox').toBeFocused()
    await press(page, 'Sort Keys', 'Space')
    await expect(sortKeys(page)).toBeChecked()
    await press(page, 'Sort Keys', 'Space')
    await expect(sortKeys(page)).not.toBeChecked()
    // It is no trap: Shift+Tab leaves it for Indent, and Tab comes back to it.
    await page.keyboard.press('Shift+Tab')
    await expect(page.getByRole('combobox', { name: 'Indent' }), 'Shift+Tab leaves it for Indent').toBeFocused()
    await page.keyboard.press('Tab')
    await expect(sortKeys(page), 'Tab comes back to it').toBeFocused()
  })

  test('clicking the label text checks it too', async ({ page }) => {
    await page.getByText('Sort Keys', { exact: true }).click()
    await expect(sortKeys(page)).toBeChecked()
    await page.getByText('Sort Keys', { exact: true }).click()
    await expect(sortKeys(page)).not.toBeChecked()
  })

  test('Escape changes nothing, and focus stays', async ({ page }) => {
    await sortKeys(page).focus()
    await press(page, 'Sort Keys', 'Space')
    await press(page, 'Sort Keys', 'Escape')
    await expect(sortKeys(page)).toBeChecked()
  })
})
