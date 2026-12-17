import { expect, type Locator, type Page, test } from '@playwright/test'

import { TOOL_ROUTES } from '../scripts/dioxus/tool-routes'
import { canvasOf } from './helpers/diagram'
import { openInDialog, seedDashboard } from './parity/layout-contract'
import { NO_HOME_REASON, parityHasHome } from './parity/tools'

/**
 * The dropdown menu primitive's keyboard and focus journey (docs/ux/parity.md →
 * Accessibility; ADR-0034 §4). It reads only the DOM contract: a `button` that
 * says `aria-haspopup="menu"` and `aria-expanded`, the `menu` it opens and its
 * `menuitem`s. It checks what any build of the menu owes, and does not assert:
 * - Enter on the trigger. On `main` it does nothing here: `motion`'s `whileTap`
 *   on the `Button` fires a `pointerdown` of its own on Enter, which toggles the
 *   menu a second time and shuts it. A menu button that Enter opens is right, so
 *   the hand-built menu does open on it (menu.md → Differences);
 * - how the page behind an open menu is treated (React's Radix hides it from
 *   assistive technology, so the trigger is found with `includeHidden`);
 * - where the open menu sits (React's is centred under the trigger, 4 px
 *   below it; the journey checks only that it opens under it);
 * - the animation, and the page's scroll lock.
 *
 * The Tool is DB Diagram, the only one on `main` with a dropdown menu: its toolbar
 * has two, "Import" (Import SQL, Import Schema, Import JSON) and "Export" (Export
 * SQL, Export Mermaid, Export TS, Export JSON). "Import" is used for most
 * checks; "Export" for typing, since its four items share one initial and
 * one prefix, which tells a search apart from a single letter.
 */

const ROUTE = '/tools/db-diagram'

const TOOL = TOOL_ROUTES.find((tool) => tool.key === 'db-diagram')

type MenuSpec = { items: Array<string>; name: string }

const IMPORT: MenuSpec = { items: ['Import SQL', 'Import Schema', 'Import JSON'], name: 'Import' }
const EXPORT: MenuSpec = { items: ['Export SQL', 'Export Mermaid', 'Export TS', 'Export JSON'], name: 'Export' }

/** CSS selectors also match hidden nodes, `getByRole` skips them: a closed menu has to leave the DOM. */
const MENU = '[role="menu"]'
/** A Tool's panels have buttons named "Import" too: a menu's trigger is the one that says it opens a menu. */
const MENU_BUTTON = '[aria-haspopup="menu"]'

/** The trigger is hidden from assistive technology while the menu is open, so it is found with `includeHidden`. */
const trigger = (page: Page, spec: MenuSpec): Locator =>
  page.getByRole('button', { exact: true, includeHidden: true, name: spec.name }).and(page.locator(MENU_BUTTON))
const menu = (page: Page): Locator => page.locator(MENU)
/** An item inside the menu, so one drawn anywhere else does not count. */
const item = (page: Page, name: string): Locator => menu(page).getByRole('menuitem', { exact: true, name })

/** Waits for focus, because a menu moves it a moment after it opens or a key is pressed. */
const expectFocusOnItem = (page: Page, name: string, message: string): Promise<void> =>
  expect(item(page, name), message).toBeFocused()

const expectClosed = async (page: Page, spec: MenuSpec): Promise<void> => {
  await expect(menu(page), 'the menu is gone from the DOM').toHaveCount(0)
  await expect(
    page.getByRole('button', { exact: true, name: spec.name }).and(page.locator(MENU_BUTTON)),
    'the trigger is exposed to assistive technology again',
  ).toBeVisible()
  await expect(trigger(page, spec), 'the trigger says it is collapsed').toHaveAttribute('aria-expanded', 'false')
}

const expectOpen = async (page: Page, spec: MenuSpec): Promise<void> => {
  await expect(menu(page), 'the menu is open').toBeVisible()
  await expect(trigger(page, spec), 'the trigger says it is expanded').toHaveAttribute('aria-expanded', 'true')
}

/** Focuses the trigger and presses `key` to open the menu, with focus on its first item. */
const openWith = async (page: Page, spec: MenuSpec, key: string): Promise<void> => {
  await trigger(page, spec).focus()
  await expect(trigger(page, spec)).toBeFocused()
  await page.keyboard.press(key)
  await expectOpen(page, spec)
  await expectFocusOnItem(page, spec.items[0] ?? '', `${key} puts focus on the first item`)
}

/** A press on the trigger opens the menu with focus on the menu itself, and on no item. */
const openWithClick = async (page: Page, spec: MenuSpec): Promise<void> => {
  await trigger(page, spec).click()
  await expectOpen(page, spec)
  await expect(menu(page), 'focus is on the menu itself').toBeFocused()
  await expect(menu(page).getByRole('menuitem').and(page.locator(':focus')), 'no item has focus yet').toHaveCount(0)
}

/**
 * Waits until what a key press has queued has run. A check that something did *not* move has to wait first:
 * a menu moves focus a moment after the key (Radix in a timer, the hand-built menu in a task), so a check made at once
 * would pass on a focus that is about to move.
 */
// Every action of the toolbar opens a panel with a test id that ends in "-panel": none open means nothing was picked.
const expectNothingPicked = async (page: Page, why: string): Promise<void> => {
  await expect(page.locator('[data-testid$="-panel"]'), why).toHaveCount(0)
}

// Import JSON opens a file chooser instead of a panel: this tells whether one has opened since.
const watchChooser = (page: Page): (() => boolean) => {
  let opened = false
  page.on('filechooser', () => {
    opened = true
  })
  return () => opened
}

// The names of the menu buttons that Tab reaches, until both are found: `focus()` in the other tests would not notice a trigger that is no Tab stop.
const menuStopsByTab = async (page: Page): Promise<Array<string>> => {
  const seen = new Set<string>()
  for (let press = 0; press < 150 && seen.size < 2; press += 1) {
    await page.keyboard.press('Tab')
    const name = await page.evaluate((selector) => {
      const active = document.activeElement
      return active?.matches(selector) ? (active.textContent ?? '').trim() : ''
    }, MENU_BUTTON)
    if (name) seen.add(name)
  }
  return [...seen].sort()
}

const settle = (page: Page): Promise<void> =>
  page.evaluate(
    () =>
      new Promise<void>((resolve) => {
        setTimeout(() => requestAnimationFrame(() => requestAnimationFrame(() => resolve())), 0)
      }),
  )

/**
 * Waits until an open menu hears a press outside it. React's Radix starts listening in a timer after the menu is in the
 * DOM, so a click made as soon as the menu shows can be lost.
 */
const settleOutsidePress = settle

/** Presses a key that should leave focus where it is, and waits for a move that would come late. */
const pressAndSettle = async (page: Page, key: string): Promise<void> => {
  await page.keyboard.press(key)
  await settle(page)
}

const waitForTool = async (page: Page): Promise<void> => {
  await expect(canvasOf(page)).toBeVisible({ timeout: 15_000 })
  await expect(trigger(page, IMPORT)).toBeVisible()
}

/** The menu's top edge is not above the trigger's bottom edge, and the two overlap sideways. */
const expectUnder = async (page: Page, spec: MenuSpec): Promise<void> => {
  const menuBox = await menu(page).boundingBox()
  const triggerBox = await trigger(page, spec).boundingBox()
  expect(menuBox, 'the menu has a box').not.toBeNull()
  expect(triggerBox, 'the trigger has a box').not.toBeNull()
  if (!menuBox || !triggerBox) return
  expect(menuBox.y, 'the menu opens under the trigger').toBeGreaterThanOrEqual(triggerBox.y + triggerBox.height - 1)
  expect(menuBox.x, 'it overlaps the trigger sideways').toBeLessThan(triggerBox.x + triggerBox.width)
  expect(menuBox.x + menuBox.width, 'it overlaps the trigger sideways').toBeGreaterThan(triggerBox.x)
}

const suite = (name: string, setup: (page: Page) => Promise<void>) => {
  test.describe(name, () => {
    test.beforeEach(async ({ page }) => {
      await setup(page)
      await waitForTool(page)
      await expectClosed(page, IMPORT)
      await expectClosed(page, EXPORT)
    })

    test('each trigger is a collapsed button that says it opens a menu', async ({ page }) => {
      for (const spec of [IMPORT, EXPORT]) {
        await expect(trigger(page, spec)).toHaveAttribute('aria-haspopup', 'menu')
        await expect(trigger(page, spec)).toHaveAttribute('aria-expanded', 'false')
      }
      await expect(menu(page), 'no menu is rendered while closed').toHaveCount(0)
    })

    for (const key of ['Space', 'ArrowDown']) {
      test(`${key} on the trigger opens the menu with focus on the first item`, async ({ page }) => {
        await openWith(page, IMPORT, key)
        const open = menu(page)
        await expect(open, 'the menu is named by its trigger').toHaveAccessibleName('Import')
        await expect(open).toHaveAttribute('aria-orientation', 'vertical')
        await expect(open.getByRole('menuitem'), 'every item is listed, in order').toHaveText(IMPORT.items)
        const id = await open.getAttribute('id')
        expect(id, 'the menu has an id to be pointed at').toBeTruthy()
        await expect(trigger(page, IMPORT), 'the trigger points at its menu').toHaveAttribute('aria-controls', id!)
        await expectUnder(page, IMPORT)
      })
    }

    test('ArrowUp on the trigger does not open the menu', async ({ page }) => {
      await trigger(page, IMPORT).focus()
      await pressAndSettle(page, 'ArrowUp')
      await expect(trigger(page, IMPORT), 'focus stays on the trigger').toBeFocused()
      await expectClosed(page, IMPORT)
    })

    test('the Export menu lists its four items', async ({ page }) => {
      await openWith(page, EXPORT, 'ArrowDown')
      await expect(menu(page).getByRole('menuitem')).toHaveText(EXPORT.items)
      await expect(menu(page)).toHaveAccessibleName('Export')
    })

    test('arrow keys, Home, End, PageUp and PageDown move focus between items, and stop at the ends', async ({
      page,
    }) => {
      await openWith(page, EXPORT, 'Space')
      await pressAndSettle(page, 'ArrowUp')
      await expectFocusOnItem(page, 'Export SQL', 'ArrowUp stops at the first item')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Export Mermaid', 'ArrowDown moves to the next item')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Export TS', 'ArrowDown again')
      await page.keyboard.press('ArrowUp')
      await expectFocusOnItem(page, 'Export Mermaid', 'ArrowUp moves back')
      await page.keyboard.press('End')
      await expectFocusOnItem(page, 'Export JSON', 'End moves to the last item')
      await pressAndSettle(page, 'ArrowDown')
      await expectFocusOnItem(page, 'Export JSON', 'ArrowDown stops at the last item')
      // A focus that wrapped round to Export SQL would show here: ArrowUp from JSON is TS, from SQL it is SQL.
      await page.keyboard.press('ArrowUp')
      await expectFocusOnItem(page, 'Export TS', 'ArrowUp from the last item goes to the one before it')
      await page.keyboard.press('Home')
      await expectFocusOnItem(page, 'Export SQL', 'Home moves to the first item')
      await page.keyboard.press('PageDown')
      await expectFocusOnItem(page, 'Export JSON', 'PageDown moves to the last item')
      await page.keyboard.press('PageUp')
      await expectFocusOnItem(page, 'Export SQL', 'PageUp moves to the first item')
      await expectOpen(page, EXPORT)
      await expectNothingPicked(page, 'moving focus does not pick')
    })

    test('typing moves focus to the next item that starts with the letter, and a letter steps round them', async ({
      page,
    }) => {
      await openWith(page, EXPORT, 'Space')
      // Every item starts with "e": a letter skips the item that has focus.
      await page.keyboard.press('e')
      await expectFocusOnItem(page, 'Export Mermaid', 'e moves to the next item')
      await page.keyboard.press('e')
      await expectFocusOnItem(page, 'Export TS', 'e again: the same letter typed over steps on')
      await page.keyboard.press('e')
      await expectFocusOnItem(page, 'Export JSON', 'e again')
      await page.keyboard.press('e')
      await expectFocusOnItem(page, 'Export SQL', 'and round to the first')
      await expectOpen(page, EXPORT)
      await expectNothingPicked(page, 'typing does not pick')
    })

    test('letters typed together are one search, a space is part of it, and a pause starts a new one', async ({
      page,
    }) => {
      await openWith(page, EXPORT, 'Space')
      await page.keyboard.type('export t')
      await expectFocusOnItem(page, 'Export TS', '"export t" finds Export TS')
      await expectOpen(page, EXPORT)
      await expectNothingPicked(page, 'the space did not pick the item')

      // A search that was still running would be "export me" and stay on Export Mermaid.
      await page.waitForTimeout(1_200)
      await page.keyboard.type('export m')
      await expectFocusOnItem(page, 'Export Mermaid', '"export m" finds Export Mermaid')
      await page.waitForTimeout(1_200)
      await page.keyboard.press('e')
      await expectFocusOnItem(
        page,
        'Export TS',
        'a letter after a pause starts a new search, which steps to the next item',
      )
      await expectNothingPicked(page, 'searching does not pick')
    })

    test('Tab and Shift+Tab keep focus on an item, and the menu open', async ({ page }) => {
      await openWith(page, IMPORT, 'Space')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import Schema', 'focus is on Import Schema')
      await pressAndSettle(page, 'Tab')
      await expectOpen(page, IMPORT)
      await expectFocusOnItem(page, 'Import Schema', 'Tab leaves focus where it was')
      await pressAndSettle(page, 'Shift+Tab')
      await expectOpen(page, IMPORT)
      await expectFocusOnItem(page, 'Import Schema', 'Shift+Tab leaves focus where it was')
    })

    test('both menu buttons are Tab stops', async ({ page }) => {
      expect(await menuStopsByTab(page), 'Tab reaches Import and Export').toEqual(['Export', 'Import'])
    })

    test('Escape closes the menu without picking, and returns focus to the trigger', async ({ page }) => {
      await openWith(page, IMPORT, 'Space')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import Schema', 'focus has moved off the first item')
      await page.keyboard.press('Escape')
      await expectClosed(page, IMPORT)
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
      await expect(page.getByTestId('import-json-schema-panel'), 'nothing was picked').toHaveCount(0)
      await expect(page.getByTestId('import-sql-panel')).toHaveCount(0)
      await expect(canvasOf(page), 'the Tool is still there').toBeVisible()
    })

    test('Enter on an item picks it, closes the menu and returns focus to the trigger', async ({ page }) => {
      await openWith(page, IMPORT, 'Space')
      await page.keyboard.press('Enter')
      await expect(page.getByTestId('import-sql-panel'), 'Enter picks Import SQL').toBeVisible()
      await expectClosed(page, IMPORT)
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    })

    test('Space on an item picks it, closes the menu and returns focus to the trigger', async ({ page }) => {
      await openWith(page, IMPORT, 'ArrowDown')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import Schema', 'focus is on Import Schema')
      await page.keyboard.press('Space')
      await expect(page.getByTestId('import-json-schema-panel'), 'Space picks Import Schema').toBeVisible()
      await expectClosed(page, IMPORT)
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    })

    test('a pick that opens the file chooser runs with the key press that picked it', async ({ page }) => {
      // Listening first: Playwright turns the file chooser interception on when it is asked for one, and a chooser opened before that is lost.
      let opened = false
      const chooser = page.waitForEvent('filechooser').then((event) => {
        opened = true
        return event
      })
      await openWith(page, IMPORT, 'Space')
      await page.keyboard.press('End')
      await expectFocusOnItem(page, 'Import JSON', 'focus is on Import JSON')
      await settle(page)
      expect(opened, 'nothing opened the chooser before the pick').toBe(false)
      // Where the input's click lands: inside the key's own dispatch, or a timer later (the user's activation may have lapsed by then).
      await page.evaluate(() => {
        const state = window as unknown as { clickedIn: string; phase: string }
        state.phase = 'idle'
        state.clickedIn = ''
        document.addEventListener(
          'keydown',
          () => {
            state.phase = 'keydown'
            setTimeout(() => {
              state.phase = 'after'
            }, 0)
          },
          true,
        )
        document.querySelector('[data-testid="import-json-input"]')?.addEventListener(
          'click',
          () => {
            state.clickedIn = state.phase
          },
          true,
        )
      })
      await page.keyboard.press('Enter')
      expect(await chooser, 'Import JSON opens the file chooser').toBeTruthy()
      expect(
        await page.evaluate(() => (window as unknown as { clickedIn: string }).clickedIn),
        'the input is clicked while the key is dispatched',
      ).toBe('keydown')
      await expectClosed(page, IMPORT)
    })

    test('a press on the trigger opens the menu with focus on the menu, and an arrow then goes to an item', async ({
      page,
    }) => {
      await openWithClick(page, IMPORT)
      await expectUnder(page, IMPORT)
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import SQL', 'ArrowDown from the menu goes to the first item')
      await page.keyboard.press('Escape')
      await expectClosed(page, IMPORT)

      await openWithClick(page, IMPORT)
      await page.keyboard.press('ArrowUp')
      await expectFocusOnItem(page, 'Import JSON', 'ArrowUp from the menu goes to the last item')
      await page.keyboard.press('Escape')
      await expectClosed(page, IMPORT)
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    })

    test('a click on an item picks it and returns focus to the trigger', async ({ page }) => {
      await openWithClick(page, IMPORT)
      await item(page, 'Import Schema').click()
      await expect(page.getByTestId('import-json-schema-panel'), 'the click picks Import Schema').toBeVisible()
      await expectClosed(page, IMPORT)
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    })

    test('the pointer over an item gives it focus, and the keys go on from it', async ({ page }) => {
      const chooserOpened = watchChooser(page)
      await openWithClick(page, IMPORT)
      await item(page, 'Import Schema').hover()
      await expectFocusOnItem(page, 'Import Schema', 'hover moves focus to the item')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import JSON', 'the arrow goes on from the hovered item')
      await expectOpen(page, IMPORT)
      await expectNothingPicked(page, 'hovering does not pick')
      await settle(page)
      expect(chooserOpened(), 'moving to Import JSON does not open the file chooser').toBe(false)
    })

    test('a click outside closes the menu without picking', async ({ page }) => {
      await openWithClick(page, IMPORT)
      // Focus is on an item other than the first, so a dismissal that picks the focused item would show.
      await page.keyboard.press('ArrowDown')
      await page.keyboard.press('ArrowDown')
      await expectFocusOnItem(page, 'Import Schema', 'focus is on Import Schema')
      // Bottom-left corner: nothing there but the page.
      await page.mouse.click(4, (page.viewportSize()?.height ?? 720) - 4)
      await expectClosed(page, IMPORT)
      await expectNothingPicked(page, 'nothing was picked')
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    })

    test('the second menu opens after the first has closed, and the first stays closed', async ({ page }) => {
      await openWith(page, IMPORT, 'Space')
      await page.keyboard.press('Escape')
      await expectClosed(page, IMPORT)
      // Focus goes back to the trigger a moment after the menu closes; moving it on before then would be undone.
      await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
      await settle(page)
      await openWith(page, EXPORT, 'Space')
      await expect(menu(page).getByRole('menuitem'), 'it is the Export menu').toHaveText(EXPORT.items)
      await expect(trigger(page, IMPORT), 'Import stays collapsed').toHaveAttribute('aria-expanded', 'false')
    })
  })
}

suite('Dropdown menu keyboard and focus journey (on the page: DB Diagram)', async (page) => {
  await page.goto(ROUTE)
})

test.describe('Dropdown menu over an open dialog (DB Diagram)', () => {
  // The dialog opens from the Tool's tile on a dashboard that holds only that Tool.
  test.skip(!parityHasHome(), NO_HOME_REASON)

  const openDialog = async (page: Page): Promise<Locator> => {
    expect(TOOL, 'DB Diagram is in the registry').toBeDefined()
    await seedDashboard(page, TOOL!)
    await page.goto('/')
    const dialog = await openInDialog(page, TOOL!)
    await expect(canvasOf(dialog)).toBeVisible({ timeout: 15_000 })
    return dialog
  }

  // A closing dialog stays visible while it fades out (0.2 s), so "still open" is read after that.
  const expectStillOpen = async (page: Page, dialog: Locator, why: string): Promise<void> => {
    await page.waitForTimeout(500)
    await expect(page.locator('[role="dialog"]'), why).toHaveCount(1)
    await expect(dialog, why).toBeVisible()
  }

  test('both menu buttons are Tab stops in the dialog', async ({ page }) => {
    await openDialog(page)
    expect(await menuStopsByTab(page), 'Tab reaches Import and Export').toEqual(['Export', 'Import'])
  })

  test('Escape closes only the menu: the dialog stays open and focus returns to the trigger', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page, IMPORT).focus()
    await page.keyboard.press('Space')
    await expectOpen(page, IMPORT)
    await expectFocusOnItem(page, 'Import SQL', 'focus is on the first item')

    await page.keyboard.press('Escape')
    await expectClosed(page, IMPORT)
    await expectStillOpen(page, dialog, 'the dialog is still open')
    await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()

    await page.keyboard.press('Escape')
    await expect(page.locator('[role="dialog"]'), 'a second Escape closes the dialog').toHaveCount(0)
  })

  test('Tab and Shift+Tab in a dialog keep focus on the item and the menu open', async ({ page }) => {
    const dialog = await openDialog(page)
    // The last menu button of the toolbar is the dialog's last stop before the canvas controls, so a dialog that wraps Tab would act on it.
    for (const spec of [IMPORT, EXPORT]) {
      await trigger(page, spec).focus()
      await page.keyboard.press('Space')
      await expectOpen(page, spec)
      await page.keyboard.press('ArrowDown')
      const second = spec.items[1]!
      await expectFocusOnItem(page, second, `focus is on ${second}`)
      await pressAndSettle(page, 'Tab')
      await expectOpen(page, spec)
      await expectFocusOnItem(page, second, 'Tab leaves focus where it was')
      await pressAndSettle(page, 'Shift+Tab')
      await expectOpen(page, spec)
      await expectFocusOnItem(page, second, 'Shift+Tab leaves focus where it was')
      await page.keyboard.press('Escape')
      await expectClosed(page, spec)
      // Focus goes back to the trigger a moment after the menu closes; moving it on before then would be undone.
      await expect(trigger(page, spec), 'focus is back on the trigger').toBeFocused()
      await settle(page)
    }
    await expectStillOpen(page, dialog, 'the dialog is still open')
  })

  test('a pick inside the dialog returns focus to the trigger and keeps the dialog open', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page, IMPORT).click()
    await expectOpen(page, IMPORT)
    await item(page, 'Import Schema').click()
    await expectClosed(page, IMPORT)
    await expect(dialog.getByTestId('import-json-schema-panel')).toBeVisible()
    await expect(trigger(page, IMPORT), 'focus is back on the trigger').toBeFocused()
    await expectStillOpen(page, dialog, 'a pick leaves the dialog open')
  })

  test('a click outside the menu, on the dialog, closes the menu and leaves the dialog open', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page, IMPORT).click()
    await expectOpen(page, IMPORT)
    await settleOutsidePress(page)
    // The bottom-left corner of the page is the backdrop, or the dialog's own corner.
    await page.mouse.click(4, (page.viewportSize()?.height ?? 720) - 4)
    await expectClosed(page, IMPORT)
    await expectNothingPicked(page, 'nothing was picked')
    await expectStillOpen(page, dialog, 'the dialog is still open')
  })

  test('a click outside the menu, inside the dialog, closes the menu and leaves the dialog open', async ({ page }) => {
    const dialog = await openDialog(page)
    await trigger(page, IMPORT).click()
    await expectOpen(page, IMPORT)
    await settleOutsidePress(page)
    // The dialog's own header, away from the menu and from the canvas: the click is on the dialog, not on its backdrop.
    const box = await dialog.boundingBox()
    expect(box, 'the dialog is on the page').not.toBeNull()
    await page.mouse.click(box!.x + box!.width / 2, box!.y + 10)
    await expectClosed(page, IMPORT)
    await expectNothingPicked(page, 'nothing was picked')
    await expectStillOpen(page, dialog, 'the dialog is still open')
  })
})
