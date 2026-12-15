import { expect, type Page } from '@playwright/test'

import { toolSurface } from './selectors'

type Texts = { modified: string; original: string }

type Timeline = {
  inputs: Array<number>
  renders: Array<number>
  writes: Array<{ at: number; value: string }>
}

declare global {
  interface Window {
    __liveDiff?: Timeline
  }
}

/** The least wait the debounce promises, with a millisecond or two for how a browser rounds a timer. */
const DEBOUNCE_MS = 295

/**
 * The live diff of a comparator, typed into both editors. A diff runs, and the
 * texts are saved, 300 ms after typing stops, and a keystroke in either editor
 * inside that wait restarts it. The browser's own clock is the only one, so
 * the check cannot lean on a speed: the page notes when each keystroke lands,
 * when the diff's text changes and when the texts are written, and every
 * change and every write must come at least 300 ms after the keystroke before
 * it. A debounce that is too short, or one that does not restart, shows as a
 * diff or a write that follows a keystroke too soon. A slow machine only
 * lengthens the waits.
 */
export const liveDiffJourney = async (
  page: Page,
  { first, path, second, storageKey }: { first: Texts; path: string; second: Texts; storageKey: string },
  shows: { first: Array<string>; second: Array<string> },
) => {
  await page.addInitScript((key) => {
    const timeline: Timeline = { inputs: [], renders: [], writes: [] }
    window.__liveDiff = timeline
    document.addEventListener(
      'beforeinput',
      (event) => {
        if (event.target instanceof Element && event.target.closest('.cm-content'))
          timeline.inputs.push(performance.now())
      },
      true,
    )
    const setItem = Storage.prototype.setItem
    Storage.prototype.setItem = function (name: string, value: string) {
      if (name === key) timeline.writes.push({ at: performance.now(), value })
      return setItem.call(this, name, value)
    }
  }, storageKey)

  await page.goto(path)
  const dialog = toolSurface(page)
  await expect(dialog).toBeVisible({ timeout: 5000 })
  const editors = dialog.locator('.cm-content')
  await expect(editors).toHaveCount(2)
  const diff = dialog.getByRole('region', { name: 'Diff output' })
  await expect(diff.locator('[data-slot="empty-state"]')).toBeVisible()
  await diff.evaluate((region) => {
    let shown = region.textContent
    new MutationObserver(() => {
      if (region.textContent === shown) return
      shown = region.textContent
      window.__liveDiff?.renders.push(performance.now())
    }).observe(region, { characterData: true, childList: true, subtree: true })
  })

  const type = async (editor: number, text: string) => {
    await editors.nth(editor).click()
    await page.keyboard.press('ControlOrMeta+A')
    await page.keyboard.insertText(text)
  }
  const saved = () => page.evaluate((key) => JSON.parse(localStorage.getItem(key) ?? 'null'), storageKey)
  const texts = async (expected: Array<string>, absent: Array<string> = []) => {
    for (const text of expected) await expect(diff).toContainText(text, { timeout: 5000 })
    for (const text of absent) await expect(diff).not.toContainText(text)
  }

  // Both editors inside one wait.
  await type(0, first.original)
  await page.waitForTimeout(100)
  await type(1, first.modified)
  await texts(shows.first)
  await expect(diff.locator('[data-slot="empty-state"]')).toHaveCount(0)
  await expect.poll(saved).toEqual(first)

  // Over a diff already shown, with one editor after the other.
  await type(0, second.original)
  await page.waitForTimeout(100)
  await type(1, second.modified)
  await texts(shows.second, shows.first)
  await expect.poll(saved).toEqual(second)

  const timeline = await page.evaluate(() => window.__liveDiff)
  if (!timeline) throw new Error('the page kept no timeline')
  const sinceKeystroke = (at: number) => at - Math.max(...timeline.inputs.filter((input) => input <= at))
  const changes = [...timeline.renders, ...timeline.writes.map((write) => write.at)]
  expect(changes.length).toBeGreaterThanOrEqual(4)
  for (const at of changes) expect(sinceKeystroke(at)).toBeGreaterThanOrEqual(DEBOUNCE_MS)
}
