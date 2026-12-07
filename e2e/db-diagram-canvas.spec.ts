import { expect, test, type Locator, type Page } from '@playwright/test'

import {
  boxOf,
  canvasOf,
  centreOf,
  type FixtureDiagram,
  type FixtureRelation,
  fixtureTable,
  isInside,
  openDiagram,
  storedDiagram,
  tableNode,
  tablesBox,
  type View,
  viewOf,
  waitForFittedDiagram,
} from './helpers/diagram'

/**
 * DB Diagram's canvas journeys (ADR-0039 §1 and §2), written against React first so the hand-built canvas is held to
 * the same behaviour. The values are today's: zoom held to 0.5–2, a wheel notch of 100 is x 2^0.2, the Controls step
 * 1.2, double-click 2 (0.5 with Shift), Space+wheel pans by half the wheel's distance, and fit view's padding 0.1 on
 * the Controls and 0.2 on the toolbar.
 *
 * They read only the DOM contract: the "Diagram canvas" region, the `table-node-<id>` and `edge-label-<id>` test ids,
 * the accessible names of the handles, the Controls and the "Mini Map" image, element boxes, and the stored diagram.
 *
 * Dropped on purpose, so not here: the selection box, multi-select, arrow-key moves, the interactivity lock and
 * Backspace delete. Auto-pan is not here either: it changes on purpose.
 */

// Away from the origin, so a view that was never fitted shows neither table (see openDiagram).
const DIAGRAM: FixtureDiagram = {
  relationships: [],
  tables: [fixtureTable('users', ['id', 'name'], 2000, 1500), fixtureTable('posts', ['id', 'user_id'], 2700, 1750)],
}

const RELATION: FixtureRelation = {
  id: 'r1',
  relationType: '1:N',
  sourceColumnId: 'users_id',
  sourceTableId: 'users',
  targetColumnId: 'posts_user_id',
  targetTableId: 'posts',
}

const MIN_ZOOM = 0.5
const MAX_ZOOM = 2
/** What a wheel event with `deltaY` -100 multiplies the zoom by. */
const WHEEL_STEP = 2 ** 0.2

const view = (page: Page) => viewOf(page, 'users')

/** Waits until the view is where it should be, to a pixel and a thousandth of the scale. */
const expectView = async (page: Page, expected: View, id = 'users') => {
  await expect
    .poll(
      async () => {
        const now = await viewOf(page, id)
        return (
          Math.abs(now.x - expected.x) <= 1.5 &&
          Math.abs(now.y - expected.y) <= 1.5 &&
          Math.abs(now.scale - expected.scale) <= 0.004
        )
      },
      `the view of ${id} reaches ${JSON.stringify(expected)}`,
    )
    .toBe(true)
}

/** The view after zooming to `scale` with `anchor` held still. */
const zoomedAround = (before: View, anchor: { x: number; y: number }, scale: number): View => ({
  scale,
  x: anchor.x - ((anchor.x - before.x) * scale) / before.scale,
  y: anchor.y - ((anchor.y - before.y) * scale) / before.scale,
})

const shifted = (before: View, dx: number, dy: number): View => ({ ...before, x: before.x + dx, y: before.y + dy })

/** Autosave is debounced by 3 s, so a poll for what was stored has to outlast it. */
const SAVED = { timeout: 10_000 }

/** Long enough for a view change that should not happen to have happened. */
const settle = (page: Page) => page.waitForTimeout(400)

/** A spot of bare canvas: the middle lies between the two fitted tables. */
const background = async (page: Page) => centreOf(await boxOf(canvasOf(page)))

const drag = async (
  page: Page,
  from: { x: number; y: number },
  by: { x: number; y: number },
  { beforeRelease, steps = 8 }: { beforeRelease?: () => Promise<void>; steps?: number } = {},
) => {
  await page.mouse.move(from.x, from.y)
  await page.mouse.down()
  await page.mouse.move(from.x + by.x, from.y + by.y, { steps })
  await beforeRelease?.()
  await page.mouse.up()
}

/** The bare part of a table's header, between its name and its delete button. */
const header = async (page: Page, id: string) => {
  const node = tableNode(page, id)
  const remove = await boxOf(node.getByRole('button', { name: /^Delete table/ }))
  return { x: centreOf(await boxOf(node)).x, y: centreOf(remove).y }
}

/**
 * Drags a table by its header, checks that it follows the pointer before the release, and returns how far it should
 * have gone. React starts a table's drag at the first move past the 1 px threshold and carries the table from there, so
 * a first move of 2 px is lost to it; a canvas that carries it from the press goes those 2 px further. Both are within
 * `expectView`'s reach of 1 px short.
 */
const dragTable = async (page: Page, id: string, by: { x: number; y: number }, whileHeld?: () => Promise<void>) => {
  const start = await viewOf(page, id)
  const grip = await header(page, id)
  expect(isInside({ height: 1, width: 1, ...grip }, await boxOf(canvasOf(page)))).toBe(true)
  const sign = Math.sign(by.x)
  const gone = { x: by.x - sign, y: by.y }
  await page.mouse.move(grip.x, grip.y)
  await page.mouse.down()
  await page.mouse.move(grip.x + 2 * sign, grip.y)
  await page.mouse.move(grip.x + by.x, grip.y + by.y, { steps: 8 })
  await expectView(page, shifted(start, gone.x, gone.y), id)
  await whileHeld?.()
  await page.mouse.up()
  return gone
}

const handle = (page: Page, table: string, column: number, kind: 'source' | 'target'): Locator =>
  tableNode(page, table).getByRole('button', { name: `Column ${column} ${kind} handle` })

const edgeLabels = (page: Page) => canvasOf(page).getByTestId(/^edge-label-/)

const storedRelations = async (page: Page) => (await storedDiagram(page)).relationships

const storedPosition = async (page: Page, id: string) =>
  (await storedDiagram(page)).tables.find((table) => table.id === id)?.position

test.describe('DB Diagram canvas', () => {
  test.describe('moving a table', () => {
    test.beforeEach(({ page }) => openDiagram(page, DIAGRAM))

    test('dragging a table moves it, and the position survives a reload', async ({ page }) => {
      const users = await view(page)
      const posts = await viewOf(page, 'posts')

      // Down, not up: within 40 px of the canvas edge the view pans by itself.
      const by = await dragTable(page, 'users', { x: 90, y: 60 }, async () => {
        // The position is saved when the drag ends: held past the autosave's 3 s, nothing has been stored.
        await page.waitForTimeout(3500)
        expect(await storedPosition(page, 'users')).toEqual({ x: 2000, y: 1500 })
      })

      await expectView(page, shifted(users, by.x, by.y))
      await expectView(page, posts, 'posts')

      const end = await view(page)
      const moved = { x: 2000 + (end.x - users.x) / users.scale, y: 1500 + (end.y - users.y) / users.scale }
      await expect
        .poll(async () => {
          const position = await storedPosition(page, 'users')
          return position && Math.abs(position.x - moved.x) < 1.5 && Math.abs(position.y - moved.y) < 1.5
        }, SAVED)
        .toBe(true)

      await page.reload()
      await waitForFittedDiagram(page, DIAGRAM)
      const after = await view(page)
      const other = await viewOf(page, 'posts')
      expect((other.x - after.x) / after.scale).toBeCloseTo(2700 - moved.x, -1)
      expect((other.y - after.y) / after.scale).toBeCloseTo(1750 - moved.y, -1)
    })
  })

  test.describe('viewing', () => {
    test.beforeEach(({ page }) => openDiagram(page, DIAGRAM))

    test('dragging the background pans the view', async ({ page }) => {
      const users = await view(page)
      const posts = await viewOf(page, 'posts')

      await drag(
        page,
        await background(page),
        { x: -70, y: 45 },
        {
          beforeRelease: () => expectView(page, shifted(users, -70, 45)),
        },
      )

      await expectView(page, shifted(users, -70, 45))
      await expectView(page, shifted(posts, -70, 45), 'posts')
    })

    test('with Space held the wheel pans, a Ctrl+wheel still zooms and a table still drags', async ({ page }) => {
      const at = await background(page)
      // A click on bare canvas takes focus off the toolbar, where Space would press a button.
      await page.mouse.click(at.x, at.y)
      const start = await view(page)

      await page.keyboard.down('Space')
      await page.mouse.wheel(40, 100)
      const panned = shifted(start, -20, -50)
      await expectView(page, panned)

      // The table first: React forgets that Space is held once Ctrl is let go.
      const posts = await viewOf(page, 'posts')
      const by = await dragTable(page, 'posts', { x: -60, y: -30 })
      await expectView(page, shifted(posts, by.x, by.y), 'posts')
      await settle(page)
      await expectView(page, panned)

      // Let go, the wheel zooms again.
      await page.keyboard.up('Space')
      await page.mouse.move(at.x, at.y)
      await page.mouse.wheel(0, -100)
      const zoomed = zoomedAround(panned, at, panned.scale * WHEEL_STEP)
      await expectView(page, zoomed)
      await page.keyboard.down('Space')

      // Off the middle, so that a pinch anchored on the view's middle shows.
      const pinch = { x: at.x - 90, y: at.y + 40 }
      await page.mouse.move(pinch.x, pinch.y)
      await page.keyboard.down('Control')
      await page.mouse.wheel(0, -100)
      await page.keyboard.up('Control')
      // A trackpad pinch is multiplied by 10 on a Mac, so only the direction and the anchor are held here.
      await expect.poll(async () => (await view(page)).scale).toBeGreaterThan(zoomed.scale * 1.05)
      await settle(page)
      await expectView(page, zoomedAround(zoomed, pinch, (await view(page)).scale))
      await page.keyboard.up('Space')
    })

    test('the wheel zooms around the cursor', async ({ page }) => {
      const start = await view(page)
      const box = await boxOf(tableNode(page, 'users'))
      const cursor = { x: box.x + box.width * 0.75, y: box.y + box.height * 0.25 }
      await page.mouse.move(cursor.x, cursor.y)

      await page.mouse.wheel(0, -100)
      const zoomedIn = zoomedAround(start, cursor, start.scale * WHEEL_STEP)
      await expectView(page, zoomedIn)

      await page.mouse.wheel(0, 200)
      await expectView(page, zoomedAround(zoomedIn, cursor, zoomedIn.scale / WHEEL_STEP ** 2))
    })

    test('wheel and pinch zoom are held to 0.5–2, and a Ctrl+wheel never zooms the page', async ({ page }) => {
      const at = await background(page)
      await page.mouse.move(at.x, at.y)
      // Read each event's `defaultPrevented` after the canvas has had it: capture sees it before a stop.
      await page.evaluate(() => {
        const seen: Array<Event> = []
        Object.assign(window, { wheelsSeen: seen })
        window.addEventListener('wheel', (event) => seen.push(event), { capture: true, passive: true })
      })

      for (let i = 0; i < 3; i++) await page.mouse.wheel(0, -600)
      await expect.poll(async () => (await view(page)).scale).toBeCloseTo(MAX_ZOOM, 2)
      await settle(page)
      expect((await view(page)).scale).toBeCloseTo(MAX_ZOOM, 2)

      for (let i = 0; i < 4; i++) await page.mouse.wheel(0, 600)
      await expect.poll(async () => (await view(page)).scale).toBeCloseTo(MIN_ZOOM, 2)
      await settle(page)
      expect((await view(page)).scale).toBeCloseTo(MIN_ZOOM, 2)

      await page.keyboard.down('Control')
      for (const [deltaY, limit] of [
        [-600, MAX_ZOOM],
        [600, MIN_ZOOM],
      ] as const) {
        for (let i = 0; i < 4; i++) await page.mouse.wheel(0, deltaY)
        await expect.poll(async () => (await view(page)).scale).toBeCloseTo(limit, 2)
        await settle(page)
        expect((await view(page)).scale).toBeCloseTo(limit, 2)
      }
      await page.keyboard.up('Control')
      const prevented = await page.evaluate(() =>
        (window as unknown as { wheelsSeen: Array<WheelEvent> }).wheelsSeen.map((event) => event.defaultPrevented),
      )
      expect(prevented).toHaveLength(15)
      expect(prevented).not.toContain(false)
    })

    test('double-click on the background zooms x 2 around the point, and x 0.5 with Shift', async ({ page }) => {
      const start = await view(page)
      const middle = await background(page)
      const point = { x: middle.x + 40, y: middle.y - 20 }

      await page.mouse.dblclick(point.x, point.y)
      const doubled = zoomedAround(start, point, start.scale * 2)
      expect(doubled.scale).toBeLessThanOrEqual(MAX_ZOOM)
      await expectView(page, doubled)
      // Past the browser's double-click interval, or the next two clicks join these.
      await page.waitForTimeout(600)

      const other = { x: middle.x - 30, y: middle.y + 15 }
      await page.keyboard.down('Shift')
      await page.mouse.dblclick(other.x, other.y)
      await page.keyboard.up('Shift')
      await expectView(page, zoomedAround(doubled, other, doubled.scale / 2))
    })

    test('double-click zoom is held to 0.5–2', async ({ page }) => {
      const middle = await background(page)
      // The fitted view is near 1, so the first double-click lands under the limit and the second would pass it.
      for (const expected of [Math.min((await view(page)).scale * 2, MAX_ZOOM), MAX_ZOOM]) {
        await page.mouse.dblclick(middle.x, middle.y)
        await expect.poll(async () => (await view(page)).scale).toBeCloseTo(expected, 1)
        await page.waitForTimeout(600)
      }
      expect((await view(page)).scale).toBeCloseTo(MAX_ZOOM, 2)

      await page.keyboard.down('Shift')
      for (let i = 0; i < 3; i++) {
        await page.mouse.dblclick(middle.x, middle.y)
        await page.waitForTimeout(600)
      }
      await page.keyboard.up('Shift')
      expect((await view(page)).scale).toBeCloseTo(MIN_ZOOM, 2)
    })
  })

  test.describe('Controls', () => {
    test.beforeEach(({ page }) => openDiagram(page, DIAGRAM))

    const control = (page: Page, name: 'Fit View' | 'Zoom In' | 'Zoom Out') =>
      canvasOf(page).getByRole('button', { exact: true, name })

    test('zoom in and out step by 1.2 around the middle, and stop at 0.5 and 2', async ({ page }) => {
      const middle = await background(page)
      const start = await view(page)

      await control(page, 'Zoom In').click()
      const zoomedIn = zoomedAround(start, middle, start.scale * 1.2)
      await expectView(page, zoomedIn)

      await control(page, 'Zoom Out').click()
      await expectView(page, start)
      await control(page, 'Zoom Out').click()
      await expectView(page, zoomedAround(start, middle, start.scale / 1.2))

      for (let i = 0; i < 6 && (await control(page, 'Zoom In').isEnabled()); i++) await control(page, 'Zoom In').click()
      await expect(control(page, 'Zoom In')).toBeDisabled()
      expect((await view(page)).scale).toBeCloseTo(MAX_ZOOM, 2)

      for (let i = 0; i < 10 && (await control(page, 'Zoom Out').isEnabled()); i++)
        await control(page, 'Zoom Out').click()
      await expect(control(page, 'Zoom Out')).toBeDisabled()
      expect((await view(page)).scale).toBeCloseTo(MIN_ZOOM, 2)
    })

    /** How much of the canvas the tables fill on their tighter axis, once they are centred inside it. */
    const framed = async (page: Page) => {
      const canvas = await boxOf(canvasOf(page))
      const tables = await tablesBox(page, DIAGRAM)
      const off = {
        x: Math.abs(centreOf(tables).x - centreOf(canvas).x),
        y: Math.abs(centreOf(tables).y - centreOf(canvas).y),
      }
      if (!isInside(tables, canvas) || off.x > 3 || off.y > 3) return 0
      return Math.max(tables.width / canvas.width, tables.height / canvas.height)
    }

    test('fit view frames every table, on open, from the Controls and from the toolbar', async ({ page }) => {
      // Padding p leaves the tables 1 / (1 + p) of the canvas.
      await expect.poll(() => framed(page)).toBeCloseTo(1 / 1.1, 2)

      for (const [button, padding] of [
        [control(page, 'Fit View'), 0.1],
        [page.getByTestId('fit-view-btn'), 0.2],
      ] as const) {
        await drag(page, await background(page), { x: 500, y: 200 })
        await expect.poll(() => framed(page)).toBe(0)
        await button.click()
        await expect.poll(() => framed(page)).toBeCloseTo(1 / (1 + padding), 2)
      }
    })
  })

  test.describe('connecting', () => {
    test.beforeEach(({ page }) => openDiagram(page, DIAGRAM))

    const ends = (page: Page) => ({
      source: handle(page, 'users', 1, 'source'),
      target: handle(page, 'posts', 2, 'target'),
    })

    const expectOneToMany = async (page: Page) => {
      await expect(edgeLabels(page)).toHaveCount(1)
      await expect(edgeLabels(page)).toHaveText('1:N')
      const { id: _, ...made } = RELATION
      await expect
        .poll(async () => (await storedRelations(page)).map(({ id: _id, ...rest }) => rest), SAVED)
        .toEqual([made])
    }

    for (const first of ['source', 'target'] as const) {
      const second = first === 'source' ? 'target' : 'source'

      test(`a drag from the ${first} handle to the ${second} handle makes a 1:N from source to target`, async ({
        page,
      }) => {
        const handles = ends(page)
        const from = centreOf(await boxOf(handles[first]))
        const to = centreOf(await boxOf(handles[second]))

        await drag(page, from, { x: to.x - from.x, y: to.y - from.y })

        await expectOneToMany(page)
      })

      test(`a click on the ${first} handle, then the ${second}, makes a 1:N from source to target`, async ({
        page,
      }) => {
        const handles = ends(page)

        await handles[first].click()
        await handles[second].click()

        await expectOneToMany(page)
      })
    }

    test('a drag ending near the other handle connects, within 20 px and not beyond', async ({ page }) => {
      const handles = ends(page)
      const from = centreOf(await boxOf(handles.source))
      const to = centreOf(await boxOf(handles.target))

      // The radius is 20 px of the diagram, so it is zoomed with it. A target handle is on its table's left edge, so a
      // point left of it is over bare canvas.
      const { scale } = await view(page)
      await drag(page, from, { x: to.x - 24 * scale - from.x, y: to.y - from.y })
      await settle(page)
      await expect(edgeLabels(page)).toHaveCount(0)

      await drag(page, from, { x: to.x - 16 * scale - from.x, y: to.y - from.y })
      await expectOneToMany(page)
    })

    test('two handles of the same kind make no relation', async ({ page }) => {
      // Not the posts table's source handles: they lie under the MiniMap.
      for (const [first, second] of [
        [handle(page, 'users', 1, 'source'), handle(page, 'users', 2, 'source')],
        [handle(page, 'users', 1, 'target'), handle(page, 'posts', 2, 'target')],
      ] as const) {
        const from = centreOf(await boxOf(first))
        const to = centreOf(await boxOf(second))
        await drag(page, from, { x: to.x - from.x, y: to.y - from.y })
        await first.click()
        await second.click()
        await settle(page)
        await expect(edgeLabels(page)).toHaveCount(0)
        // A click on bare canvas drops the handle the last click may have picked up.
        const bare = await background(page)
        await page.mouse.click(bare.x, bare.y)
      }

      // The control: a pair of the two kinds does connect, and that is then the only relation there is.
      const handles = ends(page)
      await handles.source.click()
      await handles.target.click()
      await expectOneToMany(page)
    })
  })

  test.describe('a relation', () => {
    test('its label menu changes the kind and deletes it', async ({ page }) => {
      // Four waits for the autosave.
      test.slow()
      await openDiagram(page, { ...DIAGRAM, relationships: [RELATION] })
      const label = edgeLabels(page)
      const option = (name: string) => canvasOf(page).getByRole('button', { exact: true, name })
      await expect(label).toHaveText('1:N')
      await expect(option('Delete')).toHaveCount(0)

      for (const kind of ['1:1', 'N:M', '1:N']) {
        await label.click()
        await expect(option('Delete')).toBeVisible()
        await option(kind).click()
        await expect(option('Delete')).toHaveCount(0)
        await expect(label).toHaveText(kind)
        await expect.poll(() => storedRelations(page), SAVED).toEqual([{ ...RELATION, relationType: kind }])
      }

      await label.click()
      await option('Delete').click()
      await expect(label).toHaveCount(0)
      await expect.poll(() => storedRelations(page), SAVED).toEqual([])
    })
  })

  test.describe('MiniMap', () => {
    test.beforeEach(({ page }) => openDiagram(page, DIAGRAM))

    const miniMap = (page: Page) => canvasOf(page).getByRole('img', { name: 'Mini Map' })

    test('dragging on it moves the view', async ({ page }) => {
      const map = await boxOf(miniMap(page))
      const canvas = await boxOf(canvasOf(page))
      const tables = await tablesBox(page, DIAGRAM)
      const start = await view(page)
      // The MiniMap draws everything in sight, the tables and the visible canvas, so one of its pixels is that many on
      // screen. The view goes the other way from the pointer, as the view's own frame follows it on the map.
      const everything = {
        height: Math.max(canvas.y + canvas.height, tables.y + tables.height) - Math.min(canvas.y, tables.y),
        width: Math.max(canvas.x + canvas.width, tables.x + tables.width) - Math.min(canvas.x, tables.x),
      }
      const ratio = Math.max(everything.width / map.width, everything.height / map.height)

      // One move, because the ratio changes as the view leaves the tables behind.
      await drag(
        page,
        centreOf(map),
        { x: 20, y: -12 },
        {
          beforeRelease: () => expect.poll(async () => (await view(page)).x - start.x).toBeLessThan(-20),
          steps: 1,
        },
      )
      await settle(page)
      const end = await view(page)
      expect(end.scale).toBeCloseTo(start.scale, 3)
      expect((end.x - start.x) / (-20 * ratio)).toBeCloseTo(1, 1)
      expect((end.y - start.y) / (12 * ratio)).toBeCloseTo(1, 1)
    })

    test('the wheel on it zooms around the middle of the view, held to 0.5–2', async ({ page }) => {
      const middle = await background(page)
      const on = centreOf(await boxOf(miniMap(page)))
      const start = await view(page)
      await page.mouse.move(on.x, on.y)

      await page.mouse.wheel(0, -100)
      await expectView(page, zoomedAround(start, middle, start.scale * WHEEL_STEP))

      for (let i = 0; i < 3; i++) await page.mouse.wheel(0, -600)
      await expectView(page, zoomedAround(start, middle, MAX_ZOOM))
      for (let i = 0; i < 4; i++) await page.mouse.wheel(0, 600)
      await expectView(page, zoomedAround(start, middle, MIN_ZOOM))
    })
  })
})
