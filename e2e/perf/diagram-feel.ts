/**
 * DB Diagram's feel scenario (ADR-0039 §2): 50 tables and 49 relations, three gestures of about 2 s (drag a table, pan
 * the background, wheel zoom), the p95 frame time of each from a Chrome performance trace, median of 3 runs.
 *
 * Point it at a build that is already being served:
 *
 *   React:   pnpm build && pnpm preview --port 4173,  then  node e2e/perf/diagram-feel.ts
 *   Dioxus:  serve dist-dioxus, then  node e2e/perf/diagram-feel.ts --url http://localhost:<port>
 *
 * The bar's numbers come from GPU Chrome (`channel: 'chrome'`, headed) on the maintainer's Mac, on mains power with
 * sleep blocked (`caffeinate -dis node e2e/perf/diagram-feel.ts`). `--bundled` runs Playwright's Chromium instead, for
 * a machine with no Chrome: it shows the scenario works, and its numbers are not the bar's.
 *
 * Flags: --url <base>  --runs <n>  --bundled  --headed (with --bundled; GPU Chrome is always headed)
 */
/* oxlint-disable no-console -- a command-line script: the report is its output. */
import { execFileSync } from 'node:child_process'
import { cpus, loadavg, platform, release, totalmem } from 'node:os'
import { parseArgs } from 'node:util'

import { type Browser, type CDPSession, chromium, expect, type Page } from '@playwright/test'

import {
  boxOf,
  canvasOf,
  centreOf,
  type FixtureDiagram,
  fixtureTable,
  seedDiagram,
  tableNode,
  viewOf,
} from '../helpers/diagram.ts'

const TABLES = 50
const COLUMNS_PER_ROW = 7
const VIEWPORT = { height: 900, width: 1440 }
const GESTURE_MS = 2000
/** Faster than the display, so that every frame has input to draw, whatever the driver's timers do. */
const INPUT_EVERY_MS = 8
/** A gesture that drew fewer frames than this did not run: 2 s at 10 frames a second. */
const MIN_FRAMES = 20

const feelDiagram = (): FixtureDiagram => {
  const tables = Array.from({ length: TABLES }, (_, i) =>
    fixtureTable(
      `table_${i}`,
      ['id', 'parent_id', 'name'],
      (i % COLUMNS_PER_ROW) * 560,
      Math.floor(i / COLUMNS_PER_ROW) * 260,
    ),
  )
  return {
    relationships: tables.slice(1).map((table, i) => ({
      id: `relation_${i}`,
      relationType: '1:N',
      sourceColumnId: `table_${i}_id`,
      sourceTableId: `table_${i}`,
      targetColumnId: `${table.id}_parent_id`,
      targetTableId: table.id,
    })),
    tables,
  }
}

type Point = { x: number; y: number }

/** Calls `step` with the gesture's progress, 0 to 1, every few ms for the length of a gesture. */
const play = async (step: (progress: number) => Promise<unknown>) => {
  const steps = Math.round(GESTURE_MS / INPUT_EVERY_MS)
  const start = performance.now()
  const sent: Array<Promise<unknown>> = []
  const failures: Array<unknown> = []
  for (let i = 1; i <= steps; i++) {
    const wait = start + i * INPUT_EVERY_MS - performance.now()
    if (wait > 0) await new Promise((resolve) => setTimeout(resolve, wait))
    // Not awaited: waiting for the page to handle each event would slow the input to the page's own pace.
    // Caught at once: a rejection left until the end would take the process down with the browser still open.
    sent.push(step(i / steps).catch((error: unknown) => failures.push(error)))
  }
  await Promise.all(sent)
  if (failures.length) throw failures[0]
}

/** A press, a loop and a quarter below and beside the start, and a release away from where it began. */
const dragAlongLoop = async (input: CDPSession, start: Point) => {
  const at = (progress: number): Point => ({
    x: start.x + 150 * Math.sin(2 * Math.PI * 1.25 * progress),
    y: start.y + 60 * (1 - Math.cos(2 * Math.PI * 1.25 * progress)),
  })
  const mouse = (type: 'mouseMoved' | 'mousePressed' | 'mouseReleased', point: Point) =>
    input.send('Input.dispatchMouseEvent', { button: 'left', buttons: 1, clickCount: 1, type, ...point })
  await input.send('Input.dispatchMouseEvent', { type: 'mouseMoved', ...start })
  await mouse('mousePressed', start)
  await play((progress) => mouse('mouseMoved', at(progress)))
  await mouse('mouseReleased', at(1))
}

const wheelInAndOut = (input: CDPSession, point: Point) =>
  play((progress) =>
    input.send('Input.dispatchMouseEvent', {
      deltaX: 0,
      deltaY: progress <= 0.5 ? -4 : 2.5,
      type: 'mouseWheel',
      ...point,
    }),
  )

/** The id of the table whose header is nearest the middle of the canvas, and the point to hold it by. */
const middleTable = async (page: Page): Promise<{ grip: Point; id: string }> => {
  const middle = centreOf(await boxOf(canvasOf(page)))
  const grips = await page.getByRole('button', { name: /^Delete table/ }).evaluateAll((buttons) =>
    buttons.map((button) => {
      const node = button.closest('[data-testid^="table-node-"]') as HTMLElement
      const remove = button.getBoundingClientRect()
      const box = node.getBoundingClientRect()
      return {
        id: (node.dataset.testid as string).replace('table-node-', ''),
        x: box.x + box.width / 2,
        y: remove.y + remove.height / 2,
      }
    }),
  )
  const distance = (grip: Point) => Math.hypot(grip.x - middle.x, grip.y - middle.y)
  const [nearest] = [...grips].sort((a, b) => distance(a) - distance(b))
  if (!nearest) throw new Error('no table on the canvas')
  return { grip: { x: nearest.x, y: nearest.y }, id: nearest.id }
}

/** A point near the middle of the canvas that is no table, button or edge. */
const barePoint = async (page: Page): Promise<Point> => {
  const middle = centreOf(await boxOf(canvasOf(page)))
  const found = await page.evaluate(({ x, y }) => {
    for (let radius = 0; radius < 300; radius += 10) {
      for (let angle = 0; angle < 2 * Math.PI; angle += Math.PI / 8) {
        const point = { x: x + radius * Math.cos(angle), y: y + radius * Math.sin(angle) }
        const element = document.elementFromPoint(point.x, point.y)
        if (element && !element.closest('[data-testid^="table-node-"], button, path, [role="img"]')) return point
      }
    }
    return null
  }, middle)
  if (!found) throw new Error('no bare canvas near the middle')
  return found
}

type TraceEvent = { name: string; pid: number; ts: number }

/** The times between the frames the page's compositor drew while the gesture ran, in ms. */
const frameTimes = async (browser: Browser, page: Page, gesture: () => Promise<unknown>) => {
  await browser.startTracing(page, {
    categories: ['blink.user_timing', 'disabled-by-default-devtools.timeline.frame'],
  })
  await page.evaluate(() => performance.mark('gesture-start'))
  await gesture()
  await page.evaluate(() => performance.mark('gesture-end'))
  const { traceEvents } = JSON.parse((await browser.stopTracing()).toString()) as { traceEvents: Array<TraceEvent> }
  const start = traceEvents.find((event) => event.name === 'gesture-start')
  const end = traceEvents.find((event) => event.name === 'gesture-end')
  if (!start || !end) throw new Error('the trace holds no gesture marks')
  const drawn = traceEvents
    .filter((event) => event.name === 'DrawFrame' && event.pid === start.pid)
    .map((event) => event.ts)
    .filter((ts) => ts >= start.ts && ts <= end.ts)
    .sort((a, b) => a - b)
  if (drawn.length < MIN_FRAMES) throw new Error(`only ${drawn.length} frames were drawn during the gesture`)
  return drawn.slice(1).map((ts, i) => (ts - (drawn[i] as number)) / 1000)
}

const p95 = (values: Array<number>) => [...values].sort((a, b) => a - b)[Math.ceil(values.length * 0.95) - 1] as number

const median = (values: Array<number>) => {
  const sorted = [...values].sort((a, b) => a - b)
  const middle = Math.floor(sorted.length / 2)
  return sorted.length % 2
    ? (sorted[middle] as number)
    : ((sorted[middle - 1] as number) + (sorted[middle] as number)) / 2
}

const GESTURES = ['drag a table', 'pan', 'wheel zoom'] as const
type Gesture = (typeof GESTURES)[number]

/** One run: a fresh page, the fixture, the three gestures. Each is checked to have moved something. */
const run = async (browser: Browser, baseURL: string): Promise<Record<Gesture, number>> => {
  const context = await browser.newContext({ baseURL, viewport: VIEWPORT })
  try {
    const page = await context.newPage()
    const diagram = feelDiagram()
    await seedDiagram(page, diagram)
    await page.goto('/tools/db-diagram')
    await expect(canvasOf(page)).toBeVisible({ timeout: 30_000 })
    await expect(page.getByTestId(/^table-node-/)).toHaveCount(TABLES)
    await expect(page.getByTestId(/^edge-label-/)).toHaveCount(TABLES - 1)
    // The fit view and the dialog's entrance.
    await page.waitForTimeout(1500)
    const input = await context.newCDPSession(page)

    const { grip, id } = await middleTable(page)
    const other = id === 'table_0' ? 'table_1' : 'table_0'
    const tableBefore = await boxOf(tableNode(page, id))
    const otherBefore = await viewOf(page, other)
    const drag = p95(await frameTimes(browser, page, () => dragAlongLoop(input, grip)))
    const tableAfter = await boxOf(tableNode(page, id))
    if (Math.hypot(tableAfter.x - tableBefore.x, tableAfter.y - tableBefore.y) < 50)
      throw new Error('the dragged table did not move')
    const otherAfter = await viewOf(page, other)
    if (Math.hypot(otherAfter.x - otherBefore.x, otherAfter.y - otherBefore.y) > 1)
      throw new Error('another table moved too: the view panned instead of the table being dragged')
    // Past the autosave's 3 s debounce, so that the save does not land in the next gesture.
    await page.waitForTimeout(3500)

    const from = await barePoint(page)
    const viewBefore = await viewOf(page, 'table_0')
    const secondBefore = await viewOf(page, 'table_1')
    const pan = p95(await frameTimes(browser, page, () => dragAlongLoop(input, from)))
    const viewAfter = await viewOf(page, 'table_0')
    if (Math.hypot(viewAfter.x - viewBefore.x, viewAfter.y - viewBefore.y) < 50) throw new Error('the view did not pan')
    const secondAfter = await viewOf(page, 'table_1')
    if (
      Math.hypot(
        secondAfter.x - secondBefore.x - (viewAfter.x - viewBefore.x),
        secondAfter.y - secondBefore.y - (viewAfter.y - viewBefore.y),
      ) > 1
    )
      throw new Error('the tables moved apart: a table was dragged instead of the view panned')
    await page.waitForTimeout(500)

    const middle = centreOf(await boxOf(canvasOf(page)))
    const zoom = p95(await frameTimes(browser, page, () => wheelInAndOut(input, middle)))
    const zoomed = await viewOf(page, 'table_0')
    // In by 2^0.96 and back out by 2^-0.6 leaves 1.28 times the start; without the way out it would be near double.
    const ratio = zoomed.scale / viewAfter.scale
    if (ratio < 1.15 || ratio > 1.45)
      throw new Error(`the view ended ${ratio.toFixed(2)} times as large, not 1.28: it did not zoom both ways`)

    return { 'drag a table': drag, pan, 'wheel zoom': zoom }
  } finally {
    await context.close()
  }
}

const quiet = (command: string, args: Array<string>) => {
  try {
    return execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim()
  } catch {
    return ''
  }
}

const { values: flags } = parseArgs({
  options: {
    bundled: { default: false, type: 'boolean' },
    headed: { default: false, type: 'boolean' },
    runs: { default: '3', type: 'string' },
    url: { default: 'http://localhost:4173', type: 'string' },
  },
})
const runs = Number(flags.runs)
if (!Number.isInteger(runs) || runs < 1) throw new Error(`--runs takes a whole number above 0, not ${flags.runs}`)

const browser = await chromium
  .launch(flags.bundled ? { headless: !flags.headed } : { channel: 'chrome', headless: false })
  .catch((error: unknown) => {
    if (!flags.bundled)
      console.error("Google Chrome did not start. On a machine with none, --bundled runs Playwright's Chromium.")
    throw error
  })

try {
  const gpu = await (await browser.newBrowserCDPSession()).send('SystemInfo.getInfo')
  const compositing = (gpu.gpu.featureStatus as Record<string, string> | undefined)?.gpu_compositing ?? 'unknown'
  const load = () => loadavg()[0]?.toFixed(2)

  console.log(`url:      ${flags.url}`)
  console.log(
    `browser:  ${flags.bundled ? "Playwright's bundled Chromium" : "Google Chrome (channel: 'chrome')"} ${browser.version()}, ${flags.bundled && !flags.headed ? 'headless' : 'headed'}`,
  )
  console.log(`GPU:      ${gpu.gpu.devices[0]?.deviceString || 'none reported'}; gpu_compositing: ${compositing}`)
  console.log(
    `machine:  ${cpus()[0]?.model}, ${cpus().length} CPUs, ${Math.round(totalmem() / 2 ** 30)} GB, ${platform()} ${release()}`,
  )
  console.log(`power:    ${quiet('pmset', ['-g', 'batt']).split('\n')[0] || 'not detected, state it with the numbers'}`)
  console.log(`commit:   ${quiet('git', ['rev-parse', 'HEAD'])} (of this checkout; the served build is yours to match)`)
  if (flags.bundled || !compositing.startsWith('enabled'))
    console.log("NOT THE BAR'S NUMBERS: ADR-0039 asks for GPU Chrome. These only show that the scenario runs.")

  const results: Array<Record<Gesture, number>> = []
  for (let i = 1; i <= runs; i++) {
    const before = load()
    const result = await run(browser, flags.url)
    results.push(result)
    console.log(
      `run ${i}:    ${GESTURES.map((name) => `${name} ${result[name].toFixed(1)} ms`).join(', ')}  (load ${before} to ${load()})`,
    )
  }

  console.log(`\np95 frame time, median of ${runs}:`)
  for (const name of GESTURES)
    console.log(`  ${name.padEnd(14)}${median(results.map((result) => result[name])).toFixed(1)} ms`)
} finally {
  await browser.close()
}
