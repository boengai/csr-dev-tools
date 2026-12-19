import { readFile } from 'node:fs/promises'

import { expect, type Page, test } from '@playwright/test'

import { codeInput, toolSurface } from './helpers/selectors'

const SOURCE = 'html-to-pdf-source'

/** Text of page 1, read back the way a PDF viewer would. */
const pageOneText = async (path: string): Promise<string> => {
  const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path)), verbosity: 0 }).promise
  const content = await (await doc.getPage(1)).getTextContent()
  return content.items.map((item) => ('str' in item ? item.str : '')).join('')
}

/** Where each run of text on page 1 starts, in PDF points, so indentation can be compared. */
const pageOneRuns = async (path: string): Promise<Array<{ str: string; x: number }>> => {
  const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path)), verbosity: 0 }).promise
  const content = await (await doc.getPage(1)).getTextContent()
  return content.items.flatMap((item) =>
    'str' in item && item.str.trim() !== '' ? [{ str: item.str, x: item.transform[4] }] : [],
  )
}

/** The x of the first run that starts with `word`. */
const startOf = (runs: Array<{ str: string; x: number }>, word: string): number => {
  const run = runs.find((r) => r.str.trim().startsWith(word))
  if (!run) throw new Error(`no run starts with ${word}: ${JSON.stringify(runs)}`)
  return run.x
}

/** Type into the source editor through its test id + textbox role, not CodeMirror's classes. */
const fillSource = async (page: Page, text: string) => {
  const editor = codeInput.byName(page, SOURCE).getByRole('textbox')
  await editor.click()
  await page.keyboard.press('ControlOrMeta+A')
  await page.keyboard.insertText(text)
}

test.describe('HTML to PDF', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/html-to-pdf')
  })

  test('opens on the empty preview, with Download disabled', async ({ page }) => {
    const dialog = toolSurface(page)
    await expect(dialog.getByText('HTML Input', { exact: true })).toBeVisible()
    await expect(dialog.getByLabel('Empty preview')).toBeVisible()
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeDisabled()
  })

  test('types HTML → a typeset page preview and a PDF download carrying the text', async ({ page }) => {
    const dialog = toolSurface(page)
    await fillSource(page, '<h1>Quarterly Report</h1>\n<p>Hello <strong>world</strong>.</p>')

    // The dev WASM is large; give the first compile room.
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    await expect(dialog.getByLabel('Empty preview')).toHaveCount(0)

    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    await expect(downloadButton).toBeEnabled()
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    expect(download.suggestedFilename()).toMatch(/^csr-dev-tools_html_\d+\.pdf$/)

    const text = await pageOneText(await download.path())
    expect(text).toContain('Quarterly')
    expect(text).toContain('Report')
    // The paragraph too, not just the heading.
    expect(text).toContain('Hello')
    expect(text).toContain('world')
    // Typeset, not the markup printed verbatim.
    expect(text).not.toMatch(/<\/?(h1|p|strong)>/)
  })

  test('rejects input over the size limit in the status slot, then recovers', async ({ page }) => {
    const dialog = toolSurface(page)
    const alert = dialog.locator('[data-slot="tool-status"] [role="alert"]')

    // A PDF first, so the error has a stale preview and Download to hide.
    await fillSource(page, '<h1>Before the limit</h1>')
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled()

    await fillSource(page, 'x'.repeat(262145))
    await expect(alert).toHaveText('Input too large (262,145 characters). Maximum is 262,144 characters.', {
      timeout: 10000,
    })
    // Stale output is suppressed on error: no preview, no Download.
    await expect(dialog.getByRole('button', { name: 'Download' })).toHaveCount(0)
    await expect(dialog.getByLabel('Page 1')).toHaveCount(0)
    await expect(dialog.getByLabel('Empty preview')).toHaveCount(0)

    await fillSource(page, '<h1>Back under the limit</h1>')
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    await expect(alert).toHaveCount(0)
    // The download is the recovered source's PDF, not the one from before the error.
    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    await expect(downloadButton).toBeEnabled()
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    const text = await pageOneText(await download.path())
    expect(text).toContain('Back')
    expect(text).not.toContain('Before')
  })

  test('takes a Japanese document over 256 KiB of UTF-8, and refuses one past the limit in characters (#905)', async ({
    page,
  }) => {
    const dialog = toolSurface(page)
    const alert = dialog.locator('[data-slot="tool-status"] [role="alert"]')

    await fillSource(page, `<h1>見出し</h1><p>${'あ'.repeat(100_000)}</p>`)
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 90000 })
    await expect(alert).toHaveCount(0)
    // The PDF of the source is shown, so Download is armed with it, not once the last page is drawn (#923).
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled()

    await fillSource(page, 'あ'.repeat(262145))
    await expect(alert).toHaveText('Input too large (262,145 characters). Maximum is 262,144 characters.', {
      timeout: 10000,
    })
  })

  test('a nested list stays nested in the PDF', async ({ page }) => {
    const dialog = toolSurface(page)
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))

    await fillSource(
      page,
      '<ul>\n  <li>parent\n    <ul>\n      <li>child</li>\n    </ul>\n  </li>\n  <li>sibling</li>\n</ul>',
    )
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    const runs = await pageOneRuns(await download.path())
    expect(startOf(runs, 'child')).toBeGreaterThan(startOf(runs, 'parent'))
    expect(startOf(runs, 'sibling')).toBeCloseTo(startOf(runs, 'parent'), 1)
    expect(errors).toEqual([])
  })
})
