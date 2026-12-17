import { readFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'

import { expect, test } from '@playwright/test'

import { toolSurface } from './helpers/selectors'

const fixturePath = (name: string): string =>
  fileURLToPath(new URL(`../crates/logic/pdf-decrypt/tests/fixtures/pdf/${name}`, import.meta.url))

/** Text of page 1, read back the way a PDF viewer would. */
const pageOneText = async (path: string): Promise<string> => {
  const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path)), verbosity: 0 }).promise
  const content = await (await doc.getPage(1)).getTextContent()
  return content.items.map((item) => ('str' in item ? item.str : '')).join('')
}

/** Data of the file attachment annotation on page 1, read back with pdf.js. */
const pageOneAttachment = async (path: string): Promise<string | null> => {
  const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path)), verbosity: 0 }).promise
  const annotations = await (await doc.getPage(1)).getAnnotations()
  const annotation = annotations.find((candidate) => candidate.subtype === 'FileAttachment')
  const content = annotation ? await doc.getAttachmentContent(annotation.fileId) : null
  return content ? new TextDecoder().decode(content) : null
}

test.describe('Combine PDF', () => {
  // #61: a file with only an owner password opens without one, so its
  // thumbnails always looked right. Only the downloaded pages were blank.
  for (const name of ['rc4-128.pdf', 'aes-256-objstm.pdf']) {
    test(`keeps the page content of ${name}, encrypted with an empty user password`, async ({ page }) => {
      await page.goto('/tools/combine-pdf')
      const dialog = toolSurface(page)
      await dialog.locator('input[type="file"]').setInputFiles(fixturePath(name))
      await expect(dialog.getByRole('img', { name: `${name} page 1` })).toBeVisible()

      const [download] = await Promise.all([
        page.waitForEvent('download'),
        dialog.getByRole('button', { name: 'Download' }).click(),
      ])
      expect(await pageOneText(await download.path())).toBe('Encrypted fixture page one')
      await expect(dialog.getByText(/Skipped/)).toHaveCount(0)
    })
  }

  // #285: the pages are encrypted and the attachment stays clear (/EFF /Identity).
  for (const name of ['rc4-clear-attachment.pdf', 'aes-128-clear-attachment.pdf']) {
    test(`merges ${name} with its clear attachment intact`, async ({ page }) => {
      const errors: Array<string> = []
      page.on('pageerror', (error) => errors.push(error.message))
      await page.goto('/tools/combine-pdf')
      const dialog = toolSurface(page)
      await dialog.locator('input[type="file"]').setInputFiles(fixturePath(name))
      await expect(dialog.getByRole('img', { name: `${name} page 1` })).toBeVisible()

      const [download] = await Promise.all([
        page.waitForEvent('download'),
        dialog.getByRole('button', { name: 'Download' }).click(),
      ])
      const merged = await download.path()
      expect(await pageOneText(merged)).toBe('Encrypted fixture page one')
      expect(await pageOneAttachment(merged)).toBe('clear attachment')
      await expect(dialog.getByText(/Skipped/)).toHaveCount(0)
      expect(errors).toEqual([])
    })
  }

  test('still skips a PDF with a page it cannot decrypt', async ({ page }) => {
    await page.goto('/tools/combine-pdf')
    const dialog = toolSurface(page)
    await dialog.locator('input[type="file"]').setInputFiles(fixturePath('aes-128-bad-length.pdf'))
    await expect(dialog.getByText('Skipped 1 unsupported file: aes-128-bad-length.pdf')).toBeVisible()
  })

  test('rejects a PDF that needs a password', async ({ page }) => {
    await page.goto('/tools/combine-pdf')
    const dialog = toolSurface(page)
    await dialog.locator('input[type="file"]').setInputFiles(fixturePath('locked.pdf'))
    await expect(dialog.getByText('Skipped 1 unsupported file: locked.pdf')).toBeVisible()
    await expect(dialog.getByRole('button', { name: 'Download' })).toHaveCount(0)
  })

  // #882: after an edit the preview stays, and Download is unavailable (but
  // still on screen and focusable) until the compile of that edit ends.
  test('holds Download back from the edit until its compile ends', async ({ page }) => {
    await page.goto('/tools/combine-pdf')
    const dialog = toolSurface(page)
    const input = dialog.locator('input[type="file"]')
    await input.setInputFiles(fixturePath('plain.pdf'))
    const download = dialog.getByRole('button', { name: 'Download' })
    await expect(download).toBeEnabled()

    // Log every state the button takes, from inside the page, so a frame
    // between the edit and the compile is not missed by polling.
    await download.evaluate((button) => {
      const states: Array<string> = [button.getAttribute('aria-disabled') ?? 'false']
      Object.assign(window, { __downloadStates: states })
      new MutationObserver(() => {
        states.push(button.getAttribute('aria-disabled') ?? 'false')
      }).observe(button, { attributeFilter: ['aria-disabled'], attributes: true })
    })
    await download.focus()

    await input.setInputFiles(fixturePath('plain.pdf'))
    await expect(dialog.getByRole('img', { name: 'plain.pdf page 1' })).toHaveCount(2)
    await expect(download).toBeEnabled()
    await expect(download).toBeFocused()

    const states = await page.evaluate(
      () => (window as unknown as { __downloadStates: Array<string> }).__downloadStates,
    )
    expect(states).toContain('true')
    expect(states.at(-1)).toBe('false')
  })
})
