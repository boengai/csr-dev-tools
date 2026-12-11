import type { PDFImage } from 'pdf-lib'

export type ImageToPdfInput = {
  file: File
  rotation?: 0 | 90 | 180 | 270
}

export type ImageToPdfResult = {
  pdf: Uint8Array
  pageCount: number
  skipped: Array<string>
}

export type ImageToPdfLayout = 'one-per-page' | 'grid-2x2'

export type ImageToPdfOptions = {
  layout?: ImageToPdfLayout // default: 'one-per-page'
}

/** EXIF orientation: 1 is upright; 2–4 are mirrored/turned; 5–8 swap width and height. */
export type ExifOrientation = 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8

/**
 * A structurally sound PNG, read in one linear pass. `rawLength` is the byte
 * count the IDAT stream must inflate to (filter bytes included).
 */
export type PngInfo = {
  /** The file with only the chunks that decide its pixels: what is safe to hand to pdf-lib. */
  bytes: Uint8Array
  colorType: number
  height: number
  /** The IDAT payloads, in file order (views into the file's bytes). */
  idat: Array<Uint8Array>
  /** The iCCP chunk's compressed profile, when the file has one. */
  iccProfile: Uint8Array | null
  rawLength: number
  width: number
}

/** A JPEG whose header was read; `bytes` has its header fill bytes dropped. */
export type JpegInfo = {
  bytes: Uint8Array
  components: number
  height: number
  /** The embedded ICC profile (APP2 chunks joined), when complete. */
  iccProfile: Uint8Array | null
  orientation: ExifOrientation
  width: number
}

/** A PDF `cm` operand list: `x' = a·x + c·y + e`, `y' = b·x + d·y + f`. */
export type PdfMatrix = readonly [number, number, number, number, number, number]

/** A rectangle in PDF page coordinates (origin bottom-left, y up). */
export type PdfBox = { height: number; width: number; x: number; y: number }

export type ImageToPdfRotation = 0 | 90 | 180 | 270

/** An image embedded in the PDF, with the turns still to apply when it is placed on a page. */
export type EmbeddedImage = { image: PDFImage; orientation: ExifOrientation; rotation: ImageToPdfRotation }
