import { expect, type Locator, type Page, test } from '@playwright/test'

import { toolSurface } from './helpers/selectors'

/**
 * The sortable grid primitive's keyboard, pointer and announcement journey
 * (docs/ux/parity.md → Accessibility; ADR-0034 §1, §2). It reads only the DOM
 * contract: a handle is a `button` named by its picture's `alt`, with
 * `aria-roledescription="sortable"`, described by the instructions, and
 * `aria-pressed` while held; a live region with `role="status"` and
 * `aria-live="assertive"` says what happens. dnd-kit draws exactly that, and the
 * hand-built grid is to draw the same.
 *
 * One Tool, Image to PDF: four PNGs in a row, each card with a remove badge and
 * a rotate button, which are also `button`s and so are told from a handle by
 * their names. The grid is the same in Combine PDF.
 *
 * It checks what any build of the grid owes: Space or Enter picks a handle up,
 * the arrows move it to the card that lies that way (and say nothing when none
 * does), Space or Enter drops it, Escape gives it up with nothing moved, and a
 * pointer drags it after a few pixels. Not asserted, because the builds differ
 * on purpose: what an announcement calls an item (dnd-kit says its random id,
 * the hand-built grid says the file name), whether a pick up is read as "Picked
 * up" or as "moved over" its own place, the glide of a dropped card, and
 * auto scroll.
 */

const ROUTE = '/tools/image-to-pdf'
const NAMES = ['a.png', 'b.png', 'c.png', 'd.png'] as const

const INSTRUCTIONS = /^To pick up a draggable item, press the space bar\. While dragging, use the arrow keys/
const OVER = /^Draggable item .+ was moved over droppable area .+\.$/
/**
 * What a pick up says. dnd-kit announces "Picked up draggable item X." and then,
 * in the same tick, "Draggable item X was moved over droppable area X." for the
 * card's own place, so the region holds the second; the hand-built grid holds the first.
 */
const PICKED = /^(Picked up draggable item .+\.|Draggable item .+ was moved over droppable area .+\.)$/
const DROPPED = /^Draggable item .+ was dropped over droppable area .+$/
const CANCELLED = /^Dragging was cancelled\. Draggable item .+ was dropped\.$/

/** Draw a solid PNG in the page and hand its bytes back to Node. */
const makePng = async (page: Page, color: string): Promise<Buffer> => {
  const base64 = await page.evaluate((c) => {
    const canvas = document.createElement('canvas')
    canvas.width = 120
    canvas.height = 120
    const ctx = canvas.getContext('2d')
    if (!ctx) throw new Error('no 2d context')
    ctx.fillStyle = c
    ctx.fillRect(0, 0, canvas.width, canvas.height)
    return canvas.toDataURL('image/png').split(',')[1] ?? ''
  }, color)
  return Buffer.from(base64, 'base64')
}

const handles = (page: Page): Locator => toolSurface(page).locator('[aria-roledescription="sortable"]')
const handle = (page: Page, name: string): Locator => toolSurface(page).getByRole('button', { exact: true, name })
const held = (page: Page): Locator => handles(page).and(page.locator('[aria-pressed="true"]'))
const live = (page: Page): Locator => page.locator('[role="status"][aria-live="assertive"]')

/** The cards' pictures' names in the order they stand in. */
const order = (page: Page): Promise<Array<string>> =>
  handles(page).evaluateAll((els) => els.map((el) => el.querySelector('img')?.getAttribute('alt') ?? ''))

const expectOrder = (page: Page, expected: ReadonlyArray<string>, message: string): Promise<void> =>
  expect.poll(() => order(page), { message }).toEqual(expected)

/**
 * Presses a key and waits for the announcement it should bring. It must be a
 * new one: dnd-kit reads a pick up as "moved over" the card's own place, which
 * would answer the next arrow before the arrow was handled, and a key pressed
 * on that stale answer can reach a drag that is not yet listening.
 */
const press = async (page: Page, key: string, said: RegExp, message: string): Promise<void> => {
  const before = (await live(page).textContent()) ?? ''
  await page.keyboard.press(key)
  await expect
    .poll(
      async () => {
        const now = (await live(page).textContent()) ?? ''
        return now !== before && said.test(now)
      },
      { message },
    )
    .toBe(true)
}

/**
 * Picks the focused card up with `key`. dnd-kit measures the cards after the
 * pick up is announced, and an arrow that comes before that has nowhere to go
 * and is lost, so the first arrow waits a moment: nothing on the page says the
 * measuring is done.
 */
const pickUp = async (page: Page, key: string): Promise<void> => {
  await press(page, key, PICKED, `${key} picks it up`)
  await expect(held(page), 'one card is held').toHaveCount(1)
  await page.waitForTimeout(150)
}

test.describe('Sortable grid keyboard, pointer and announcement journey: Image to PDF', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(ROUTE)
    const files = []
    for (const [index, name] of NAMES.entries()) {
      files.push({
        buffer: await makePng(page, ['#e11d48', '#2563eb', '#16a34a', '#ca8a04'][index] ?? '#000'),
        mimeType: 'image/png',
        name,
      })
    }
    await page.locator('input[name="image-to-pdf-source"]').setInputFiles(files)
    await expect(handles(page)).toHaveCount(NAMES.length, { timeout: 15_000 })
  })

  test('each card has one handle: a button named by its picture, described by the instructions', async ({ page }) => {
    await expectOrder(page, [...NAMES], 'the cards stand in the order the files were picked')
    for (const name of NAMES) {
      const button = handle(page, name)
      await expect(button).toHaveAttribute('aria-roledescription', 'sortable')
      await expect(button).toHaveAccessibleDescription(INSTRUCTIONS)
      await expect(button, 'a handle is a tab stop').toHaveAttribute('tabindex', '0')
      await expect(button, 'nothing is held').not.toHaveAttribute('aria-pressed', 'true')
    }
  })

  test('Tab leaves an idle handle: it is a tab stop, not a trap', async ({ page }) => {
    await handle(page, 'a.png').focus()
    await page.keyboard.press('Tab')
    await expect(handle(page, 'a.png'), 'focus moved on').not.toBeFocused()
    await page.keyboard.press('Shift+Tab')
    await expect(handle(page, 'a.png'), 'and comes back').toBeFocused()
    await expect(handle(page, 'a.png'), 'nothing was picked up').not.toHaveAttribute('aria-pressed', 'true')
    await expectOrder(page, [...NAMES], 'nothing moved')
  })

  test('Space picks a card up, the arrows move it, and Space drops it there', async ({ page }) => {
    await handle(page, 'a.png').focus()
    await pickUp(page, 'Space')
    await expect(handle(page, 'a.png'), 'held').toHaveAttribute('aria-pressed', 'true')
    await press(page, 'ArrowRight', OVER, 'Right: over the next card')
    await press(page, 'ArrowRight', OVER, 'Right: over the one after')
    await expectOrder(page, [...NAMES], 'nothing moves before the drop')
    await press(page, 'Space', DROPPED, 'Space drops it')
    await expectOrder(page, ['b.png', 'c.png', 'a.png', 'd.png'], 'the card is where it was dropped')
    await expect(handle(page, 'a.png'), 'no longer held').not.toHaveAttribute('aria-pressed', 'true')
    await expect(handle(page, 'a.png'), 'focus is on the moved card').toBeFocused()
  })

  test('Enter picks up and drops as Space does, and the arrows go back too', async ({ page }) => {
    await handle(page, 'd.png').focus()
    await pickUp(page, 'Enter')
    await press(page, 'ArrowLeft', OVER, 'Left: over the card before')
    await press(page, 'ArrowLeft', OVER, 'Left again')
    await press(page, 'Enter', DROPPED, 'Enter drops it')
    await expectOrder(page, ['a.png', 'd.png', 'b.png', 'c.png'], 'the card moved two places back')
  })

  test('an arrow with no card that way says nothing and moves nothing', async ({ page }) => {
    await handle(page, 'a.png').focus()
    await pickUp(page, 'Space')
    const said = await live(page).textContent()
    for (const key of ['ArrowLeft', 'ArrowUp', 'ArrowDown']) {
      await page.keyboard.press(key)
      // A late announcement would change the text after the key: give it time.
      await page.waitForTimeout(100)
      await expect(live(page), `${key} has nowhere to go`).toHaveText(said ?? '')
    }
    await press(page, 'Space', DROPPED, 'dropped')
    await expectOrder(page, [...NAMES], 'it was dropped where it was')
  })

  test('Escape gives the drag up: the card goes back and nothing moves', async ({ page }) => {
    await handle(page, 'b.png').focus()
    await pickUp(page, 'Space')
    await press(page, 'ArrowRight', OVER, 'moved over')
    await press(page, 'Escape', CANCELLED, 'Escape cancels')
    await expectOrder(page, [...NAMES], 'the order is as it was')
    await expect(handle(page, 'b.png')).not.toHaveAttribute('aria-pressed', 'true')
    await expect(handle(page, 'b.png'), 'focus stays on the card').toBeFocused()
    await expect(toolSurface(page), 'the Tool is still there').toBeVisible()
  })

  test('Down and Up go to the card below and above when the cards wrap onto a second row', async ({ page }) => {
    const more = []
    for (let n = 0; n < 8; n++) {
      more.push({ buffer: await makePng(page, '#7c3aed'), mimeType: 'image/png', name: `e${n}.png` })
    }
    await page.locator('input[name="image-to-pdf-source"]').setInputFiles(more)
    await expect(handles(page)).toHaveCount(NAMES.length + more.length)
    // The thumbnails load after the upload, and a card has no name until its picture does.
    await expect.poll(async () => (await order(page)).every((name) => name !== '')).toBe(true)
    const all = await order(page)
    const tops = await handles(page).evaluateAll((els) => els.map((el) => Math.round(el.getBoundingClientRect().top)))
    const rowLength = tops.filter((top) => top === tops[0]).length
    expect(rowLength, 'the cards wrap: the first row is not all of them').toBeLessThan(all.length)
    const first = all[0] ?? ''
    await handle(page, first).focus()
    await pickUp(page, 'Space')
    await press(page, 'ArrowDown', OVER, 'Down: over the card below')
    await press(page, 'Space', DROPPED, 'Space drops it')
    const moved = [...all]
    moved.splice(rowLength, 0, ...moved.splice(0, 1))
    await expectOrder(page, moved, 'the card is where the one below stood')
    await handle(page, first).focus()
    await pickUp(page, 'Space')
    await press(page, 'ArrowUp', OVER, 'Up: over the card above')
    await press(page, 'Space', DROPPED, 'Space drops it')
    await expectOrder(page, all, 'the card is back in the first row')
  })

  test('a pointer picks a card up after a few pixels and drops it over another', async ({ page }) => {
    const from = await handle(page, 'a.png').boundingBox()
    const to = await handle(page, 'c.png').boundingBox()
    if (!from || !to) throw new Error('the handles have no box')
    await page.mouse.move(from.x + 20, from.y + 20)
    await page.mouse.down()
    // The distance must be more than 5 px: 5 picks nothing up, 6 does.
    await page.mouse.move(from.x + 23, from.y + 20)
    await page.mouse.move(from.x + 25, from.y + 20)
    await page.waitForTimeout(100)
    await expect(handle(page, 'a.png'), 'five pixels pick nothing up').not.toHaveAttribute('aria-pressed', 'true')
    await expect(live(page), 'nothing is said yet').toHaveText('')
    await page.mouse.move(from.x + 26, from.y + 20)
    await expect(live(page), 'six pixels pick it up').toHaveText(PICKED)
    await expect(held(page), 'the card is held').toHaveCount(1)
    const picked = (await live(page).textContent()) ?? ''
    await page.mouse.move(to.x + 20, to.y + 20, { steps: 10 })
    await expect
      .poll(
        async () => {
          const now = (await live(page).textContent()) ?? ''
          return now !== picked && OVER.test(now)
        },
        { message: 'a new announcement says it is over another card' },
      )
      .toBe(true)
    await page.mouse.up()
    await expect(live(page), 'dropped').toHaveText(DROPPED)
    await expectOrder(page, ['b.png', 'c.png', 'a.png', 'd.png'], 'the card is where it was dropped')
  })

  test('a click moves nothing, and Escape during a pointer drag gives it up', async ({ page }) => {
    await handle(page, 'b.png').click()
    await expectOrder(page, [...NAMES], 'a click moves nothing')
    const from = await handle(page, 'a.png').boundingBox()
    const to = await handle(page, 'd.png').boundingBox()
    if (!from || !to) throw new Error('the handles have no box')
    await page.mouse.move(from.x + 20, from.y + 20)
    await page.mouse.down()
    await page.mouse.move(from.x + 40, from.y + 20, { steps: 3 })
    const picked = (await live(page).textContent()) ?? ''
    await page.mouse.move(to.x + 20, to.y + 20, { steps: 8 })
    // Escape must have a reorder to prevent: wait until the card is over another.
    await expect
      .poll(
        async () => {
          const now = (await live(page).textContent()) ?? ''
          return now !== picked && OVER.test(now)
        },
        { message: 'the card is over another card' },
      )
      .toBe(true)
    await page.keyboard.press('Escape')
    await expect(live(page), 'Escape gives it up').toHaveText(CANCELLED)
    await page.mouse.up()
    await expectOrder(page, [...NAMES], 'nothing moved')
  })
})
