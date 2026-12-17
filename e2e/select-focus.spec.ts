import { expect, type Locator, type Page, test } from '@playwright/test'

import { TOOL_ROUTES } from '../scripts/dioxus/tool-routes'
import { openInDialog, seedDashboard } from './parity/layout-contract'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The select primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §4). It reads only the DOM contract: the `combobox`
 * trigger, the `listbox` and its `option`s, `aria-expanded` and `aria-selected`.
 * It checks what any build of the select owes, and does not assert:
 * - how the page behind an open list is treated (React's Radix hides it from
 *   assistive technology; the trigger is therefore found with `includeHidden`);
 * - where the open list is placed;
 * - a click on the dialog's own content while a list is open over it: React's list stays open there, though it
 *   closes on a click anywhere on the page itself, which the journey does check.
 *
 * The Tool is String Escape/Unescape: its one select, "Escape format", has five
 * options (HTML, JavaScript, JSON, URL, XML) with distinct initials, so a typed
 * letter picks one option. HTML is the default.
 */

const ROUTE = '/tools/string-escape-unescape'

const TOOL = TOOL_ROUTES.find((tool) => tool.key === 'string-escape-unescape')

/** CSS selectors also match hidden nodes, `getByRole` skips them: a closed list has to leave the DOM. */
const LISTBOX = '[role="listbox"]'

const trigger = (page: Page): Locator =>
  page.getByRole('combobox', { exact: true, includeHidden: true, name: 'Escape format' })
const listbox = (page: Page): Locator => page.locator(LISTBOX)
/** An option inside the list, so one drawn anywhere else does not count. */
const option = (page: Page, name: string): Locator => listbox(page).getByRole('option', { exact: true, name })

/** Whether the element has focus. Waits for it, because a list moves focus a moment after it opens. */
const expectFocusOnOption = (page: Page, name: string, message: string): Promise<void> =>
  expect(option(page, name), message).toBeFocused()

const expectClosed = async (page: Page): Promise<void> => {
  await expect(
    page.getByRole('combobox', { exact: true, name: 'Escape format' }),
    'the trigger is exposed to assistive technology again',
  ).toBeVisible()
  await expect(listbox(page), 'the list is gone from the DOM').toHaveCount(0)
  await expect(trigger(page), 'the trigger says it is collapsed').toHaveAttribute('aria-expanded', 'false')
}

/** Focuses the trigger and presses `key` to open the list, on the selected option. */
const openWith = async (page: Page, key: string, selected: string): Promise<void> => {
  await trigger(page).focus()
  await expect(trigger(page)).toBeFocused()
  await page.keyboard.press(key)
  await expect(listbox(page), `${key} opens the list`).toBeVisible()
  await expect(trigger(page), 'the trigger says it is expanded').toHaveAttribute('aria-expanded', 'true')
  await expectFocusOnOption(page, selected, `focus is on the selected option, ${selected}`)
}

const suite = (name: string, setup: (page: Page) => Promise<void>) => {
  test.describe(name, () => {
    test.beforeEach(async ({ page }) => {
      await setup(page)
      await expect(trigger(page)).toBeVisible({ timeout: 15_000 })
      await expectClosed(page)
    })

    test('the trigger is a collapsed combobox named "Escape format", showing the selected option', async ({ page }) => {
      await expect(trigger(page)).toHaveText('HTML')
      await expect(listbox(page), 'no list is rendered while closed').toHaveCount(0)
    })

    for (const key of ['Enter', 'Space', 'ArrowDown', 'ArrowUp']) {
      test(`${key} on the trigger opens the list with focus on the selected option`, async ({ page }) => {
        await openWith(page, key, 'HTML')
        await expect(option(page, 'HTML'), 'the selected option says so').toHaveAttribute('aria-selected', 'true')
        await expect(option(page, 'JSON')).toHaveAttribute('aria-selected', 'false')
        await expect(listbox(page).getByRole('option'), 'every option is listed').toHaveCount(5)
      })
    }

    for (const key of ['Space', 'ArrowDown', 'ArrowUp']) {
      test(`${key} on the trigger reopens the list on a pick that is not the first option`, async ({ page }) => {
        await openWith(page, 'Enter', 'HTML')
        await page.keyboard.press('End')
        await expectFocusOnOption(page, 'XML', 'focus is on XML')
        await page.keyboard.press('Enter')
        await expectClosed(page)
        await openWith(page, key, 'XML')
      })
    }

    test('arrow keys, Home and End move focus between options, and stop at the ends', async ({ page }) => {
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('ArrowUp')
      await expectFocusOnOption(page, 'HTML', 'ArrowUp stops at the first option')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JavaScript', 'ArrowDown moves to the next option')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JSON', 'ArrowDown again')
      await page.keyboard.press('ArrowUp')
      await expectFocusOnOption(page, 'JavaScript', 'ArrowUp moves back')
      await page.keyboard.press('End')
      await expectFocusOnOption(page, 'XML', 'End moves to the last option')
      await expect(trigger(page), 'moving focus does not pick').toHaveText('HTML')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'XML', 'ArrowDown stops at the last option')
      // A focus that wrapped round to HTML would show here: ArrowUp from XML is URL, from HTML it is HTML.
      await page.keyboard.press('ArrowUp')
      await expectFocusOnOption(page, 'URL', 'ArrowUp from the last option goes to the one before it')
      await page.keyboard.press('End')
      await expectFocusOnOption(page, 'XML', 'End goes back to the last option')
      await page.keyboard.press('Home')
      await expectFocusOnOption(page, 'HTML', 'Home moves to the first option')
      await expect(option(page, 'HTML'), 'moving focus does not pick').toHaveAttribute('aria-selected', 'true')
      await expect(listbox(page)).toBeVisible()
    })

    test('typing jumps to the first option that starts with the letter', async ({ page }) => {
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('u')
      await expectFocusOnOption(page, 'URL', 'u jumps to URL')
      await expect(trigger(page), 'a jump does not pick').toHaveText('HTML')
      await page.keyboard.press('Escape')
      await expectClosed(page)
      await expect(trigger(page), 'a jump does not pick').toHaveText('HTML')

      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('x')
      await expectFocusOnOption(page, 'XML', 'x jumps to XML')
      await expect(trigger(page), 'a jump does not pick').toHaveText('HTML')
      await page.keyboard.press('Escape')
      await expectClosed(page)

      // JavaScript and JSON both start with j: the first one wins.
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('j')
      await expectFocusOnOption(page, 'JavaScript', 'j jumps to the first option that starts with j')
      await expect(trigger(page), 'a jump does not pick').toHaveText('HTML')
      await page.keyboard.press('Escape')
      await expectClosed(page)

      // Letters typed together are one search: js is JSON.
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.type('js')
      await expectFocusOnOption(page, 'JSON', 'js jumps to JSON')
      await expect(trigger(page), 'a jump does not pick').toHaveText('HTML')
      await page.keyboard.press('Escape')
      await expectClosed(page)
    })

    test('typing on the closed trigger picks the matching option without opening the list', async ({ page }) => {
      await trigger(page).focus()
      await page.keyboard.press('u')
      await expect(trigger(page), 'u picks URL').toHaveText('URL')
      await expectClosed(page)
      await expect(trigger(page), 'focus stays on the trigger').toBeFocused()
    })

    test('typing on the closed trigger picks the first of several matches', async ({ page }) => {
      // JavaScript and JSON both start with j.
      await trigger(page).focus()
      await page.keyboard.press('j')
      await expect(trigger(page), 'j picks the first option that starts with j').toHaveText('JavaScript')
      await expectClosed(page)
    })

    test('letters typed together on the closed trigger are one search', async ({ page }) => {
      await trigger(page).focus()
      await page.keyboard.type('js')
      await expect(trigger(page), 'js picks JSON').toHaveText('JSON')
      await expectClosed(page)
    })

    test('Tab reaches the trigger, which takes focus as a Tab stop', async ({ page }) => {
      // The Tool's header and toolbar come first: count Tab presses, not controls.
      for (let presses = 0; presses < 40; presses++) {
        await page.keyboard.press('Tab')
        if (await trigger(page).evaluate((el) => el === document.activeElement)) return
      }
      expect(false, 'Tab reached the trigger within 40 presses').toBe(true)
    })

    test('Enter on an option picks it, closes the list and returns focus to the trigger', async ({ page }) => {
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JavaScript', 'focus is on JavaScript')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JSON', 'focus is on JSON')
      await page.keyboard.press('Enter')
      await expectClosed(page)
      await expect(trigger(page), 'focus is back on the trigger').toBeFocused()
      await expect(trigger(page), 'the trigger shows the pick').toHaveText('JSON')

      await openWith(page, 'Enter', 'JSON')
      await expect(option(page, 'JSON'), 'the list reopens on the new pick').toHaveAttribute('aria-selected', 'true')
    })

    test('Space on an option picks it and returns focus to the trigger', async ({ page }) => {
      await openWith(page, 'Space', 'HTML')
      await page.keyboard.press('End')
      await expectFocusOnOption(page, 'XML', 'focus is on XML')
      await page.keyboard.press('Space')
      await expectClosed(page)
      await expect(trigger(page), 'focus is back on the trigger').toBeFocused()
      await expect(trigger(page)).toHaveText('XML')
    })

    test('Escape closes the list without picking, and returns focus to the trigger', async ({ page }) => {
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JavaScript', 'focus has moved off the selected option')
      await page.keyboard.press('Escape')
      await expectClosed(page)
      await expect(trigger(page), 'focus is back on the trigger').toBeFocused()
      await expect(trigger(page), 'nothing was picked').toHaveText('HTML')
    })

    test('Tab and Shift+Tab with the list open keep focus on an option, and the list open', async ({ page }) => {
      await openWith(page, 'Enter', 'HTML')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JavaScript', 'focus is on JavaScript')
      await page.keyboard.press('Tab')
      await expect(listbox(page), 'Tab leaves the list open').toBeVisible()
      await expectFocusOnOption(page, 'JavaScript', 'Tab leaves focus where it was')
      await page.keyboard.press('Shift+Tab')
      await expect(listbox(page), 'Shift+Tab leaves the list open').toBeVisible()
      await expectFocusOnOption(page, 'JavaScript', 'Shift+Tab leaves focus where it was')
    })

    test('a click on the trigger opens the list, and a click on an option picks it and returns focus', async ({
      page,
    }) => {
      await trigger(page).click()
      await expect(listbox(page)).toBeVisible()
      await expectFocusOnOption(page, 'HTML', 'focus is on the selected option')
      await option(page, 'URL').click()
      await expectClosed(page)
      await expect(trigger(page), 'focus is back on the trigger').toBeFocused()
      await expect(trigger(page)).toHaveText('URL')
    })

    test('a click outside closes the list without picking', async ({ page }) => {
      await trigger(page).click()
      await expect(listbox(page)).toBeVisible()
      await expectFocusOnOption(page, 'HTML', 'focus is on the selected option')
      // Focus is on another option than the selected one, so a dismissal that picks it would show.
      await page.keyboard.press('ArrowDown')
      await expectFocusOnOption(page, 'JavaScript', 'focus is on JavaScript')
      // Bottom-left corner: nothing there but the page.
      await page.mouse.click(4, (page.viewportSize()?.height ?? 720) - 4)
      await expectClosed(page)
      await expect(trigger(page), 'nothing was picked').toHaveText('HTML')
    })
  })
}

suite('Select keyboard and focus journey (on the page: String Escape/Unescape)', async (page) => {
  await page.goto(ROUTE)
})

test.describe('Select over an open dialog (String Escape/Unescape)', () => {
  // The dialog opens from the Tool's tile on a dashboard that holds only that Tool.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  const openDialog = async (page: Page): Promise<Locator> => {
    expect(TOOL, 'String Escape/Unescape is in the registry').toBeDefined()
    await seedDashboard(page, TOOL!)
    await page.goto('/')
    return openInDialog(page, TOOL!)
  }

  test('Escape closes only the list: the dialog stays open and focus returns to the trigger', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page).focus()
    await page.keyboard.press('Enter')
    await expect(listbox(page)).toBeVisible()
    await expectFocusOnOption(page, 'HTML', 'focus is on the selected option')

    await page.keyboard.press('Escape')
    await expectClosed(page)
    await expect(dialog, 'the dialog is still open').toBeVisible()
    await expect(trigger(page), 'focus is back on the trigger').toBeFocused()

    await page.keyboard.press('Escape')
    await expect(page.locator('[role="dialog"]'), 'a second Escape closes the dialog').toHaveCount(0)
  })

  test('a pick inside the dialog returns focus to the trigger and keeps the dialog open', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page).click()
    await expect(listbox(page)).toBeVisible()
    await option(page, 'JSON').click()
    await expectClosed(page)
    await expect(trigger(page)).toHaveText('JSON')
    await expect(trigger(page), 'focus is back on the trigger').toBeFocused()
    await expect(dialog).toBeVisible()
  })
})
