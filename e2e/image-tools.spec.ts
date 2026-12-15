import { writeFile } from 'node:fs/promises'

import { expect, type Locator, type Page, test, type TestInfo } from '@playwright/test'

import { codeInputIn, copyButton, toast, toolSurface } from './helpers/selectors'

// File Processor tools (FileProcessorShell): the route opens the dialog on its
// upload area, which holds the picker. The tile itself is a plain button.
const fileProcessorTools = [
  { name: 'Background Remover', route: '/tools/background-remover', upload: 'Select image to remove background' },
  { name: 'Favicon Generator', route: '/tools/favicon-generator', upload: 'Select image to generate favicons' },
  { name: 'Image Compressor', route: '/tools/image-compressor', upload: 'Select JPEG or WebP image' },
  { name: 'Image Converter', route: '/tools/image-converter', upload: 'Select images from your device' },
  { name: 'Image Cropper', route: '/tools/image-cropper', upload: 'Select image to crop' },
  { name: 'Image Resizer', route: '/tools/image-resizer', upload: 'Select images from your device' },
  { name: 'Image to Base64', route: '/tools/image-to-base64', upload: 'Select image to encode' },
  {
    name: 'Splash Screen Generator',
    route: '/tools/splash-screen-generator',
    upload: 'Select image to generate splash screens',
  },
]

for (const tool of fileProcessorTools) {
  test.describe(tool.name, () => {
    test('opens on the upload area', async ({ page }) => {
      await page.goto(tool.route)
      const dialog = toolSurface(page)
      await expect(dialog).toBeVisible({ timeout: 5000 })
      const area = dialog.getByRole('region', { name: 'Upload area' })
      await expect(area).toBeVisible()
      await expect(area.getByRole('button', { name: tool.upload })).toBeVisible()
    })
  })
}

// Dialog auto-opens on these routes
const autoOpenDialogTools = [{ name: 'Image Color Picker', route: '/tools/image-color-picker' }]

for (const tool of autoOpenDialogTools) {
  test.describe(tool.name, () => {
    test('opens dialog on route', async ({ page }) => {
      await page.goto(tool.route)
      await expect(toolSurface(page)).toBeVisible({ timeout: 5000 })
    })
  })
}

// Half red and half blue, 100 by 50: a click on either half has one answer on
// any scale the image is shown at.
const TWO_COLOURS = `<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50">
  <rect width="50" height="50" fill="#ff0000"/>
  <rect x="50" width="50" height="50" fill="#0000ff"/>
</svg>`

test.describe('Image Color Picker', () => {
  test('puts the colour under each click in the palette, newest first, and clears it', async ({ page }) => {
    await page.goto('/tools/image-color-picker')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })
    await expect(dialog.getByText('Palette (0/10)')).toBeVisible()
    await expect(dialog.getByText('Click on the image to pick colors')).toBeVisible()

    await dialog
      .locator('input[type="file"]')
      .setInputFiles({ buffer: Buffer.from(TWO_COLOURS), mimeType: 'image/svg+xml', name: 'two-colours.svg' })
    // `main` draws the image on a canvas, and this one shows it as an image.
    const image = dialog.locator('canvas, img[alt="Image to pick colors from"]')
    await expect(image).toBeVisible({ timeout: 5000 })
    const box = await image.boundingBox()
    if (!box) throw new Error('the image has no box')
    const at = (fraction: number) => ({ x: box.width * fraction, y: box.height / 2 })

    // The colour under the pointer is shown. `main` draws the canvas a moment after it shows it,
    // so the pointer keeps moving until the drawing is read.
    await expect(async () => {
      await image.hover({ position: at(0.2) })
      await image.hover({ position: at(0.3) })
      await expect(dialog.getByText('#ff0000')).toBeVisible({ timeout: 500 })
    }).toPass({ timeout: 5000 })
    // And it follows the pointer to the other half: a preview stuck on red would not show blue.
    await image.hover({ position: at(0.7) })
    await image.hover({ position: at(0.8) })
    await expect(dialog.getByText('#0000ff')).toBeVisible()

    await image.click({ position: at(0.25) })
    await image.click({ position: at(0.75) })
    await expect(dialog.getByText('Palette (2/10)')).toBeVisible()
    await expect(dialog.getByText(/^rgb\(/)).toHaveText(['rgb(0, 0, 255)', 'rgb(255, 0, 0)'])
    await expect(dialog.getByText(/^hsl\(/)).toHaveText(['hsl(240 100% 50%)', 'hsl(0 100% 50%)'])
    // The HEX of each row is what its button copies (the text of a row can repeat the preview's).
    const copyHex = dialog.getByRole('button', { name: 'Copy HEX to clipboard' })
    await expect(copyHex).toHaveCount(2)
    for (const [index, hex] of ['#0000ff', '#ff0000'].entries()) {
      await copyHex.nth(index).click()
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(hex)
    }

    await dialog.getByRole('button', { name: 'Clear Palette' }).click()
    await expect(dialog.getByText('Palette (0/10)')).toBeVisible()
    await expect(dialog.getByText('Click on the image to pick colors')).toBeVisible()
  })
})

test.describe('Base64 to Image', () => {
  test('shows the decoded image with its size as a notice', async ({ page }) => {
    await page.goto('/tools/base64-to-image')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })

    // 1×1 transparent PNG.
    await dialog
      .locator('textarea')
      .first()
      .fill('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=')
    await expect(dialog.locator('[data-slot="tool-output"] img')).toBeVisible({ timeout: 5000 })
    await expect(dialog.locator('[data-slot="tool-status"]').getByRole('status')).toContainText('1×1 PNG')
  })

  test('shows bad Base64 in the status slot', async ({ page }) => {
    await page.goto('/tools/base64-to-image')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })

    await dialog.locator('textarea').first().fill('!!!not-base64!!!')
    await expect(dialog.locator('[data-slot="tool-status"]').getByRole('alert')).toHaveText(
      'Invalid Base64 image data',
      { timeout: 5000 },
    )
  })
})

test.describe('QR Code Generator', () => {
  test('generates QR code from text, with Copy SVG and Download in the label', async ({ page }) => {
    await page.goto('/tools/qr-code-generator')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })

    await dialog.locator('input[name="dialog-source"]').fill('https://example.com')

    const output = dialog.locator('[data-slot="tool-output"]')
    await expect(output.getByRole('img', { name: 'QR Code' })).toBeVisible({ timeout: 3000 })
    await expect(output.getByRole('button', { name: 'Copy SVG to clipboard' })).toBeEnabled()

    const [download] = await Promise.all([
      page.waitForEvent('download'),
      output.getByRole('button', { name: 'Download QR Code' }).click(),
    ])
    expect(download.suggestedFilename()).toBe('qr-code.png')
  })
})

test.describe('SVG Viewer', () => {
  test('previews pasted SVG and optimizes it', async ({ page }) => {
    await page.goto('/tools/svg-viewer')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })
    await expect(dialog.locator('.cm-editor').first()).toBeVisible()

    await codeInputIn.fill(
      page,
      dialog,
      '<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10">\n  <!-- a comment -->\n  <rect width="10" height="10"/>\n</svg>',
    )
    const output = dialog.locator('[data-slot="tool-output"]')
    // Not `rect` alone: the label's icons are SVG too.
    await expect(output.locator('rect[width="10"]')).toHaveCount(1, { timeout: 5000 })

    await dialog.getByRole('button', { name: 'Optimize' }).click()
    await expect(dialog.getByText(/^Optimized:/)).toBeVisible()
  })

  test('shows non-SVG input in the status slot', async ({ page }) => {
    await page.goto('/tools/svg-viewer')
    const dialog = toolSurface(page)
    await expect(dialog).toBeVisible({ timeout: 5000 })

    await codeInputIn.fill(page, dialog, '<div>not svg</div>')
    await expect(dialog.locator('[data-slot="tool-status"]').getByRole('alert')).toContainText('No <svg> element', {
      timeout: 5000,
    })
  })
})

// A 3 by 2 red PNG of 73 bytes and a 2 by 3 blue one of 72: unequal sides, so
// that a swapped width and height shows.
const RED_PNG = {
  base64: 'iVBORw0KGgoAAAANSUhEUgAAAAMAAAACCAIAAAASFvFNAAAAEElEQVR4nGP4z8AAQQxwFgBB0gX7h/C5SAAAAABJRU5ErkJggg==',
  height: 2,
  name: 'red.png',
  size: '73 B',
  width: 3,
}
const BLUE_PNG = {
  base64: 'iVBORw0KGgoAAAANSUhEUgAAAAIAAAADCAIAAAA2iEnWAAAAD0lEQVR4nGNgYPgPRsgUADjcBftBwbf8AAAAAElFTkSuQmCC',
  height: 3,
  name: 'blue.png',
  size: '72 B',
  width: 2,
}
const REJECTED = 'Please select an image file'
const TEXT_FILE = { base64: Buffer.from('not an image').toString('base64'), mimeType: 'text/plain', name: 'notes.txt' }

const dataUri = (png: typeof RED_PNG) => `data:image/png;base64,${png.base64}`

/** What the three blocks hold for a PNG, in the order they are listed. */
const blocksOf = (png: typeof RED_PNG) => [
  dataUri(png),
  png.base64,
  `<img src="${dataUri(png)}" alt="${png.name}" width="${png.width}" height="${png.height}" />`,
]

/**
 * A file on disk. Picked by its path, the browser fires no `change` for the
 * file the input already holds, which a file picked from memory would not show.
 */
const onDisk = async (testInfo: TestInfo, png: typeof RED_PNG) => {
  const path = testInfo.outputPath(png.name)
  await writeFile(path, Buffer.from(png.base64, 'base64'))
  return path
}

/** Picks through the picker the button opens, as a user does. */
const pick = async (page: Page, button: Locator, file: Parameters<Locator['setInputFiles']>[0]) => {
  const chooser = page.waitForEvent('filechooser')
  await button.click()
  await (await chooser).setFiles(file)
}

const drop = async (page: Page, target: Locator, file: { base64: string; mimeType: string; name: string }) => {
  const dataTransfer = await page.evaluateHandle(({ base64, mimeType, name }) => {
    const transfer = new DataTransfer()
    const bytes = Uint8Array.from(atob(base64), (char) => char.charCodeAt(0))
    transfer.items.add(new File([bytes], name, { type: mimeType }))
    return transfer
  }, file)
  for (const type of ['dragenter', 'dragover', 'drop']) await target.dispatchEvent(type, { dataTransfer })
}

const openImageToBase64 = async (page: Page) => {
  await page.goto('/tools/image-to-base64')
  const dialog = toolSurface(page)
  await expect(dialog).toBeVisible({ timeout: 5000 })
  const area = dialog.getByRole('region', { name: 'Upload area' })
  await expect(area).toBeVisible()
  return { area, dialog, upload: area.getByRole('button', { name: 'Select image to encode' }) }
}

/** The source line, the drawn preview and the three blocks, all of the one PNG. */
const expectEncoded = async (dialog: Locator, png: typeof RED_PNG) => {
  await expect(dialog.getByText(`${png.name} — ${png.width}x${png.height} — ${png.size}`)).toBeVisible({
    timeout: 5000,
  })
  const preview = dialog.getByRole('img', { name: png.name })
  await expect(preview).toBeVisible()
  await expect.poll(() => preview.evaluate((img: HTMLImageElement) => img.naturalWidth)).toBe(png.width)
  await expect(dialog.locator('[data-slot="tool-output"] pre[data-has-value]')).toHaveText(blocksOf(png))
  await expect(dialog.getByRole('region', { name: 'Upload area' })).toHaveCount(0)
}

/** The toast, and the upload area as it was: no source and no output. */
const expectRejected = async (page: Page, dialog: Locator) => {
  await expect(toast.message(page, REJECTED)).toBeVisible({ timeout: 5000 })
  await expect(dialog.getByRole('button', { name: 'Select image to encode' })).toBeEnabled()
  await expect(dialog.locator('[data-slot="tool-input"], [data-slot="tool-output"]')).toHaveCount(0)
}

test.describe('Image to Base64', () => {
  test('encodes a picked PNG into three blocks, with no Download', async ({ page }) => {
    const { dialog, upload } = await openImageToBase64(page)
    await pick(page, upload, { buffer: Buffer.from(RED_PNG.base64, 'base64'), mimeType: 'image/png', name: 'red.png' })

    await expectEncoded(dialog, RED_PNG)
    for (const label of ['Data URI', 'Base64', 'HTML tag'])
      await expect(dialog.getByText(label, { exact: true })).toBeVisible()
    await expect(dialog.getByText(`· ${RED_PNG.base64.length} chars`)).toBeVisible()
    await expect(dialog.getByRole('button', { name: /Download/ })).toHaveCount(0)
    await expect(dialog.getByRole('link', { name: /Download/ })).toHaveCount(0)
  })

  test('copies each block', async ({ page }) => {
    const { dialog, upload } = await openImageToBase64(page)
    await pick(page, upload, { buffer: Buffer.from(RED_PNG.base64, 'base64'), mimeType: 'image/png', name: 'red.png' })
    await expectEncoded(dialog, RED_PNG)

    const values = blocksOf(RED_PNG)
    for (const [index, label] of ['Data URI', 'Base64', 'HTML tag'].entries()) {
      await copyButton.byLabel(page, label).click()
      await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe(values[index])
    }
    await expect(toast.copied(page).first()).toBeVisible()
  })

  test('swaps the image with "Choose another image", and reads the same file again', async ({ page }, testInfo) => {
    const red = await onDisk(testInfo, RED_PNG)
    const blue = await onDisk(testInfo, BLUE_PNG)
    const { dialog, upload } = await openImageToBase64(page)
    await pick(page, upload, red)
    await expectEncoded(dialog, RED_PNG)

    const another = dialog.getByRole('button', { name: 'Choose another image' })
    await pick(page, another, blue)
    await expectEncoded(dialog, BLUE_PNG)

    // A file read again gets a new preview URL; a pick the input swallows leaves the old one.
    const preview = dialog.getByRole('img', { name: BLUE_PNG.name })
    const first = await preview.getAttribute('src')
    await pick(page, another, blue)
    await expect(preview).not.toHaveAttribute('src', first ?? '')
    await expectEncoded(dialog, BLUE_PNG)
  })

  test('encodes a PNG dropped on the upload area', async ({ page }) => {
    const { area, dialog } = await openImageToBase64(page)
    await drop(page, area, { base64: RED_PNG.base64, mimeType: 'image/png', name: RED_PNG.name })
    await expectEncoded(dialog, RED_PNG)
  })

  test('refuses a text file dropped on the upload area', async ({ page }) => {
    const { area, dialog } = await openImageToBase64(page)
    await drop(page, area, TEXT_FILE)
    await expectRejected(page, dialog)
  })

  test('refuses a picked text file', async ({ page }) => {
    const { dialog, upload } = await openImageToBase64(page)
    await pick(page, upload, {
      buffer: Buffer.from(TEXT_FILE.base64, 'base64'),
      mimeType: TEXT_FILE.mimeType,
      name: TEXT_FILE.name,
    })
    await expectRejected(page, dialog)
  })

  test('refuses a .png that is not an image', async ({ page }) => {
    const { dialog, upload } = await openImageToBase64(page)
    await pick(page, upload, {
      buffer: Buffer.from(TEXT_FILE.base64, 'base64'),
      mimeType: 'image/png',
      name: 'broken.png',
    })
    await expectRejected(page, dialog)
  })
})
