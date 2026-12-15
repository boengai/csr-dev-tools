import { expect, type Page } from '@playwright/test'

import { toolSurface } from './selectors'

type Texts = { modified: string; original: string }

/**
 * The live diff of a comparator, typed into both editors, on a clock the test
 * steps: a diff runs, and the texts are saved, 300 ms after typing stops, and a
 * keystroke in either editor inside that wait restarts it. `shows` is what the
 * diff says of each text.
 */
export const liveDiffJourney = async (
  page: Page,
  { first, path, second, storageKey }: { first: Texts; path: string; second: Texts; storageKey: string },
  shows: { first: Array<string>; second: Array<string> },
) => {
  await page.clock.install({ time: new Date('2030-01-01T00:00:00Z') })
  await page.goto(path)
  const dialog = toolSurface(page)
  await expect(dialog).toBeVisible({ timeout: 5000 })
  const editors = dialog.locator('.cm-content')
  await expect(editors).toHaveCount(2)
  const diff = dialog.getByRole('region', { name: 'Diff output' })
  const empty = diff.locator('[data-slot="empty-state"]')
  await expect(empty).toBeVisible()
  const saved = () => page.evaluate((key) => JSON.parse(localStorage.getItem(key) ?? 'null'), storageKey)
  const type = async (editor: number, text: string) => {
    await editors.nth(editor).click()
    await page.keyboard.press('ControlOrMeta+A')
    await page.keyboard.insertText(text)
  }
  // Time now moves only by `runFor`.
  await page.clock.pauseAt(new Date('2030-01-01T01:00:00Z'))

  // Both editors, inside the one wait: nothing runs and nothing is written.
  await type(0, first.original)
  await page.clock.runFor(200)
  await type(1, first.modified)
  await page.clock.runFor(200)
  await expect(empty).toBeVisible()
  expect(await saved()).toBeNull()

  await page.clock.runFor(200)
  for (const text of shows.first) await expect(diff).toContainText(text)
  await expect(empty).toHaveCount(0)
  expect(await saved()).toEqual(first)

  // Over a diff already shown: it holds, through 400 ms of typing, until the typing stops.
  await type(0, second.original)
  await page.clock.runFor(200)
  await type(1, second.modified)
  await page.clock.runFor(200)
  for (const text of shows.first) await expect(diff).toContainText(text)
  for (const text of shows.second) await expect(diff).not.toContainText(text)
  expect(await saved()).toEqual(first)

  await page.clock.runFor(200)
  for (const text of shows.second) await expect(diff).toContainText(text)
  for (const text of shows.first) await expect(diff).not.toContainText(text)
  expect(await saved()).toEqual(second)
}
