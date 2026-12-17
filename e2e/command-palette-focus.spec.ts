import { expect, type Locator, type Page, test } from '@playwright/test'

import { TOOL_ROUTES } from '../scripts/dioxus/tool-routes'

/**
 * The command palette combobox's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §1). It reads only the DOM contract: the dialog, the
 * `combobox` search field, the `listbox` and its `option`s, `aria-expanded`,
 * `aria-controls`, `aria-activedescendant` and `aria-selected`.
 *
 * It opens the palette on a Tool route, from the header's Search button and with
 * Control+K from one of the Tool's fields, so it needs no home page. It does not
 * assert how the palette is drawn or animated, or how the page behind it is
 * hidden from assistive technology.
 *
 * Where focus goes after Control+K closes it is not asserted: React's toggle skips the restore that Escape, a
 * pick and a click outside go through.
 *
 * The highlight never moves on Home or End: they are the search field's, and move
 * its caret. Enter, Escape and the arrows are the keys the palette takes.
 */

const ROUTE = '/tools/word-counter'

const DIALOG = '[role="dialog"]'

const NAMES = TOOL_ROUTES.map((tool) => tool.name)

const searchButton = (page: Page): Locator =>
  page.getByRole('button', { includeHidden: true, name: /^Search/ }).filter({ hasText: 'K' })

/** A field of the Tool itself, behind the palette: where focus has to come back to. */
const toolField = (page: Page): Locator => page.locator('[data-slot="tool-surface"] textarea').first()

const dialog = (page: Page): Locator => page.locator(DIALOG)
const search = (page: Page): Locator => dialog(page).getByRole('combobox', { name: 'Search tools' })
const listbox = (page: Page): Locator => dialog(page).getByRole('listbox', { name: 'Search results' })
const options = (page: Page): Locator => listbox(page).getByRole('option')
const option = (page: Page, name: string): Locator =>
  options(page).filter({ has: page.getByText(name, { exact: true }) })

/** The one highlighted option is `name`: selected, and the one the field points at. */
const expectHighlight = async (page: Page, name: string): Promise<void> => {
  const highlighted = option(page, name)
  await expect(highlighted, `${name} is selected`).toHaveAttribute('aria-selected', 'true')
  await expect(listbox(page).locator('[aria-selected="true"]'), 'only one option is selected').toHaveCount(1)
  const id = await highlighted.getAttribute('id')
  expect(id, 'the option has an id').toBeTruthy()
  await expect(search(page), `the field points at ${name}`).toHaveAttribute('aria-activedescendant', id!)
  await expect(search(page), 'focus stays in the field').toBeFocused()
  await expect(highlighted, `${name} is scrolled into the list`).toBeInViewport({ ratio: 0.9 })
}

/** The list holds exactly these Tools, in this order. */
const expectListed = async (page: Page, names: Array<string>): Promise<void> => {
  await expect(options(page)).toHaveCount(names.length)
  await expect(options(page)).toContainText(names)
}

const expectOpen = async (page: Page): Promise<void> => {
  await expect(dialog(page)).toBeVisible()
  await expect(search(page), 'the search field takes focus').toBeFocused()
}

const expectClosed = async (page: Page): Promise<void> => {
  await expect(dialog(page), 'the palette is gone from the DOM').toHaveCount(0)
}

const openFromButton = async (page: Page): Promise<void> => {
  await searchButton(page).focus()
  await expect(searchButton(page)).toBeFocused()
  await page.keyboard.press('Enter')
  await expectOpen(page)
}

const openFromField = async (page: Page): Promise<void> => {
  await toolField(page).focus()
  await expect(toolField(page)).toBeFocused()
  await page.keyboard.press('Control+k')
  await expectOpen(page)
}

test.describe('Command palette keyboard and focus journey', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(ROUTE)
    await expect(toolField(page)).toBeVisible({ timeout: 15_000 })
    await expect(searchButton(page)).toBeVisible()
    await expectClosed(page)
  })

  test('opens as a dialog with the search field focused and every Tool listed, the first highlighted', async ({
    page,
  }) => {
    await openFromButton(page)
    await expect(dialog(page)).toHaveAccessibleName('Search tools')
    await expect(dialog(page)).toHaveAccessibleDescription(
      'Search the catalog of developer tools. Use arrow keys to navigate, Enter to open.',
    )
    await expect(search(page)).toHaveValue('')
    await expect(search(page)).toHaveAttribute('placeholder', 'Search tools...')
    await expect(search(page)).toHaveAttribute('aria-expanded', 'true')
    await expect(search(page)).toHaveAttribute('aria-autocomplete', 'list')
    const listId = await listbox(page).getAttribute('id')
    expect(listId, 'the list has an id').toBeTruthy()
    await expect(search(page)).toHaveAttribute('aria-controls', listId!)
    await expectListed(page, NAMES)
    await expectHighlight(page, NAMES[0]!)
  })

  test('Escape closes it and gives focus back to the Search button', async ({ page }) => {
    await openFromButton(page)
    await page.keyboard.press('Escape')
    await expectClosed(page)
    await expect(searchButton(page)).toBeFocused()
  })

  test('Control+K opens it from a field, Escape gives focus back to the field and Control+K closes it', async ({
    page,
  }) => {
    await openFromField(page)
    await page.keyboard.press('Escape')
    await expectClosed(page)
    await expect(toolField(page)).toBeFocused()

    await openFromField(page)
    await page.keyboard.press('Control+k')
    await expectClosed(page)
  })

  test('the arrow keys move the highlight, wrap at both ends and keep it in view', async ({ page }) => {
    await openFromButton(page)
    await page.keyboard.press('ArrowDown')
    await expectHighlight(page, NAMES[1]!)
    await page.keyboard.press('ArrowUp')
    await expectHighlight(page, NAMES[0]!)
    await page.keyboard.press('ArrowUp')
    await expectHighlight(page, NAMES.at(-1)!)
    await page.keyboard.press('ArrowDown')
    await expectHighlight(page, NAMES[0]!)
    for (let step = 1; step <= 12; step += 1) await page.keyboard.press('ArrowDown')
    await expectHighlight(page, NAMES[12]!)
    await expect(options(page).first(), 'the list scrolled with the highlight').not.toBeInViewport()
  })

  test("Home and End move the field's caret and leave the highlight", async ({ page }) => {
    await openFromButton(page)
    await search(page).pressSequentially('json')
    await page.keyboard.press('ArrowDown')
    const second = await options(page).nth(1).getAttribute('id')
    const caret = () => search(page).evaluate((el: HTMLInputElement) => el.selectionStart)

    await page.keyboard.press('Home')
    await expect.poll(caret, { message: 'Home puts the caret at the start' }).toBe(0)
    await expect(search(page)).toHaveAttribute('aria-activedescendant', second!)
    await page.keyboard.press('End')
    await expect.poll(caret, { message: 'End puts the caret at the end' }).toBe(4)
    await expect(search(page)).toHaveAttribute('aria-activedescendant', second!)
    await expect(options(page).nth(1)).toHaveAttribute('aria-selected', 'true')
  })

  test('typing filters by name or category, ignoring case and outer spaces, and highlights the first', async ({
    page,
  }) => {
    const found = (query: string) =>
      TOOL_ROUTES.filter((tool) => [tool.name, tool.category].some((text) => text.toLowerCase().includes(query))).map(
        (tool) => tool.name,
      )
    await openFromButton(page)
    await page.keyboard.press('ArrowDown')
    await page.keyboard.press('ArrowDown')

    await search(page).fill('  BASE64 ')
    await expectListed(page, found('base64'))
    await expectHighlight(page, found('base64')[0]!)

    await page.keyboard.press('ArrowDown')
    await search(page).fill('encoding')
    await expectListed(page, found('encoding'))
    await expectHighlight(page, found('encoding')[0]!)

    await search(page).fill('   ')
    await expectListed(page, NAMES)
  })

  test('a search that finds nothing says so, takes no pick and still closes on Escape', async ({ page }) => {
    await openFromButton(page)
    await search(page).fill('no such tool')
    await expect(options(page)).toHaveCount(0)
    await expect(listbox(page), 'the list stays, empty').toHaveCount(1)
    await expect(dialog(page).getByText('No tools found', { exact: true })).toBeVisible()
    await expect(search(page)).toHaveAttribute('aria-expanded', 'false')
    await expect(search(page)).not.toHaveAttribute('aria-activedescendant')

    await page.keyboard.press('ArrowDown')
    await page.keyboard.press('ArrowUp')
    await page.keyboard.press('Enter')
    await expectOpen(page)
    await expect(page).toHaveURL(new RegExp(`${ROUTE}$`))
    await page.keyboard.press('Escape')
    await expectClosed(page)
    await expect(searchButton(page)).toBeFocused()
  })

  test('it opens afresh: no search text and the first Tool highlighted', async ({ page }) => {
    await openFromButton(page)
    await search(page).fill('json')
    await page.keyboard.press('ArrowDown')
    await page.keyboard.press('ArrowDown')
    await page.keyboard.press('Escape')
    await expectClosed(page)

    await openFromButton(page)
    await expect(search(page)).toHaveValue('')
    await expectListed(page, NAMES)
    await expectHighlight(page, NAMES[0]!)
  })

  test('Enter opens the highlighted Tool, closes the palette and gives focus back', async ({ page }) => {
    await openFromButton(page)
    await search(page).fill('base64')
    await page.keyboard.press('ArrowDown')
    await expectHighlight(page, 'Base64 Codec')
    await page.keyboard.press('Enter')
    await expect(page, 'the highlighted Tool, not the first found').toHaveURL(/\/tools\/base64-codec$/)
    await expectClosed(page)
    await expect(searchButton(page)).toBeFocused()
  })

  test('hovering an option highlights it, and a click opens it', async ({ page }) => {
    await openFromButton(page)
    const third = NAMES[2]!
    await option(page, third).hover()
    await expectHighlight(page, third)
    await page.keyboard.press('ArrowDown')
    await expectHighlight(page, NAMES[3]!)

    await search(page).fill('uuid generator')
    await option(page, 'UUID Generator').click()
    await expect(page).toHaveURL(/\/tools\/uuid-generator$/)
    await expectClosed(page)
    await expect(searchButton(page)).toBeFocused()
  })

  test('Tab and Shift+Tab keep focus in the search field', async ({ page }) => {
    await openFromButton(page)
    for (const key of ['Tab', 'Tab', 'Shift+Tab', 'Shift+Tab']) {
      await page.keyboard.press(key)
      await expect(search(page), `${key} leaves focus in the field`).toBeFocused()
    }
  })

  test('a click outside closes it without a pick and gives focus back', async ({ page }) => {
    await openFromButton(page)
    // React's dialog starts to listen for an outside press in a timer after it mounts.
    await page.evaluate(() => new Promise((resolve) => setTimeout(resolve, 0)))
    await page.mouse.click(10, 300)
    await expectClosed(page)
    await expect(page).toHaveURL(new RegExp(`${ROUTE}$`))
    await expect(searchButton(page)).toBeFocused()
  })
})
