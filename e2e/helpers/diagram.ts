import { expect, type Locator, type Page } from '@playwright/test'

/**
 * DB Diagram's fixtures and DOM readings, shared by its canvas journeys and the feel scenario (e2e/perf). Everything
 * here reads the contract both builds share: the "Diagram canvas" region, the `table-node-<id>` test ids, accessible
 * names, element boxes and the stored diagram. No library's class name.
 */
export const DIAGRAM_STORAGE_KEY = 'csr-dev-tools-db-diagrams'
const DIAGRAM_ID = 'canvas-fixture'

export type FixtureTable = {
  columns: Array<{
    constraints: { isForeignKey: boolean; isNullable: boolean; isPrimaryKey: boolean; isUnique: boolean }
    id: string
    name: string
    type: string
  }>
  id: string
  name: string
  position: { x: number; y: number }
}

export type FixtureRelation = {
  id: string
  relationType: '1:1' | '1:N' | 'N:M'
  sourceColumnId: string
  sourceTableId: string
  targetColumnId: string
  targetTableId: string
}

export type FixtureDiagram = { relationships: Array<FixtureRelation>; tables: Array<FixtureTable> }

/** A table with the columns named; a column's id is `<table id>_<name>`. */
export const fixtureTable = (id: string, columns: Array<string>, x: number, y: number): FixtureTable => ({
  columns: columns.map((name) => ({
    constraints: { isForeignKey: false, isNullable: true, isPrimaryKey: false, isUnique: false },
    id: `${id}_${name}`,
    name,
    type: 'INT',
  })),
  id,
  name: id,
  position: { x, y },
})

export const canvasOf = (scope: Locator | Page): Locator => scope.getByRole('region', { name: 'Diagram canvas' })

export const tableNode = (page: Page, id: string): Locator => page.getByTestId(`table-node-${id}`)

/** Stores the diagram before the first load only, so a reload shows what the Tool itself stored. */
export const seedDiagram = async (page: Page, diagram: FixtureDiagram): Promise<void> => {
  const at = new Date(0).toISOString()
  const store = {
    diagrams: { [DIAGRAM_ID]: diagram },
    index: [{ createdAt: at, id: DIAGRAM_ID, name: 'Fixture', tableCount: diagram.tables.length, updatedAt: at }],
  }
  await page.addInitScript(
    ({ key, value }) => {
      if (localStorage.getItem(key) === null) localStorage.setItem(key, value)
    },
    { key: DIAGRAM_STORAGE_KEY, value: JSON.stringify(store) },
  )
}

export const storedDiagram = (page: Page): Promise<FixtureDiagram> =>
  page.evaluate(({ id, key }) => JSON.parse(localStorage.getItem(key) ?? 'null')?.diagrams[id] as FixtureDiagram, {
    id: DIAGRAM_ID,
    key: DIAGRAM_STORAGE_KEY,
  })

export type Box = { height: number; width: number; x: number; y: number }

export const boxOf = async (locator: Locator): Promise<Box> => {
  const box = await locator.boundingBox()
  if (!box) throw new Error(`${locator} has no box`)
  return box
}

export const centreOf = (box: Box): { x: number; y: number } => ({
  x: box.x + box.width / 2,
  y: box.y + box.height / 2,
})

/**
 * Where a table is on screen and how far the view is zoomed: a CSS transform changes the box but not `offsetWidth`,
 * so their ratio is the scale (ADR-0039 §3, one viewport element that carries the transform).
 */
export type View = { scale: number; x: number; y: number }

export const viewOf = (page: Page, id: string): Promise<View> =>
  tableNode(page, id).evaluate((element) => {
    const box = element.getBoundingClientRect()
    return { scale: box.width / (element as HTMLElement).offsetWidth, x: box.x, y: box.y }
  })

/** The box around every table, on screen. */
export const tablesBox = async (page: Page, diagram: FixtureDiagram): Promise<Box> => {
  const boxes = await Promise.all(diagram.tables.map((table) => boxOf(tableNode(page, table.id))))
  const x = Math.min(...boxes.map((box) => box.x))
  const y = Math.min(...boxes.map((box) => box.y))
  return {
    height: Math.max(...boxes.map((box) => box.y + box.height)) - y,
    width: Math.max(...boxes.map((box) => box.x + box.width)) - x,
    x,
    y,
  }
}

export const isInside = (inner: Box, outer: Box): boolean =>
  inner.x >= outer.x - 1 &&
  inner.y >= outer.y - 1 &&
  inner.x + inner.width <= outer.x + outer.width + 1 &&
  inner.y + inner.height <= outer.y + outer.height + 1

/**
 * Opens the Tool on a seeded diagram and waits for the fit view of the first paint. Keep the fixture's tables away
 * from the origin: unfitted they are then off the canvas, so "every table is inside" means the view has been fitted.
 */
export const openDiagram = async (page: Page, diagram: FixtureDiagram): Promise<void> => {
  await seedDiagram(page, diagram)
  await page.goto('/tools/db-diagram')
  await waitForFittedDiagram(page, diagram)
}

export const waitForFittedDiagram = async (page: Page, diagram: FixtureDiagram): Promise<void> => {
  await expect(canvasOf(page)).toBeVisible({ timeout: 15000 })
  for (const table of diagram.tables) await expect(tableNode(page, table.id)).toBeVisible()
  // The dialog scales in, so the fit has also to have stopped moving.
  let last = ''
  await expect
    .poll(async () => {
      const box = await tablesBox(page, diagram)
      const now = JSON.stringify(box)
      const settled = now === last && isInside(box, await boxOf(canvasOf(page)))
      last = now
      return settled
    })
    .toBe(true)
}
