import { expect, type Locator, type Page, test } from '@playwright/test'

import { TOOL_ROUTES } from '../scripts/dioxus/tool-routes'
import { openInDialog, seedDashboard } from './parity/layout-contract'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The tabs primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §4). It reads only the DOM contract: the `tablist`,
 * its `tab`s with `aria-selected`, and the `tabpanel` the selected tab names.
 * It checks what any build of Tabs owes, and does not assert:
 * - which element is the tablist's own tab stop before focus reaches it (a Radix tablist is a tab stop that hands
 *   focus to the selected tab; a roving `tabindex` makes the selected tab the stop itself). The journey only asks
 *   that Tab arrives on the selected tab;
 * - whether an inactive tab's panel is absent from the DOM (Radix) or present and hidden: `getByRole` skips both;
 * - which way an arrow goes. With two tabs, Left and Right both land on the other tab (the arrows wrap), so the
 *   journey cannot tell them apart; no Tool with more tabs is reachable without uploading files. The Dioxus
 *   primitive's native tests check the direction;
 * - the indicator under the tabs, and the entry animation of a panel.
 *
 * The Tool is IP Subnet Calculator: its one tablist has two tabs, "CIDR Notation" (selected on open, a field named
 * `cidr-input` in its panel) and "IP + Mask" (fields named `ip-input` and `mask-input`). Activation is automatic, as
 * in Radix: moving focus with an arrow selects.
 */

const ROUTE = '/tools/ip-subnet-calculator'

const TOOL = TOOL_ROUTES.find((tool) => tool.key === 'ip-subnet-calculator')

const CIDR = 'CIDR Notation'
const MASK = 'IP + Mask'

const tablist = (page: Page): Locator => page.getByRole('tablist')
const tab = (page: Page, name: string): Locator => tablist(page).getByRole('tab', { exact: true, name })
/** The panel the tab `name` labels. `getByRole` skips a hidden panel, so an inactive one never matches. */
const panel = (page: Page, name: string): Locator => page.getByRole('tabpanel', { exact: true, name })
const cidrField = (page: Page): Locator => page.locator('input[name="cidr-input"]')
const ipField = (page: Page): Locator => page.locator('input[name="ip-input"]')
const maskField = (page: Page): Locator => page.locator('input[name="mask-input"]')

/** Exactly one tab is selected, and the panel it names is the only one showing, with only its own fields showing. */
const expectSelected = async (page: Page, name: string): Promise<void> => {
  const other = name === CIDR ? MASK : CIDR
  await expect(tab(page, name), `${name} is selected`).toHaveAttribute('aria-selected', 'true')
  await expect(tab(page, other), `${other} is not selected`).toHaveAttribute('aria-selected', 'false')
  await expect(page.getByRole('tabpanel'), 'one panel shows').toHaveCount(1)
  const shown = panel(page, name)
  await expect(shown, `the panel is named by ${name}`).toBeVisible()
  // The name comes from the tab by reference, not from a label of the panel's own.
  const tabId = await tab(page, name).getAttribute('id')
  expect(tabId, `${name} has an id for its panel to name`).toBeTruthy()
  await expect(shown, `${name} labels its panel`).toHaveAttribute('aria-labelledby', tabId ?? '')
  // The fields are in the panel, and the other tab's do not show. `toBeHidden` holds for a field that is not in the
  // DOM (Radix) and for one in a hidden panel.
  const own = name === CIDR ? [cidrField(page)] : [ipField(page), maskField(page)]
  const others = name === CIDR ? [ipField(page), maskField(page)] : [cidrField(page)]
  for (const field of own) await expect(shown.locator(field), `${name}'s fields are in its panel`).toBeVisible()
  for (const field of others) await expect(field, `${other}'s fields do not show`).toBeHidden()
}

/** Whether the panel itself, or its first field, has focus: the two stops a panel may offer first. */
const onPanelStop = (page: Page): Promise<boolean> =>
  panel(page, CIDR).evaluate(
    (el) => el === document.activeElement || el.querySelector('input') === document.activeElement,
  )

/** Presses `key` with focus on a tab, and checks that focus and selection both landed on `expected`. */
const pressTo = async (page: Page, key: string, expected: string): Promise<void> => {
  await page.keyboard.press(key)
  await expect(tab(page, expected), `${key} moves focus to ${expected}`).toBeFocused()
  await expectSelected(page, expected)
}

const suite = (name: string, setup: (page: Page) => Promise<void>) => {
  test.describe(name, () => {
    test.beforeEach(async ({ page }) => {
      await setup(page)
      await expect(tablist(page)).toBeVisible({ timeout: 15_000 })
    })

    test("a tablist of two tabs, the first selected, its panel named by it and the other tab's fields not showing", async ({
      page,
    }) => {
      await expect(tablist(page).getByRole('tab'), 'two tabs').toHaveCount(2)
      await expect(tablist(page).getByRole('tab').first(), 'in reading order').toHaveText(CIDR)
      await expectSelected(page, CIDR)
      await expect(cidrField(page)).toHaveValue('192.168.1.0/24')
    })

    test('the selected tab names the panel it controls, and the panel is named by it', async ({ page }) => {
      // Only the selected tab's panel has to exist: Radix removes the others, so an inactive tab's `aria-controls` may
      // point at nothing there. A click on the selected tab does nothing (Radix gives it `pointer-events: none`).
      for (const name of [CIDR, MASK, CIDR]) {
        if ((await tab(page, name).getAttribute('aria-selected')) !== 'true') await tab(page, name).click()
        await expectSelected(page, name)
        const controls = await tab(page, name).getAttribute('aria-controls')
        expect(controls, `${name} has aria-controls`).toBeTruthy()
        expect(controls, `${name} controls a panel, not itself`).not.toBe(await tab(page, name).getAttribute('id'))
        await expect(panel(page, name), `${name} controls the panel showing`).toHaveAttribute('id', controls ?? '')
      }
    })

    test('ArrowRight and ArrowLeft move focus to the next tab and select it, wrapping at both ends', async ({
      page,
    }) => {
      await tab(page, CIDR).focus()
      await expect(tab(page, CIDR)).toBeFocused()
      await pressTo(page, 'ArrowRight', MASK)
      await pressTo(page, 'ArrowRight', CIDR)
      await pressTo(page, 'ArrowLeft', MASK)
      await pressTo(page, 'ArrowLeft', CIDR)
    })

    test('Home and End go to the first and last tab and select it', async ({ page }) => {
      await tab(page, CIDR).focus()
      await pressTo(page, 'End', MASK)
      await pressTo(page, 'End', MASK)
      await pressTo(page, 'Home', CIDR)
      await pressTo(page, 'Home', CIDR)
    })

    test('ArrowUp, ArrowDown, Escape, Enter and Space leave the tablist where it is', async ({ page }) => {
      await tab(page, CIDR).focus()
      for (const key of ['ArrowDown', 'ArrowUp', 'Escape', 'Enter', 'Space']) {
        await page.keyboard.press(key)
        await expect(tab(page, CIDR), `${key} leaves focus on the tab`).toBeFocused()
        await expectSelected(page, CIDR)
      }
      await pressTo(page, 'ArrowRight', MASK)
      for (const key of ['ArrowDown', 'ArrowUp', 'Escape', 'Enter', 'Space']) {
        await page.keyboard.press(key)
        await expect(tab(page, MASK), `${key} leaves focus on the tab`).toBeFocused()
        await expectSelected(page, MASK)
      }
    })

    test('Tab goes from the tab into its panel, and Shift+Tab comes back to the tab', async ({ page }) => {
      await tab(page, CIDR).focus()
      await page.keyboard.press('Tab')
      await expect
        .poll(() => onPanelStop(page), { message: 'Tab lands on the panel, or on its first field' })
        .toBe(true)
      await expect(tab(page, CIDR), 'focus left the tab').not.toBeFocused()
      // The panel is a tab stop of its own, as in Radix, or its first field is. Either way a second Tab ends in the field.
      if (!(await cidrField(page).evaluate((el) => el === document.activeElement))) await page.keyboard.press('Tab')
      await expect(cidrField(page), "the next stop is the panel's field").toBeFocused()
      // Back the way it came: through the panel, if it is a stop of its own, and then onto the tab.
      const onTab = () => tab(page, CIDR).evaluate((el) => el === document.activeElement)
      for (let press = 0; press < 2 && !(await onTab()); press++) await page.keyboard.press('Shift+Tab')
      await expect.poll(onTab, { message: 'Shift+Tab goes back to the tab, and no further' }).toBe(true)
    })

    test('Tab from the IP + Mask tab reaches its fields, in order', async ({ page }) => {
      await tab(page, CIDR).focus()
      await pressTo(page, 'ArrowRight', MASK)
      await page.keyboard.press('Tab')
      // The panel is a stop of its own, as in Radix, or its first field is.
      if (!(await ipField(page).evaluate((el) => el === document.activeElement))) await page.keyboard.press('Tab')
      await expect(ipField(page), 'the first field is the next stop').toBeFocused()
      await page.keyboard.press('Tab')
      await expect(maskField(page), 'then the second').toBeFocused()
    })

    test('Tab out of the tablist and back lands on the selected tab, not the first', async ({ page }) => {
      await tab(page, CIDR).focus()
      await pressTo(page, 'ArrowRight', MASK)
      await page.keyboard.press('Shift+Tab')
      await expect
        .poll(() => tablist(page).evaluate((el) => !el.contains(document.activeElement)), {
          message: 'focus left the tablist, and is not on the tablist itself',
        })
        .toBe(true)
      await page.keyboard.press('Tab')
      await expect(tab(page, MASK), 'Tab arrives on the selected tab').toBeFocused()
      await expectSelected(page, MASK)
    })

    test('a click selects a tab, moves focus to it and shows its panel', async ({ page }) => {
      await tab(page, MASK).click()
      await expect(tab(page, MASK)).toBeFocused()
      await expectSelected(page, MASK)
      await tab(page, CIDR).click()
      await expect(tab(page, CIDR)).toBeFocused()
      await expectSelected(page, CIDR)
    })

    test('a key after a click works from the clicked tab', async ({ page }) => {
      await tab(page, MASK).click()
      await pressTo(page, 'ArrowLeft', CIDR)
      await pressTo(page, 'End', MASK)
    })
  })
}

suite('Tabs keyboard and focus journey (on the page: IP Subnet Calculator)', async (page) => {
  await page.goto(ROUTE)
})

test.describe('Tabs over an open dialog (IP Subnet Calculator)', () => {
  // The dialog opens from the Tool's tile on a dashboard that holds only that Tool.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  const openDialog = async (page: Page): Promise<Locator> => {
    expect(TOOL, 'IP Subnet Calculator is in the registry').toBeDefined()
    await seedDashboard(page, TOOL!)
    await page.goto('/')
    return openInDialog(page, TOOL!)
  }

  test('the arrow keys move focus and selection inside the dialog, which stays open', async ({ page }) => {
    const dialog = await openDialog(page)
    await expect(tablist(page)).toBeVisible()
    await tab(page, CIDR).focus()
    await pressTo(page, 'ArrowRight', MASK)
    await pressTo(page, 'Home', CIDR)
    await expect(dialog, 'the dialog is still open').toBeVisible()
  })

  test('Escape on a tab closes the dialog', async ({ page }) => {
    await openDialog(page)
    await tab(page, CIDR).focus()
    await pressTo(page, 'ArrowRight', MASK)
    await page.keyboard.press('Escape')
    // A CSS selector also matches a hidden node, so a dialog that is only hidden still counts.
    await expect(page.locator('[role="dialog"]'), "Escape is the dialog's: the tabs do not take it").toHaveCount(0)
  })
})
