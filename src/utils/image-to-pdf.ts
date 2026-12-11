import {
  concatTransformationMatrix,
  degrees,
  drawObject,
  PDFDocument,
  type PDFImage,
  PDFName,
  type PDFPage,
  type PDFRef,
  PDFStream,
  popGraphicsState,
  pushGraphicsState,
} from 'pdf-lib'

import type {
  EmbeddedImage,
  ExifOrientation,
  ImageToPdfInput,
  ImageToPdfOptions,
  ImageToPdfResult,
  PdfBox,
  PdfMatrix,
} from '@/types'

import { isUsableIccProfile, pngDataInflates, readJpeg, readPng, readPngProfile } from './image-to-pdf-parse'
import { placeImage } from './image-to-pdf-place'

const EMPTY_RESULT: ImageToPdfResult = {
  pdf: new Uint8Array(0),
  pageCount: 0,
  skipped: [],
}

// A4 portrait dimensions in PDF points (210mm × 297mm at 72pt/inch).
const A4_W = 595
const A4_H = 842
const MARGIN = 36

/**
 * Embed each PNG/JPEG file on an A4 page, contained within its box (preserving
 * aspect ratio) and centred. A JPEG's EXIF orientation is applied in both
 * layouts, so the page looks like the browser's thumbnail. The user's rotation
 * (0/90/180/270) turns the page itself in one-per-page mode (PDF page rotation
 * metadata) and turns the image inside its cell in the grid.
 *
 * A file that cannot be used — an unsupported type, a PNG that is truncated or
 * corrupt, a JPEG with no image data — is returned in `skipped` so the UI can
 * surface it; the other files still convert. When nothing is usable the PDF is
 * empty.
 */
export async function imagesToPdf(
  items: Array<ImageToPdfInput>,
  options: ImageToPdfOptions = {},
): Promise<ImageToPdfResult> {
  if (items.length === 0) return EMPTY_RESULT
  const pdf = await PDFDocument.create()
  const { embedded, skipped } = await embedAll(pdf, items)
  if (embedded.length === 0) return { pdf: new Uint8Array(0), pageCount: 0, skipped }

  if ((options.layout ?? 'one-per-page') === 'one-per-page') addOnePerPage(pdf, embedded)
  else addGrid2x2(pdf, embedded)
  return { pdf: await pdf.save(), pageCount: pdf.getPageCount(), skipped }
}

// ─── Embedding ────────────────────────────────────────────────────────────────

const MAX_PROFILE_KEYS = 64

/**
 * Embed every usable file, one at a time (so only one file's bytes and decode
 * are alive at once), and name the ones that were not.
 */
async function embedAll(
  pdf: PDFDocument,
  items: Array<ImageToPdfInput>,
): Promise<{ embedded: Array<EmbeddedImage>; skipped: Array<string> }> {
  const embedded: Array<EmbeddedImage> = []
  const skipped: Array<string> = []
  const profiles = new Map<string, Array<{ bytes: Uint8Array; ref: PDFRef }>>()

  for (const item of items) {
    const lower = item.file.name.toLowerCase()
    const isPng = lower.endsWith('.png')
    if (!isPng && !lower.endsWith('.jpg') && !lower.endsWith('.jpeg')) {
      skipped.push(item.file.name)
      continue
    }
    const bytes = new Uint8Array(await item.file.arrayBuffer())
    const prepared = isPng ? await embedPng(pdf, bytes, profiles) : await embedJpeg(pdf, bytes, profiles)
    if (prepared === null) skipped.push(item.file.name)
    else embedded.push({ ...prepared, rotation: item.rotation ?? 0 })
  }
  return { embedded, skipped }
}

async function embedPng(
  pdf: PDFDocument,
  bytes: Uint8Array,
  profiles: Map<string, Array<{ bytes: Uint8Array; ref: PDFRef }>>,
): Promise<{ image: PDFImage; orientation: ExifOrientation } | null> {
  // Nothing reaches pdf-lib's decoder (it spins on a truncated or corrupt
  // stream) until the file has been read and its IDAT data inflated cleanly.
  const info = readPng(bytes)
  if (info === null || !(await pngDataInflates(info))) return null
  try {
    const image = await pdf.embedPng(info.bytes)
    const profile = await readPngProfile(info)
    if (profile) await tagColorSpace(pdf, image, profile, 3, profiles)
    return { image, orientation: 1 }
  } catch {
    return null
  }
}

async function embedJpeg(
  pdf: PDFDocument,
  bytes: Uint8Array,
  profiles: Map<string, Array<{ bytes: Uint8Array; ref: PDFRef }>>,
): Promise<{ image: PDFImage; orientation: ExifOrientation } | null> {
  const info = readJpeg(bytes)
  if (info === null || !(await browserDecodes(info.bytes))) return null
  try {
    const image = await pdf.embedJpg(info.bytes)
    if (info.iccProfile && isUsableIccProfile(info.iccProfile, info.components)) {
      await tagColorSpace(pdf, image, info.iccProfile, info.components, profiles)
    }
    return { image, orientation: info.orientation }
  } catch {
    return null
  }
}

/**
 * Whether the browser can decode the JPEG's image data. The header can be
 * perfect with nothing behind it, which would give an empty page. Without
 * `createImageBitmap` (node, tests) this cannot be asked and the file passes.
 * The bitmap is decoded small and closed at once, so its memory is released.
 */
async function browserDecodes(jpeg: Uint8Array): Promise<boolean> {
  if (typeof createImageBitmap !== 'function') return true
  try {
    const bitmap = await createImageBitmap(new Blob([jpeg as BlobPart], { type: 'image/jpeg' }), {
      resizeHeight: 16,
      resizeQuality: 'low',
      resizeWidth: 16,
    })
    bitmap.close()
    return true
  } catch {
    return false
  }
}

const fingerprint = (bytes: Uint8Array): string => {
  let hash = 0x811c9dc5
  for (const b of bytes) hash = Math.imul(hash ^ b, 0x01000193)
  return `${bytes.length}:${hash >>> 0}`
}

/**
 * Carry an ICC profile into the PDF: the image's colour space becomes
 * `[/ICCBased <profile stream>]` instead of bare DeviceRGB/DeviceGray, so a
 * viewer converts a wide-gamut image instead of showing its numbers as sRGB.
 * The pixels are not touched. Images that share a profile share one stream.
 */
async function tagColorSpace(
  pdf: PDFDocument,
  image: PDFImage,
  profile: Uint8Array,
  components: number,
  profiles: Map<string, Array<{ bytes: Uint8Array; ref: PDFRef }>>,
): Promise<void> {
  await image.embed()
  const xObject = pdf.context.lookup(image.ref)
  if (!(xObject instanceof PDFStream)) return

  const key = `${components}:${fingerprint(profile)}`
  const known = profiles.get(key) ?? []
  let entry = known.find((candidate) => candidate.bytes.every((b, i) => b === profile[i]))
  if (!entry) {
    const ref = pdf.context.register(
      pdf.context.flateStream(profile, { Alternate: components === 3 ? 'DeviceRGB' : 'DeviceGray', N: components }),
    )
    entry = { bytes: profile, ref }
    if (profiles.size < MAX_PROFILE_KEYS) profiles.set(key, [...known, entry])
  }
  xObject.dict.set(PDFName.of('ColorSpace'), pdf.context.obj([PDFName.of('ICCBased'), entry.ref]))
}

// ─── Pages ────────────────────────────────────────────────────────────────────

/** Draw `image` through `matrix` (see `placeImage`), which pdf-lib's `drawImage` cannot do for a mirror. */
const drawPlaced = (page: PDFPage, image: PDFImage, matrix: PdfMatrix): void => {
  const name = page.node.newXObject('Image', image.ref)
  page.pushOperators(pushGraphicsState(), concatTransformationMatrix(...matrix), drawObject(name), popGraphicsState())
}

/** One image per A4 page, in the page's inner area (page minus margin). */
function addOnePerPage(pdf: PDFDocument, embedded: Array<EmbeddedImage>): void {
  const inner: PdfBox = { height: A4_H - 2 * MARGIN, width: A4_W - 2 * MARGIN, x: MARGIN, y: MARGIN }
  for (const { image, orientation, rotation } of embedded) {
    const page = pdf.addPage([A4_W, A4_H])
    drawPlaced(page, image, placeImage(image, orientation, 0, inner))
    // The user's turn is the page's own rotation; the EXIF turn is in the matrix.
    if (rotation) page.setRotation(degrees(rotation))
  }
}

/**
 * Up to 4 images per A4 portrait page in a 2×2 grid. Each image is turned by
 * its rotation about the middle of its cell, contained in the cell (by its
 * turned size) and centred.
 */
function addGrid2x2(pdf: PDFDocument, embedded: Array<EmbeddedImage>): void {
  const GAP = 18
  const COLS = 2
  const ROWS = 2
  const CELL_W = (A4_W - 2 * MARGIN - (COLS - 1) * GAP) / COLS
  const CELL_H = (A4_H - 2 * MARGIN - (ROWS - 1) * GAP) / ROWS
  const PER_PAGE = COLS * ROWS

  for (let pageStart = 0; pageStart < embedded.length; pageStart += PER_PAGE) {
    const page = pdf.addPage([A4_W, A4_H])
    for (const [idx, { image, orientation, rotation }] of embedded.slice(pageStart, pageStart + PER_PAGE).entries()) {
      const col = idx % COLS
      const row = Math.floor(idx / COLS)
      // PDF y-axis is bottom-up; row 0 is the top row
      const cell: PdfBox = {
        height: CELL_H,
        width: CELL_W,
        x: MARGIN + col * (CELL_W + GAP),
        y: A4_H - MARGIN - (row + 1) * CELL_H - row * GAP,
      }
      drawPlaced(page, image, placeImage(image, orientation, rotation, cell))
    }
  }
}
