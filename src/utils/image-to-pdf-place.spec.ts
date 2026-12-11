import { describe, expect, it } from 'vitest'

import type { ExifOrientation, PdfBox, PdfMatrix } from '@/types'

import { placeImage } from './image-to-pdf-place'

const apply = (m: PdfMatrix, x: number, y: number): [number, number] => [
  m[0] * x + m[2] * y + m[4],
  m[1] * x + m[3] * y + m[5],
]

const near = (actual: [number, number], expected: [number, number]) => {
  expect(actual[0]).toBeCloseTo(expected[0], 6)
  expect(actual[1]).toBeCloseTo(expected[1], 6)
}

const BOX: PdfBox = { x: 100, y: 200, width: 400, height: 300 }

/**
 * Where the stored image's four corners (unit square: top-left is (0, 1)) land,
 * as the corner of the picture the viewer sees: 'tl' | 'tr' | 'bl' | 'br'.
 */
const corners = (m: PdfMatrix, box: PdfBox) => {
  const cx = box.x + box.width / 2
  const cy = box.y + box.height / 2
  const name = ([x, y]: [number, number]) => `${y > cy ? 't' : 'b'}${x > cx ? 'r' : 'l'}`
  return {
    topLeft: name(apply(m, 0, 1)),
    topRight: name(apply(m, 1, 1)),
    bottomLeft: name(apply(m, 0, 0)),
    bottomRight: name(apply(m, 1, 0)),
  }
}

describe('placeImage', () => {
  it('fits a wide image into the box, centred, upright', () => {
    const m = placeImage({ width: 800, height: 200 }, 1, 0, BOX)
    near(apply(m, 0, 0), [100, 200 + (300 - 100) / 2]) // 400 × 100 centred vertically
    near(apply(m, 1, 1), [500, 200 + (300 - 100) / 2 + 100])
  })

  it('fits a tall image into the box, centred', () => {
    const m = placeImage({ width: 100, height: 600 }, 1, 0, BOX)
    near(apply(m, 0, 0), [100 + (400 - 50) / 2, 200]) // 50 × 300
    near(apply(m, 1, 1), [100 + (400 - 50) / 2 + 50, 500])
  })

  it('scales a small image up to the box, as the page layout always has', () => {
    const m = placeImage({ width: 4, height: 3 }, 1, 0, BOX)
    near(apply(m, 0, 0), [100, 200])
    near(apply(m, 1, 1), [500, 500])
  })

  it.each<[ExifOrientation, string, string, string, string]>([
    // orientation → where the stored top-left, top-right, bottom-left, bottom-right corners appear
    [1, 'tl', 'tr', 'bl', 'br'],
    [2, 'tr', 'tl', 'br', 'bl'],
    [3, 'br', 'bl', 'tr', 'tl'],
    [4, 'bl', 'br', 'tl', 'tr'],
    [5, 'tl', 'bl', 'tr', 'br'],
    [6, 'tr', 'br', 'tl', 'bl'],
    [7, 'br', 'tr', 'bl', 'tl'],
    [8, 'bl', 'tl', 'br', 'tr'],
  ])('puts the corners of EXIF orientation %i where the spec says', (orientation, tl, tr, bl, br) => {
    const m = placeImage({ width: 300, height: 300 }, orientation, 0, { x: 0, y: 0, width: 300, height: 300 })
    expect(corners(m, { x: 0, y: 0, width: 300, height: 300 })).toEqual({
      topLeft: tl,
      topRight: tr,
      bottomLeft: bl,
      bottomRight: br,
    })
  })

  it.each<[ExifOrientation]>([[5], [6], [7], [8]])('swaps width and height for orientation %i', (orientation) => {
    // A 400×100 stored image shows as 100×400: it is fitted by its height.
    const m = placeImage({ width: 400, height: 100 }, orientation, 0, BOX)
    const xs = [apply(m, 0, 0)[0], apply(m, 1, 1)[0], apply(m, 0, 1)[0], apply(m, 1, 0)[0]]
    const ys = [apply(m, 0, 0)[1], apply(m, 1, 1)[1], apply(m, 0, 1)[1], apply(m, 1, 0)[1]]
    expect(Math.max(...xs) - Math.min(...xs)).toBeCloseTo(75, 6) // 300 / 4
    expect(Math.max(...ys) - Math.min(...ys)).toBeCloseTo(300, 6)
    expect((Math.max(...xs) + Math.min(...xs)) / 2).toBeCloseTo(300, 6) // centred on the box
    expect((Math.max(...ys) + Math.min(...ys)) / 2).toBeCloseTo(350, 6)
  })

  it.each<[0 | 90 | 180 | 270, string, string, string, string]>([
    // a clockwise turn, as the thumbnail's CSS rotate does it
    [0, 'tl', 'tr', 'bl', 'br'],
    [90, 'tr', 'br', 'tl', 'bl'],
    [180, 'br', 'bl', 'tr', 'tl'],
    [270, 'bl', 'tl', 'br', 'tr'],
  ])('turns the image %i° clockwise', (rotation, tl, tr, bl, br) => {
    const box = { x: 0, y: 0, width: 300, height: 300 }
    expect(corners(placeImage({ width: 300, height: 300 }, 1, rotation, box), box)).toEqual({
      topLeft: tl,
      topRight: tr,
      bottomLeft: bl,
      bottomRight: br,
    })
  })

  it.each([90, 270] as const)('fits the turned size at %i°, contained and centred in a wide cell', (rotation) => {
    // 200×100 turned is 100×200; in a 400×300 box it is fitted by its height: 150×300.
    const m = placeImage({ width: 200, height: 100 }, 1, rotation, BOX)
    const points = [apply(m, 0, 0), apply(m, 1, 1), apply(m, 0, 1), apply(m, 1, 0)]
    const xs = points.map((p) => p[0])
    const ys = points.map((p) => p[1])
    expect(Math.min(...xs)).toBeCloseTo(300 - 75, 6)
    expect(Math.max(...xs)).toBeCloseTo(300 + 75, 6)
    expect(Math.min(...ys)).toBeCloseTo(200, 6)
    expect(Math.max(...ys)).toBeCloseTo(500, 6)
  })

  it('stays inside the box for every orientation and rotation of a non-square image', () => {
    for (const orientation of [1, 2, 3, 4, 5, 6, 7, 8] as const) {
      for (const rotation of [0, 90, 180, 270] as const) {
        const m = placeImage({ width: 640, height: 360 }, orientation, rotation, BOX)
        for (const [x, y] of [
          [0, 0],
          [1, 0],
          [0, 1],
          [1, 1],
        ] as const) {
          const [px, py] = apply(m, x, y)
          expect(px).toBeGreaterThanOrEqual(BOX.x - 1e-6)
          expect(px).toBeLessThanOrEqual(BOX.x + BOX.width + 1e-6)
          expect(py).toBeGreaterThanOrEqual(BOX.y - 1e-6)
          expect(py).toBeLessThanOrEqual(BOX.y + BOX.height + 1e-6)
        }
      }
    }
  })

  it('applies the EXIF turn first and the user turn after it', () => {
    // Orientation 6 (a quarter turn clockwise) then 90° clockwise = 180°.
    const box = { x: 0, y: 0, width: 300, height: 300 }
    const combined = placeImage({ width: 300, height: 300 }, 6, 90, box)
    const half = placeImage({ width: 300, height: 300 }, 3, 0, box)
    for (const [x, y] of [
      [0, 0],
      [1, 0],
      [0, 1],
      [1, 1],
    ] as const)
      near(apply(combined, x, y), apply(half, x, y))
  })

  it('mirrors, then turns: orientation 2 with a 90° turn is orientation 7', () => {
    const box = { x: 0, y: 0, width: 300, height: 300 }
    const combined = placeImage({ width: 300, height: 300 }, 2, 90, box)
    const seven = placeImage({ width: 300, height: 300 }, 7, 0, box)
    for (const [x, y] of [
      [0, 0],
      [1, 0],
      [0, 1],
      [1, 1],
    ] as const)
      near(apply(combined, x, y), apply(seven, x, y))
  })
})
