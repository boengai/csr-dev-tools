import { readFile } from 'node:fs/promises'

import { expect, type Locator, type Page, test } from '@playwright/test'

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

/**
 * A JPEG drawn in the page: grey, a red square at the stored top-left and a blue
 * one at the stored top-right, so every EXIF orientation puts them somewhere
 * different.
 */
const makeMarkedJpeg = async (page: Page, width: number, height: number) => {
  const base64 = await page.evaluate(
    ([w, h]) => {
      const canvas = document.createElement('canvas')
      canvas.width = w as number
      canvas.height = h as number
      const ctx = canvas.getContext('2d')
      if (!ctx) throw new Error('no 2d context')
      ctx.fillStyle = '#808080'
      ctx.fillRect(0, 0, canvas.width, canvas.height)
      const mark = Math.round(Math.min(canvas.width, canvas.height) / 3)
      ctx.fillStyle = '#ff0000'
      ctx.fillRect(0, 0, mark, mark)
      ctx.fillStyle = '#0000ff'
      ctx.fillRect(canvas.width - mark, 0, mark, mark)
      return canvas.toDataURL('image/jpeg', 0.95).split(',')[1] ?? ''
    },
    [width, height] as const,
  )
  return Buffer.from(base64, 'base64')
}

/** `jpeg` with an Exif APP1 segment (orientation only) right after its SOI. */
const withExifOrientation = (jpeg: Buffer, orientation: number) => {
  const tiff = Buffer.from([
    0x4d,
    0x4d,
    0x00,
    0x2a,
    0x00,
    0x00,
    0x00,
    0x08,
    0x00,
    0x01,
    0x01,
    0x12,
    0x00,
    0x03,
    0x00,
    0x00,
    0x00,
    0x01,
    0x00,
    orientation,
    0x00,
    0x00,
    0x00,
    0x00,
    0x00,
    0x00,
  ])
  const payload = Buffer.concat([Buffer.from('Exif\0\0', 'latin1'), tiff])
  const segment = Buffer.concat([
    Buffer.from([0xff, 0xe1, (payload.length + 2) >> 8, (payload.length + 2) & 255]),
    payload,
  ])
  return Buffer.concat([jpeg.subarray(0, 2), segment, jpeg.subarray(2)])
}

type Corner = 'tl' | 'tr' | 'bl' | 'br'

type Crop = { x0: number; x1: number; y0: number; y1: number }

/**
 * Where the red and blue marks sit in a rendered image: the quadrant of each
 * mark's centre within the picture's own bounding box (the pixels that are not
 * page white), plus that box. `object-cover` thumbnails of a square picture
 * have no white, so the whole image is the box there. `crop`, in A4 points from
 * the page's top-left, reads one grid cell on its own.
 */
const readMarks = (locator: Locator, crop?: Crop) =>
  locator.evaluate(async (img: HTMLImageElement, area: Crop | undefined) => {
    // Visible is not loaded yet, and a new preview swaps the source: decode again then.
    await img.decode().catch(() => img.decode())
    const scale = img.naturalWidth / 595
    const canvas = document.createElement('canvas')
    canvas.width = img.naturalWidth
    canvas.height = img.naturalHeight
    const ctx = canvas.getContext('2d', { willReadFrequently: true })
    if (!ctx) throw new Error('no 2d context')
    ctx.drawImage(img, 0, 0)
    const left = area ? Math.round(area.x0 * scale) : 0
    const top = area ? Math.round(area.y0 * scale) : 0
    const w = area ? Math.round((area.x1 - area.x0) * scale) : canvas.width
    const h = area ? Math.round((area.y1 - area.y0) * scale) : canvas.height
    const { data } = ctx.getImageData(left, top, w, h)
    let minX = w
    let minY = h
    let maxX = -1
    let maxY = -1
    const red = { n: 0, x: 0, y: 0 }
    const blue = { n: 0, x: 0, y: 0 }
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        const i = (y * w + x) * 4
        const [r, g, b] = [data[i] as number, data[i + 1] as number, data[i + 2] as number]
        if (r + g + b < 690) {
          minX = Math.min(minX, x)
          maxX = Math.max(maxX, x)
          minY = Math.min(minY, y)
          maxY = Math.max(maxY, y)
        }
        if (r > 170 && g < 90 && b < 90) {
          red.n++
          red.x += x
          red.y += y
        }
        if (b > 170 && r < 90 && g < 90) {
          blue.n++
          blue.x += x
          blue.y += y
        }
      }
    }
    const corner = (m: { n: number; x: number; y: number }) =>
      m.n === 0 ? 'none' : `${m.y / m.n < (minY + maxY) / 2 ? 't' : 'b'}${m.x / m.n < (minX + maxX) / 2 ? 'l' : 'r'}`
    return {
      blue: corner(blue),
      // The box's centre and size in A4 points, from the cropped area's own top-left.
      box: {
        cx: (left + (minX + maxX) / 2) / scale,
        cy: (top + (minY + maxY) / 2) / scale,
        height: (maxY - minY + 1) / scale,
        width: (maxX - minX + 1) / scale,
      },
      red: corner(red),
    }
  }, crop)

/** Where the stored top-left (red) and top-right (blue) marks appear, per EXIF orientation. */
const MARKS_BY_ORIENTATION: Record<number, { blue: Corner; red: Corner }> = {
  1: { red: 'tl', blue: 'tr' },
  2: { red: 'tr', blue: 'tl' },
  3: { red: 'br', blue: 'bl' },
  4: { red: 'bl', blue: 'br' },
  5: { red: 'tl', blue: 'bl' },
  6: { red: 'tr', blue: 'br' },
  7: { red: 'br', blue: 'tr' },
  8: { red: 'bl', blue: 'tl' },
}

/** A PNG whose chunk structure is intact but whose IDAT data stops after its first third. */
const truncateIdat = (png: Buffer): Buffer => {
  const idat = png.indexOf('IDAT', 8, 'latin1')
  const length = png.readUInt32BE(idat - 4)
  const keep = Math.max(8, Math.floor(length / 3))
  const cut = Buffer.concat([
    png.subarray(0, idat - 4),
    Buffer.alloc(4),
    Buffer.from('IDAT', 'latin1'),
    png.subarray(idat + 4, idat + 4 + keep),
  ])
  cut.writeUInt32BE(keep, idat - 4)
  // chunk CRC (not checked by the readers), then the original IEND
  return Buffer.concat([cut, Buffer.alloc(4), png.subarray(png.length - 12)])
}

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

  test('a broken PNG is skipped with a notice and the other images still convert', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [{ name: 'photo.png', buffer: await makePng(page, 80, 80, '#16a34a') }])
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled({ timeout: 15000 })

    await pickFiles(page, [{ name: 'broken.png', buffer: Buffer.from('not really a png') }])
    await expect(dialog.getByRole('img', { name: 'broken.png' })).toBeVisible()

    // The PDF is rebuilt without it; the other image is kept and the error slot stays quiet.
    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveText(
      'Skipped 1 unsupported file: broken.png',
      { timeout: 15000 },
    )
    await expect(dialog.locator('[data-slot="tool-status"] [role="alert"]')).toHaveCount(0)
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    expect(await pdfPages(await download.path())).toEqual([{ images: 1, rotate: 0 }])
  })

  test('a truncated PNG does not freeze the page: it is skipped, with the others kept', async ({ page }) => {
    const dialog = toolSurface(page)
    const whole = await makePng(page, 300, 300, '#2563eb')
    await pickFiles(page, [
      { name: 'cut.png', buffer: whole.subarray(0, 200) },
      // A sound structure whose IDAT data stops early: the case that sends pdf-lib's own inflate round for ever.
      { name: 'half.png', buffer: truncateIdat(whole) },
      { name: 'good.png', buffer: whole },
    ])

    // This assertion only resolves if the page's main thread still answers.
    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveText(
      'Skipped 2 unsupported files: cut.png, half.png',
      { timeout: 15000 },
    )
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    expect(await pdfPages(await download.path())).toEqual([{ images: 1, rotate: 0 }])
  })

  test('when every file is broken there is no PDF, only the notice', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [{ name: 'cut.png', buffer: (await makePng(page, 300, 300, '#2563eb')).subarray(0, 200) }])
    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveText(
      'Skipped 1 unsupported file: cut.png',
      { timeout: 15000 },
    )
    await expect(dialog.getByRole('button', { name: 'Download' })).toHaveCount(0)
    await expect(dialog.getByText('PDF preview')).toHaveCount(0)
  })

  test('a JPEG with no usable image data is skipped, not turned into an empty page', async ({ page }) => {
    const dialog = toolSurface(page)
    const jpeg = await makeMarkedJpeg(page, 120, 60)
    const sos = jpeg.indexOf(Buffer.from([0xff, 0xda]))
    const scanHeaderEnd = sos + 2 + jpeg.readUInt16BE(sos + 2)
    // A good header with only the closing EOI behind it: the reader refuses it.
    const hollow = Buffer.concat([jpeg.subarray(0, scanHeaderEnd), Buffer.from([0xff, 0xd9])])
    // A good header with junk where the scan should be: only the browser's own decode says no.
    const junk = Buffer.concat([
      jpeg.subarray(0, scanHeaderEnd),
      Buffer.from(Array.from({ length: 200 }, (_, i) => (i * 97 + 13) & 255)),
      Buffer.from([0xff, 0xd9]),
    ])
    await pickFiles(page, [
      { name: 'hollow.jpg', buffer: hollow, mimeType: 'image/jpeg' },
      { name: 'junk.jpg', buffer: junk, mimeType: 'image/jpeg' },
      { name: 'fine.jpg', buffer: jpeg, mimeType: 'image/jpeg' },
    ])
    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveText(
      'Skipped 2 unsupported files: hollow.jpg, junk.jpg',
      { timeout: 15000 },
    )
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    expect(await pdfPages(await download.path())).toEqual([{ images: 1, rotate: 0 }])
  })

  test('a JPEG with 0xFF fill bytes before its markers converts', async ({ page }) => {
    const dialog = toolSurface(page)
    const jpeg = await makeMarkedJpeg(page, 120, 60)
    // SOI, then fill bytes ahead of the next marker, and ahead of the frame header.
    const sof = jpeg.indexOf(Buffer.from([0xff, 0xc0]))
    const filled = Buffer.concat([
      jpeg.subarray(0, 2),
      Buffer.from([0xff, 0xff]),
      jpeg.subarray(2, sof),
      Buffer.from([0xff, 0xff, 0xff]),
      jpeg.subarray(sof),
    ])
    await pickFiles(page, [{ name: 'fill.jpg', buffer: filled, mimeType: 'image/jpeg' }])
    await expect(dialog.getByRole('button', { name: 'Download' })).toBeEnabled({ timeout: 15000 })
    await expect(dialog.locator('[data-slot="tool-status"] [role="status"]')).toHaveCount(0)
    const [download] = await Promise.all([
      page.waitForEvent('download'),
      dialog.getByRole('button', { name: 'Download' }).click(),
    ])
    expect(await pdfPages(await download.path())).toEqual([{ images: 1, rotate: 0 }])
  })

  test('the rotate button shows on keyboard focus without a hover', async ({ page }) => {
    const dialog = toolSurface(page)
    await pickFiles(page, [{ name: 'photo.png', buffer: await makePng(page, 80, 80, '#16a34a') }])
    const rotate = dialog.getByRole('button', { name: 'Rotate photo.png' })
    await expect(rotate).toBeVisible()
    await page.mouse.move(0, 0)
    await expect(rotate).toHaveCSS('opacity', '0')

    // Tab from the card's own drag handle, which is the focusable element before it.
    await dialog.getByRole('img', { name: 'photo.png' }).locator('xpath=..').focus()
    await page.mouse.move(0, 0)
    await expect(rotate).toHaveCSS('opacity', '1')
    await rotate.focus()
    await expect(rotate).toBeFocused()
    await expect(rotate).toHaveCSS('opacity', '1')
  })

  test.describe('rendered pages (pdf.js preview)', () => {
    for (const orientation of [1, 2, 3, 4, 5, 6, 7, 8]) {
      test(`EXIF orientation ${orientation} looks the same on the page as on the thumbnail`, async ({ page }) => {
        const dialog = toolSurface(page)
        const jpeg = withExifOrientation(await makeMarkedJpeg(page, 96, 96), orientation)
        await pickFiles(page, [{ name: 'photo.jpg', buffer: jpeg, mimeType: 'image/jpeg' }])
        await expect(dialog.getByRole('img', { name: 'Page 1' })).toBeVisible({ timeout: 15000 })

        const thumbnail = await readMarks(dialog.getByRole('img', { name: 'photo.jpg' }))
        const preview = await readMarks(dialog.getByRole('img', { name: 'Page 1' }))
        // The browser draws the thumbnail with the orientation applied; the page must agree.
        expect({ blue: thumbnail.blue, red: thumbnail.red }).toEqual(MARKS_BY_ORIENTATION[orientation])
        expect({ blue: preview.blue, red: preview.red }).toEqual(MARKS_BY_ORIENTATION[orientation])
      })
    }

    // The first grid cell, and the second, in A4 points from the page's top-left.
    const CELL_W = (595 - 72 - 18) / 2
    const CELL_H = (842 - 72 - 18) / 2
    const CELLS: Array<Crop> = [
      { x0: 36, x1: 36 + CELL_W, y0: 36, y1: 36 + CELL_H },
      { x0: 36 + CELL_W + 18, x1: 595 - 36, y0: 36, y1: 36 + CELL_H },
    ]

    test('EXIF orientation applies in the 2 × 2 grid too, and combines with the card rotation', async ({ page }) => {
      const dialog = toolSurface(page)
      const preview = dialog.getByRole('img', { name: 'Page 1' })
      // Stored 120×60 with orientation 6: it shows 60×120, red top-right, blue bottom-right.
      const jpeg = withExifOrientation(await makeMarkedJpeg(page, 120, 60), 6)
      await pickFiles(page, [{ name: 'photo.jpg', buffer: jpeg, mimeType: 'image/jpeg' }])
      await dialog.getByRole('checkbox', { name: '1 image per page' }).click()
      await expect(preview).toBeVisible({ timeout: 15000 })
      await expect.poll(async () => (await readMarks(preview, CELLS[0])).red, { timeout: 15000 }).toBe('tr')
      const upright = await readMarks(preview, CELLS[0])
      expect(upright.blue).toBe('br')
      expect(upright.box.height).toBeGreaterThan(upright.box.width)

      // The card's own turn comes on top of the EXIF turn: 90° + 90° is a half turn of the stored image, red bottom-right.
      await dialog.getByRole('img', { name: 'photo.jpg' }).hover()
      await dialog.getByRole('button', { name: 'Rotate photo.jpg' }).click()
      await expect.poll(async () => (await readMarks(preview, CELLS[0])).red, { timeout: 15000 }).toBe('br')
      expect((await readMarks(preview, CELLS[0])).blue).toBe('bl')
    })

    test('the grid turns a rotated image, contained in its cell and centred', async ({ page }) => {
      const dialog = toolSurface(page)
      const preview = dialog.getByRole('img', { name: 'Page 1' })
      await pickFiles(page, [
        { name: 'wide.jpg', buffer: await makeMarkedJpeg(page, 120, 60), mimeType: 'image/jpeg' },
        { name: 'other.jpg', buffer: await makeMarkedJpeg(page, 120, 60), mimeType: 'image/jpeg' },
      ])
      await dialog.getByRole('checkbox', { name: '1 image per page' }).click()
      await dialog.getByRole('img', { name: 'wide.jpg' }).hover()
      await dialog.getByRole('button', { name: 'Rotate wide.jpg' }).click()
      await expect(dialog.getByRole('button', { name: 'Rotate wide.jpg' })).toHaveAttribute('title', 'Rotation: 90°')

      // Stored red top-left / blue top-right, turned 90° clockwise: red top-right, blue bottom-right.
      await expect.poll(async () => (await readMarks(preview, CELLS[0])).red, { timeout: 15000 }).toBe('tr')
      const turned = await readMarks(preview, CELLS[0])
      expect(turned.blue).toBe('br')
      // Taller than wide, inside its cell, and centred on it.
      expect(turned.box.height).toBeGreaterThan(turned.box.width)
      expect(turned.box.width).toBeLessThanOrEqual(CELL_W)
      expect(turned.box.height).toBeLessThanOrEqual(CELL_H + 1)
      expect(Math.abs(turned.box.cx - (36 + CELL_W / 2))).toBeLessThan(2)
      expect(Math.abs(turned.box.cy - (36 + CELL_H / 2))).toBeLessThan(2)

      // The second image is unturned: wider than tall, red top-left, centred in its cell.
      const upright = await readMarks(preview, CELLS[1])
      expect({ blue: upright.blue, red: upright.red }).toEqual({ blue: 'tr', red: 'tl' })
      expect(upright.box.width).toBeGreaterThan(upright.box.height)
      expect(Math.abs(upright.box.cx - (36 + CELL_W + 18 + CELL_W / 2))).toBeLessThan(2)
      expect(Math.abs(upright.box.cy - (36 + CELL_H / 2))).toBeLessThan(2)
    })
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
