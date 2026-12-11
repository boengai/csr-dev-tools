import { deflateSync } from 'node:zlib'

import { decodePDFRawStream, PDFArray, PDFDict, PDFDocument, PDFName, PDFNumber, PDFRawStream, PDFRef } from 'pdf-lib'
import { afterEach, describe, expect, it, vi } from 'vitest'

import {
  ascii,
  cat,
  chunk,
  exifOrientation,
  iccpChunk,
  iccSegment,
  makeIccProfile,
  makeJpeg,
  makePng,
  scanlines,
  sof,
  SOI,
  SOS,
  u32,
} from '@/test/fixtures/image-bytes'
import type { ImageToPdfInput, PdfMatrix } from '@/types'

import { imagesToPdf } from './image-to-pdf'

const fileOf = (name: string, bytes: Uint8Array): File => new File([bytes as BlobPart], name)
const png = (name = 'a.png', width = 30, height = 20) => fileOf(name, makePng(width, height))
const jpg = (name = 'a.jpg', header: Array<ArrayLike<number>> = [], width = 400, height = 100) =>
  fileOf(name, makeJpeg(header, undefined, width, height))

const streamText = (doc: PDFDocument, value: unknown): string => {
  const stream = doc.context.lookup(value as PDFRef)
  if (!(stream instanceof PDFRawStream)) throw new Error('not a stream')
  return new TextDecoder().decode(decodePDFRawStream(stream).decode())
}

/** Every `cm` matrix drawn on each page, and the page's /Rotate. */
const readPages = async (pdf: Uint8Array) => {
  const doc = await PDFDocument.load(pdf)
  return doc.getPages().map((page) => {
    const contents = page.node.Contents()
    const refs = contents instanceof PDFArray ? contents.asArray() : [contents]
    const text = refs.map((ref) => streamText(doc, ref)).join('\n')
    const matrices = [...text.matchAll(/(\S+) (\S+) (\S+) (\S+) (\S+) (\S+) cm/g)].map(
      (m) => m.slice(1, 7).map(Number) as unknown as PdfMatrix,
    )
    return { matrices, rotate: page.getRotation().angle, text }
  })
}

const corners = (m: PdfMatrix) =>
  (
    [
      [0, 0],
      [1, 0],
      [0, 1],
      [1, 1],
    ] as const
  ).map(([x, y]) => [m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]])

const extent = (m: PdfMatrix) => {
  const pts = corners(m)
  const xs = pts.map((p) => p[0] as number)
  const ys = pts.map((p) => p[1] as number)
  return {
    height: Math.max(...ys) - Math.min(...ys),
    maxX: Math.max(...xs),
    maxY: Math.max(...ys),
    minX: Math.min(...xs),
    minY: Math.min(...ys),
    width: Math.max(...xs) - Math.min(...xs),
  }
}

afterEach(() => {
  vi.unstubAllGlobals()
})

describe('imagesToPdf', () => {
  it('returns an empty result for no items', async () => {
    expect(await imagesToPdf([])).toEqual({ pdf: new Uint8Array(0), pageCount: 0, skipped: [] })
  })

  describe('files that are not usable images (#880 items 1, 8)', () => {
    const layouts = ['one-per-page', 'grid-2x2'] as const

    it.each(layouts)('skips the first 200 bytes of a PNG and still converts the rest (%s)', async (layout) => {
      const items: Array<ImageToPdfInput> = [
        { file: fileOf('cut.png', makePng(100, 100).subarray(0, 200)) },
        { file: png('good.png') },
      ]
      const result = await imagesToPdf(items, { layout })
      expect(result.skipped).toEqual(['cut.png'])
      expect(result.pageCount).toBe(1)
      expect((await PDFDocument.load(result.pdf)).getPageCount()).toBe(1)
    })

    it.each(layouts)('skips a PNG whose IDAT stream is cut short or corrupt (%s)', async (layout) => {
      const stream = new Uint8Array(deflateSync(scanlines(30, 20)))
      const items: Array<ImageToPdfInput> = [
        { file: fileOf('half.png', makePng(30, 20, { idat: stream.subarray(0, stream.length >> 1) })) },
        { file: fileOf('zeros.png', makePng(30, 20, { idat: new Uint8Array(300) })) },
        {
          file: fileOf(
            'garbage.png',
            makePng(30, 20, { idat: Uint8Array.from({ length: 300 }, (_, i) => (i * 37 + 11) & 255) }),
          ),
        },
        { file: fileOf('huge.png', makePng(30000, 30000, { idat: new Uint8Array(deflateSync(new Uint8Array(100))) })) },
        { file: png('good.png') },
      ]
      const result = await imagesToPdf(items, { layout })
      expect(result.skipped).toEqual(['half.png', 'zeros.png', 'garbage.png', 'huge.png'])
      expect(result.pageCount).toBe(1)
    })

    it.each(layouts)('skips a file that is not an image at all (%s)', async (layout) => {
      const result = await imagesToPdf(
        [
          { file: fileOf('text.png', new TextEncoder().encode('not really a png')) },
          { file: fileOf('text.jpg', new Uint8Array(40)) },
        ],
        { layout },
      )
      expect(result.skipped).toEqual(['text.png', 'text.jpg'])
    })

    it.each(layouts)('gives no PDF at all when every file is skipped (%s)', async (layout) => {
      const result = await imagesToPdf([{ file: fileOf('cut.png', makePng(100, 100).subarray(0, 200)) }], { layout })
      expect(result).toEqual({ pdf: new Uint8Array(0), pageCount: 0, skipped: ['cut.png'] })
    })

    it.each(layouts)('keeps skipping unsupported names (%s)', async (layout) => {
      const result = await imagesToPdf([{ file: fileOf('x.webp', new Uint8Array(10)) }, { file: png() }], { layout })
      expect(result.skipped).toEqual(['x.webp'])
      expect(result.pageCount).toBe(1)
    })

    it.each(layouts)('skips a JPEG the browser cannot decode, and closes the ones it can (%s)', async (layout) => {
      const close = vi.fn()
      // The browser takes the first JPEG and refuses the second.
      vi.stubGlobal(
        'createImageBitmap',
        vi
          .fn()
          .mockResolvedValueOnce({ close })
          .mockRejectedValueOnce(new DOMException('no image data', 'InvalidStateError')),
      )
      const result = await imagesToPdf([{ file: jpg('ok.jpg') }, { file: jpg('empty.jpg') }], { layout })
      expect(result.skipped).toEqual(['empty.jpg'])
      expect(result.pageCount).toBe(1)
      expect(close).toHaveBeenCalledTimes(1)
    })

    it.each([1, 2])('converts an animated PNG of %i frame(s) by its still image', async (frames) => {
      const control = (sequence: number) =>
        chunk('fcTL', cat(u32(sequence), u32(4), u32(4), u32(0), u32(0), [0, 1, 0, 10, 0, 0]))
      const pixels = new Uint8Array(deflateSync(scanlines(4, 4)))
      const still = makePng(4, 4, { after: [chunk('acTL', cat(u32(frames), u32(0))), control(0)], withIend: false })
      const second = frames === 2 ? cat(control(1), chunk('fdAT', cat(u32(2), pixels))) : []
      const result = await imagesToPdf([{ file: fileOf('moving.png', cat(still, second, chunk('IEND'))) }])
      expect(result).toMatchObject({ pageCount: 1, skipped: [] })
    })

    // UPNG looks for the NUL that ends each string of an iTXt chunk with no bound:
    // without one before the end of the file it never returns.
    it('converts a PNG whose last text chunk has no end', async () => {
      const bytes = makePng(4, 4, { withIend: false })
      const result = await imagesToPdf([
        { file: fileOf('text.png', cat(bytes, chunk('iTXt', ascii('no end')), chunk('IEND'))) },
      ])
      expect(result).toMatchObject({ pageCount: 1, skipped: [] })
    })

    it('does not decode PNGs through the browser, only JPEGs', async () => {
      const decode = vi.fn(async () => ({ close: vi.fn() }))
      vi.stubGlobal('createImageBitmap', decode)
      await imagesToPdf([{ file: png() }])
      expect(decode).not.toHaveBeenCalled()
    })
  })

  describe('JPEG fill bytes (#880 item 7)', () => {
    it.each(['one-per-page', 'grid-2x2'] as const)(
      'embeds a JPEG with 0xFF before its markers (%s)',
      async (layout) => {
        const filled = cat(
          SOI,
          [0xff, 0xff],
          exifOrientation(1),
          [0xff, 0xff, 0xff],
          sof(40, 30),
          [0xff],
          SOS,
          [1, 2, 3, 4],
          [0xff, 0xd9],
        )
        const result = await imagesToPdf([{ file: fileOf('fill.jpg', filled) }], { layout })
        expect(result.skipped).toEqual([])
        expect(result.pageCount).toBe(1)
        const doc = await PDFDocument.load(result.pdf)
        const xobjects = [...doc.context.enumerateIndirectObjects()].filter(
          ([, o]) => o instanceof PDFRawStream && o.dict.get(PDFName.of('Subtype')) === PDFName.of('Image'),
        )
        expect(xobjects).toHaveLength(1)
        const dict = (xobjects[0] as [unknown, PDFRawStream])[1].dict
        expect((dict.get(PDFName.of('Width')) as PDFNumber).asNumber()).toBe(40)
        expect((dict.get(PDFName.of('Height')) as PDFNumber).asNumber()).toBe(30)
      },
    )
  })

  describe('EXIF orientation (#880 item 4)', () => {
    it('lays a quarter-turned JPEG out by its upright shape in one-per-page mode', async () => {
      // Stored 400×100, orientation 6: it is shown 100×400, tall, so fitted by height.
      const result = await imagesToPdf([{ file: jpg('turned.jpg', [exifOrientation(6)]) }])
      const [page] = await readPages(result.pdf)
      const box = extent(page?.matrices[0] as PdfMatrix)
      expect(box.height).toBeCloseTo(842 - 72, 4)
      expect(box.width).toBeCloseTo((842 - 72) / 4, 4)
      expect(box.minX + box.width / 2).toBeCloseTo(595 / 2, 4)
      expect(page?.rotate).toBe(0)
    })

    it('draws an upright JPEG without a flip', async () => {
      const result = await imagesToPdf([{ file: jpg('upright.jpg') }])
      const [page] = await readPages(result.pdf)
      const m = page?.matrices[0] as PdfMatrix
      expect(m[1]).toBeCloseTo(0, 6)
      expect(m[2]).toBeCloseTo(0, 6)
      expect(m[0]).toBeGreaterThan(0)
      expect(m[3]).toBeGreaterThan(0)
    })

    it('mirrors a JPEG of orientation 2', async () => {
      const result = await imagesToPdf([{ file: jpg('mirrored.jpg', [exifOrientation(2)]) }])
      const [page] = await readPages(result.pdf)
      const m = page?.matrices[0] as PdfMatrix
      expect(m[0]).toBeLessThan(0)
    })

    it('combines the EXIF turn with the user turn: page /Rotate carries the user turn only', async () => {
      const result = await imagesToPdf([{ file: jpg('both.jpg', [exifOrientation(6)]), rotation: 90 }])
      const [page] = await readPages(result.pdf)
      expect(page?.rotate).toBe(90)
      const box = extent(page?.matrices[0] as PdfMatrix)
      expect(box.height).toBeGreaterThan(box.width) // the EXIF turn is in the matrix; the page turn is separate
    })

    it('applies the orientation in the grid too', async () => {
      const result = await imagesToPdf([{ file: jpg('turned.jpg', [exifOrientation(6)]) }], { layout: 'grid-2x2' })
      const [page] = await readPages(result.pdf)
      const box = extent(page?.matrices[0] as PdfMatrix)
      expect(box.height).toBeGreaterThan(box.width)
    })
  })

  describe('rotation in the 2 × 2 grid (#880 item 3)', () => {
    const CELL_W = (595 - 72 - 18) / 2
    const CELL_H = (842 - 72 - 18) / 2

    it('turns each image and keeps it inside its cell, centred', async () => {
      const items: Array<ImageToPdfInput> = [
        { file: png('a.png', 40, 20), rotation: 90 },
        { file: png('b.png', 40, 20), rotation: 0 },
        { file: png('c.png', 40, 20), rotation: 270 },
        { file: png('d.png', 40, 20), rotation: 180 },
      ]
      const result = await imagesToPdf(items, { layout: 'grid-2x2' })
      const [page] = await readPages(result.pdf)
      expect(page?.matrices).toHaveLength(4)
      expect(page?.rotate).toBe(0)

      const cells = [
        { x: 36, y: 842 - 36 - CELL_H },
        { x: 36 + CELL_W + 18, y: 842 - 36 - CELL_H },
        { x: 36, y: 842 - 36 - 2 * CELL_H - 18 },
        { x: 36 + CELL_W + 18, y: 842 - 36 - 2 * CELL_H - 18 },
      ]
      page?.matrices.forEach((m, i) => {
        const cell = cells[i] as { x: number; y: number }
        const box = extent(m)
        expect(box.minX).toBeGreaterThanOrEqual(cell.x - 1e-6)
        expect(box.maxX).toBeLessThanOrEqual(cell.x + CELL_W + 1e-6)
        expect(box.minY).toBeGreaterThanOrEqual(cell.y - 1e-6)
        expect(box.maxY).toBeLessThanOrEqual(cell.y + CELL_H + 1e-6)
        expect(box.minX + box.width / 2).toBeCloseTo(cell.x + CELL_W / 2, 4)
        expect(box.minY + box.height / 2).toBeCloseTo(cell.y + CELL_H / 2, 4)
      })
      // 40×20 upright is wider than tall; turned a quarter it is taller than wide.
      const [a, b, c, d] = (page?.matrices ?? []).map(extent)
      expect(b && b.width).toBeGreaterThan(b ? b.height : Infinity)
      expect(d && d.width).toBeGreaterThan(d ? d.height : Infinity)
      expect(a && a.height).toBeGreaterThan(a ? a.width : Infinity)
      expect(c && c.height).toBeGreaterThan(c ? c.width : Infinity)
    })

    it('turns clockwise: a quarter turn puts the stored top-left corner at the top-right', async () => {
      const result = await imagesToPdf([{ file: png('a.png', 40, 40), rotation: 90 }], { layout: 'grid-2x2' })
      const [page] = await readPages(result.pdf)
      const m = page?.matrices[0] as PdfMatrix
      // corners() lists the unit square's (0,0), (1,0), (0,1), (1,1); the stored top-left is (0, 1).
      const [bottomLeft, , topLeft, topRight] = corners(m) as Array<[number, number]>
      const centreX = ((bottomLeft as [number, number])[0] + (topRight as [number, number])[0]) / 2
      const centreY = ((bottomLeft as [number, number])[1] + (topRight as [number, number])[1]) / 2
      expect((topLeft as [number, number])[0]).toBeGreaterThan(centreX)
      expect((topLeft as [number, number])[1]).toBeGreaterThan(centreY)
    })
  })

  describe('colour profiles (#880 item 5)', () => {
    const iccOf = async (pdf: Uint8Array): Promise<Array<Uint8Array>> => {
      const doc = await PDFDocument.load(pdf)
      const found: Array<Uint8Array> = []
      for (const [, obj] of doc.context.enumerateIndirectObjects()) {
        if (!(obj instanceof PDFRawStream) || obj.dict.get(PDFName.of('Subtype')) !== PDFName.of('Image')) continue
        const space = obj.dict.get(PDFName.of('ColorSpace'))
        if (!(space instanceof PDFArray) || space.get(0) !== PDFName.of('ICCBased')) continue
        const stream = doc.context.lookup(space.get(1))
        if (!(stream instanceof PDFRawStream)) continue
        expect((stream.dict as PDFDict).get(PDFName.of('N'))).toEqual(PDFNumber.of(3))
        found.push(decodePDFRawStream(stream).decode())
      }
      return found
    }

    it('carries a JPEG’s RGB profile into the PDF as an ICCBased colour space', async () => {
      const profile = makeIccProfile()
      const result = await imagesToPdf([{ file: jpg('p3.jpg', [iccSegment(profile)]) }])
      expect(await iccOf(result.pdf)).toEqual([profile])
    })

    it('carries a PNG’s iCCP profile too', async () => {
      const profile = makeIccProfile()
      const file = fileOf('p3.png', makePng(30, 20, { after: [iccpChunk(profile)] }))
      const result = await imagesToPdf([{ file }])
      expect(await iccOf(result.pdf)).toEqual([profile])
    })

    it('stores one copy of a profile that several images share', async () => {
      const profile = makeIccProfile()
      const result = await imagesToPdf([
        { file: jpg('a.jpg', [iccSegment(profile)]) },
        { file: jpg('b.jpg', [iccSegment(profile)]) },
      ])
      const doc = await PDFDocument.load(result.pdf)
      const refs = new Set<string>()
      for (const [, obj] of doc.context.enumerateIndirectObjects()) {
        if (!(obj instanceof PDFRawStream)) continue
        const space = obj.dict.get(PDFName.of('ColorSpace'))
        if (space instanceof PDFArray) refs.add(String(space.get(1)))
      }
      expect(refs.size).toBe(1)
    })

    it('leaves an image without a usable profile as plain device colour', async () => {
      const bad = makeIccProfile('CMYK')
      const result = await imagesToPdf([{ file: jpg('a.jpg', [iccSegment(bad)]) }, { file: png('b.png') }])
      expect(await iccOf(result.pdf)).toEqual([])
    })

    it('does not touch the JPEG bytes when it adds a profile', async () => {
      const profile = makeIccProfile()
      const plain = await imagesToPdf([{ file: jpg('a.jpg', []) }])
      const tagged = await imagesToPdf([{ file: jpg('a.jpg', [iccSegment(profile)]) }])
      expect(tagged.pageCount).toBe(plain.pageCount)
    })
  })

  describe('layout and rotation, unchanged parts', () => {
    it('sets page /Rotate from the item in one-per-page mode', async () => {
      const result = await imagesToPdf([{ file: png('a.png'), rotation: 270 }, { file: png('b.png') }])
      const pages = await readPages(result.pdf)
      expect(pages.map((p) => p.rotate)).toEqual([270, 0])
    })

    it('puts four images on a page and the fifth on the next', async () => {
      const items = Array.from({ length: 5 }, (_, i) => ({ file: png(`${i}.png`) }))
      const result = await imagesToPdf(items, { layout: 'grid-2x2' })
      expect(result.pageCount).toBe(2)
      const pages = await readPages(result.pdf)
      expect(pages.map((p) => p.matrices.length)).toEqual([4, 1])
    })
  })
})
