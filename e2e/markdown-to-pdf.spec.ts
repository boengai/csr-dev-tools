import { readFile } from 'node:fs/promises'

import { expect, type Page, test } from '@playwright/test'

import { codeInput, toolSurface } from './helpers/selectors'

const SOURCE = 'markdown-to-pdf-source'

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

test.describe('Markdown to PDF', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/markdown-to-pdf')
  })

  test('opens on the empty preview, with Download disabled', async ({ page }) => {
    const dialog = toolSurface(page)
    await expect(dialog.getByText('Markdown Input', { exact: true })).toBeVisible()
    await expect(dialog.getByLabel('Empty preview')).toBeVisible()
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeDisabled()
  })

  test('types Markdown → a typeset page preview and a PDF download carrying the text', async ({ page }) => {
    const dialog = toolSurface(page)
    await fillSource(page, '# Quarterly Report\n\nHello **world**.')

    // The dev WASM is large; give the first compile room.
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    await expect(dialog.getByLabel('Empty preview')).toHaveCount(0)

    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    await expect(downloadButton).toBeEnabled()
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    expect(download.suggestedFilename()).toMatch(/^csr-dev-tools_markdown_\d+\.pdf$/)

    const text = await pageOneText(await download.path())
    expect(text).toContain('Quarterly')
    expect(text).toContain('Report')
    // The paragraph too, not just the heading.
    expect(text).toContain('Hello')
    expect(text).toContain('world')
    // Typeset, not the markup printed verbatim.
    expect(text).not.toContain('#')
    expect(text).not.toContain('**')
  })

  test('rejects input over the size limit in the status slot, then recovers', async ({ page }) => {
    const dialog = toolSurface(page)
    const alert = dialog.locator('[data-slot="tool-status"] [role="alert"]')

    // A PDF first, so the error has a stale preview and Download to hide.
    await fillSource(page, '# Before the limit')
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

    await fillSource(page, '# Back under the limit')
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

    // 100,000 characters are 300,000 bytes: the limit counted bytes once, and refused this.
    await fillSource(page, `# 見出し\n\n${'あ'.repeat(100_000)}`)
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 90000 })
    await expect(alert).toHaveCount(0)
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled()

    // The same count of characters in any script is the limit.
    await fillSource(page, 'あ'.repeat(262145))
    await expect(alert).toHaveText('Input too large (262,145 characters). Maximum is 262,144 characters.', {
      timeout: 10000,
    })
  })

  test('a source replaced while the worker loads is the first one the worker is sent (#929)', async ({ page }) => {
    const dialog = toolSurface(page)
    const sent: Array<string> = []
    await page.exposeFunction('recordPayload', (payload: string) => sent.push(payload))
    await page.addInitScript(() => {
      const post = Worker.prototype.postMessage
      Worker.prototype.postMessage = function (message: unknown, ...rest: Array<never>) {
        const payload = (message as { payload?: unknown } | null)?.payload
        if (typeof payload === 'string') {
          ;(window as unknown as { recordPayload: (payload: string) => void }).recordPayload(payload)
        }
        return post.call(this, message, ...(rest as []))
      }
    })
    // The Typst worker's wasm is held back, so the worker is still loading when the source is replaced.
    let loads = 0
    let release = () => {}
    const held = new Promise<void>((resolve) => {
      release = resolve
    })
    await page.route(/typst_bg[^/]*\.wasm/, async (route) => {
      loads += 1
      await held
      await route.continue().catch(() => {})
    })
    await page.goto('/tools/markdown-to-pdf')

    await fillSource(page, '# One')
    await expect.poll(() => loads).toBe(1)
    await fillSource(page, '# Two')
    // The 300 ms the source rests, with room.
    await page.waitForTimeout(1500)
    release()

    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 60000 })
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    const text = await pageOneText(await download.path())
    expect(text).toContain('Two')
    expect(text).not.toContain('One')
    // The worker was never sent the replaced source. What it is asked for before the source is
    // blank, and has no compile.
    expect(sent.filter((payload) => payload.trim() !== '')).toEqual(['# Two'])
  })

  test('a list keeps its start number and its nesting, and deep nesting still compiles', async ({ page }) => {
    const dialog = toolSurface(page)
    const errors: Array<string> = []
    page.on('pageerror', (error) => errors.push(error.message))
    const alert = dialog.locator('[data-slot="tool-status"] [role="alert"]')

    await fillSource(page, '5. five\n6. six\n   - nested\n7. seven')
    await expect(dialog.getByLabel('Page 1').locator('svg')).toBeVisible({ timeout: 30000 })
    let [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    let path = await download.path()
    const text = await pageOneText(path)
    expect(text).toContain('5.')
    expect(text).toContain('7.')
    expect(text).not.toContain('1.')
    const runs = await pageOneRuns(path)
    expect(startOf(runs, 'nested')).toBeGreaterThan(startOf(runs, 'six'))
    expect(startOf(runs, 'seven')).toBeCloseTo(startOf(runs, 'six'), 1)

    // Far past what Typst can nest: the preview is still there, with the text.
    // The last PDF stays up until the new one is compiled, so wait for the change.
    const preview = dialog.getByLabel('Page 1').locator('svg')
    const before = await preview.innerHTML()
    await fillSource(page, `${'> '.repeat(100)}deepest\n\n${'- '.repeat(100)}bottom`)
    await expect.poll(() => preview.innerHTML(), { timeout: 30000 }).not.toBe(before)
    await expect(alert).toHaveCount(0)
    ;[download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    path = await download.path()
    const deep = await pageOneText(path)
    expect(deep).toContain('deepest')
    expect(deep).toContain('bottom')
    expect(errors).toEqual([])
  })
})
