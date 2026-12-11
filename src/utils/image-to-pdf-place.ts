import type { ExifOrientation, ImageToPdfRotation, PdfBox, PdfMatrix } from '@/types'

// The maps below are affine, in y-down pixel space (x' = a·x + c·y + e, y' = b·x + d·y + f),
// written as the same six numbers a PDF `cm` takes.
/** `outer` after `inner`. */
const compose = (outer: PdfMatrix, inner: PdfMatrix): PdfMatrix => [
  outer[0] * inner[0] + outer[2] * inner[1],
  outer[1] * inner[0] + outer[3] * inner[1],
  outer[0] * inner[2] + outer[2] * inner[3],
  outer[1] * inner[2] + outer[3] * inner[3],
  outer[0] * inner[4] + outer[2] * inner[5] + outer[4],
  outer[1] * inner[4] + outer[3] * inner[5] + outer[5],
]

/** Stored pixels (u, v) of a `w` × `h` image → upright pixels, for an EXIF orientation. */
const exifAffine = (orientation: ExifOrientation, w: number, h: number): PdfMatrix => {
  switch (orientation) {
    case 2:
      return [-1, 0, 0, 1, w, 0] // mirrored left-right
    case 3:
      return [-1, 0, 0, -1, w, h] // half turn
    case 4:
      return [1, 0, 0, -1, 0, h] // mirrored top-bottom
    case 5:
      return [0, 1, 1, 0, 0, 0] // transposed
    case 6:
      return [0, 1, -1, 0, h, 0] // quarter turn clockwise
    case 7:
      return [0, -1, -1, 0, h, w] // transversed
    case 8:
      return [0, -1, 1, 0, 0, w] // quarter turn counter-clockwise
    default:
      return [1, 0, 0, 1, 0, 0]
  }
}

/** Upright pixels of a `w` × `h` picture → pixels after a clockwise turn (as CSS `rotate` does it). */
const turnAffine = (rotation: ImageToPdfRotation, w: number, h: number): PdfMatrix => {
  switch (rotation) {
    case 90:
      return [0, 1, -1, 0, h, 0]
    case 180:
      return [-1, 0, 0, -1, w, h]
    case 270:
      return [0, -1, 1, 0, 0, w]
    default:
      return [1, 0, 0, 1, 0, 0]
  }
}

/**
 * The `cm` matrix that draws an image's unit square (PDF's image space, where
 * the stored top-left pixel is at (0, 1)) so the picture the viewer sees is the
 * stored image with its EXIF orientation applied, then turned clockwise by the
 * user's `rotation`, contained in `box` and centred in it.
 *
 * pdf-lib's `drawImage` can only turn about the image's corner and cannot
 * mirror, so the matrix is built here and written with raw operators.
 */
export const placeImage = (
  size: { height: number; width: number },
  orientation: ExifOrientation,
  rotation: ImageToPdfRotation,
  box: PdfBox,
): PdfMatrix => {
  const { width: w, height: h } = size
  // Size after the EXIF turn, then after the user's turn.
  const upright = orientation >= 5 ? { w: h, h: w } : { w, h }
  const shown = rotation === 90 || rotation === 270 ? { w: upright.h, h: upright.w } : upright

  const scale = Math.min(box.width / shown.w, box.height / shown.h)
  const left = box.x + (box.width - shown.w * scale) / 2
  const top = box.y + box.height - (box.height - shown.h * scale) / 2 // PDF y of the picture's top edge

  const unitToPixels: PdfMatrix = [w, 0, 0, -h, 0, h] // (X, Y) of the unit square → (u, v), y down
  const pixelsToPage: PdfMatrix = [scale, 0, 0, -scale, left, top] // y-down picture → PDF page
  return compose(
    pixelsToPage,
    compose(turnAffine(rotation, upright.w, upright.h), compose(exifAffine(orientation, w, h), unitToPixels)),
  )
}
