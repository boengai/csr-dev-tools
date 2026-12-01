import { readFile } from 'node:fs/promises'

import { expect, type Page, test } from '@playwright/test'

import { toolSurface } from './helpers/selectors'

/** Draw a solid `width`×`height` PNG in the page and hand its bytes back to Node. */
const makePng = async (page: Page, width: number, height: number, color: string) => {
  const base64 = await page.evaluate(
    ([w, h, c]) => {
      const canvas = document.createElement('canvas')
      canvas.width = w as number
      canvas.height = h as number
      const ctx = canvas.getContext('2d')
      if (!ctx) throw new Error('no 2d context')
      ctx.fillStyle = c as string
      ctx.fillRect(0, 0, canvas.width, canvas.height)
      return canvas.toDataURL('image/png').split(',')[1] ?? ''
    },
    [width, height, color] as const,
  )
  return Buffer.from(base64, 'base64')
}

type Pick = { name: string; buffer: Buffer; mimeType?: string }

/** The route opens on its upload area; the hidden file input carries the Tool's name. */
const pickFiles = async (page: Page, files: Array<Pick>) => {
  await page
    .locator('input[name="image-to-pdf-source"]')
    .setInputFiles(files.map((f) => ({ buffer: f.buffer, mimeType: f.mimeType ?? 'image/png', name: f.name })))
}

/** Each page of a downloaded PDF: its /Rotate and how many images it paints. */
const pdfPages = async (path: string): Promise<Array<{ images: number; rotate: number }>> => {
  const pdfjs = await import('pdfjs-dist/legacy/build/pdf.mjs')
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(path)), verbosity: 0 }).promise
  const pages = []
  for (let i = 1; i <= doc.numPages; i++) {
    const page = await doc.getPage(i)
    const { fnArray } = await page.getOperatorList()
    pages.push({ images: fnArray.filter((op) => op === pdfjs.OPS.paintImageXObject).length, rotate: page.rotate })
  }
  return pages
}

/** Whether a rendered preview page is wider than tall, i.e. drawn on its side. */
const isLandscape = (page: Page, name: string) =>
  toolSurface(page)
    .getByRole('img', { name })
    .evaluate((img: HTMLImageElement) => img.complete && img.naturalWidth > img.naturalHeight)

test.describe('Image to PDF', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/tools/image-to-pdf')
  })

  test('combines two PNGs into a two-page PDF, one image per page', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [
      { name: 'wide.png', buffer: await makePng(page, 400, 200, '#e11d48') },
      { name: 'tall.png', buffer: await makePng(page, 100, 300, '#2563eb') },
    ])

    // A card per image, numbered in order.
    await expect(dialog.getByRole('img', { name: 'wide.png' })).toBeVisible()
    await expect(dialog.getByRole('img', { name: 'tall.png' })).toBeVisible()
    await expect(dialog.getByText('Page 1', { exact: true })).toBeVisible()
    await expect(dialog.getByText('Page 2', { exact: true })).toBeVisible()
    await expect(dialog.getByRole('checkbox', { name: '1 image per page' })).toBeChecked()

    // Rotating a card is reflected on its rotate control.
    const rotate = dialog.getByRole('button', { name: 'Rotate wide.png' })
    await dialog.getByRole('img', { name: 'wide.png' }).hover()
    await rotate.click()
    await expect(rotate).toHaveAttribute('title', 'Rotation: 90°')

    // The rendered preview shows one page per image. The old PDF stays up while
    // the rotated one builds, so wait for page 1 to turn on its side.
    await expect(dialog.getByRole('img', { name: 'Page 1' })).toBeVisible({ timeout: 15000 })
    await expect(dialog.getByRole('img', { name: 'Page 2' })).toBeVisible()
    await expect.poll(() => isLandscape(page, 'Page 1'), { timeout: 15000 }).toBe(true)
    expect(await isLandscape(page, 'Page 2')).toBe(false)

    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    await expect(downloadButton).toBeEnabled()
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    expect(download.suggestedFilename()).toMatch(/^csr-dev-tools_images_\d+\.pdf$/)
    expect(await pdfPages(await download.path())).toEqual([
      { images: 1, rotate: 90 },
      { images: 1, rotate: 0 },
    ])
  })

  test('unchecking "1 image per page" lays both images out on a single page', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [
      { name: 'a.png', buffer: await makePng(page, 120, 80, '#f59e0b') },
      { name: 'b.png', buffer: await makePng(page, 60, 60, '#8b5cf6') },
    ])
    await expect(dialog.getByRole('img', { name: 'Page 1' })).toBeVisible({ timeout: 15000 })

    await dialog.getByRole('checkbox', { name: '1 image per page' }).click()
    // Grid mode: two images share one page, so the second preview page goes away.
    await expect(dialog.getByRole('img', { name: 'Page 2' })).toHaveCount(0, { timeout: 15000 })
    // ...and the grid page itself still renders.
    await expect(dialog.getByRole('img', { name: 'Page 1' })).toBeVisible()

    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    // One page painting both images, not one that dropped b.png.
    expect(await pdfPages(await download.path())).toEqual([{ images: 2, rotate: 0 }])
  })

  test('skips a non-image file with a notice and still converts the image', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [
      { name: 'photo.png', buffer: await makePng(page, 80, 80, '#16a34a') },
      { name: 'notes.txt', buffer: Buffer.from('not an image'), mimeType: 'text/plain' },
    ])

    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveText(
      'Skipped 1 unsupported file: notes.txt',
    )
    await expect(dialog.getByRole('img', { name: 'photo.png' })).toBeVisible()
    await expect(dialog.getByRole('img', { name: 'notes.txt' })).toHaveCount(0)

    const downloadButton = dialog.getByRole('button', { name: 'Download' })
    await expect(downloadButton).toBeEnabled({ timeout: 15000 })
    const [download] = await Promise.all([page.waitForEvent('download'), downloadButton.click()])
    expect(await pdfPages(await download.path())).toEqual([{ images: 1, rotate: 0 }])
  })

  test('a corrupt PNG fails in the status slot and hides the output', async ({ page }) => {
    const dialog = toolSurface(page)
    // A PDF first, so the error has a stale preview and Download to hide.
    await pickFiles(page, [{ name: 'photo.png', buffer: await makePng(page, 80, 80, '#16a34a') }])
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled({ timeout: 15000 })
    await expect(dialog.getByText('PDF preview')).toBeVisible()

    await pickFiles(page, [{ name: 'broken.png', buffer: Buffer.from('not really a png') }])
    await expect(dialog.getByRole('img', { name: 'broken.png' })).toBeVisible()

    // The decoder rejects with a non-Error, so the shell's fallback message shows.
    await expect(dialog.locator('[data-slot="tool-status"] [role="alert"]')).toHaveText('Failed to generate PDF', {
      timeout: 15000,
    })
    await expect(dialog.getByRole('button', { name: 'Download' })).toHaveCount(0)
    await expect(dialog.getByText('PDF preview')).toHaveCount(0)
  })

  test('removing the last image returns to the upload area', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [{ name: 'photo.png', buffer: await makePng(page, 80, 80, '#16a34a') }])
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled({ timeout: 15000 })

    await dialog.getByRole('img', { name: 'photo.png' }).hover()
    await dialog.getByRole('button', { name: 'Remove photo.png' }).click()

    await expect(dialog.getByRole('img', { name: 'photo.png' })).toHaveCount(0)
    await expect(dialog.getByRole('button', { name: 'Download' })).toHaveCount(0)
    await expect(dialog.getByRole('button', { name: 'Select PNG or JPEG images' })).toBeVisible()
  })
})
