// The pdf-lib bridge's merge, over real pdf-lib. Its inputs are written here, so
// no fixture file is needed: page `n` of a file is `100 + n` points wide, which
// is how a spec tells which page came from where.
import { PDFArray, PDFDict, PDFDocument, PDFName } from 'pdf-lib'
import { afterEach, describe, expect, it, vi } from 'vitest'

import { merge } from './pdf-lib.ts'

/** A PDF of `widths.length` pages, the page `n` as wide as `widths[n]`. */
const pdfOf = async (widths: Array<number>, edit?: (doc: PDFDocument) => void): Promise<Uint8Array> => {
  const doc = await PDFDocument.create()
  for (const width of widths) doc.addPage([width, 200])
  edit?.(doc)
  return doc.save()
}

/** The widths of a merged file's pages, in order. */
const widthsOf = async (pdf: Uint8Array): Promise<Array<number>> =>
  (await PDFDocument.load(pdf)).getPages().map((page) => page.getWidth())

/** A file whose trailer declares `/Encrypt`, which pdf-lib refuses to load. */
const encrypted = (): Promise<Uint8Array> =>
  pdfOf([100, 101], (doc) => {
    doc.context.trailerInfo.Encrypt = doc.context.register(doc.context.obj({ Filter: 'Standard' }))
  })

const bytes = (text: string): Uint8Array => new TextEncoder().encode(text)

afterEach(() => {
  vi.restoreAllMocks()
})

describe('the pdf-lib bridge', () => {
  it('takes the pages each entry names, in the order given', async () => {
    const a = await pdfOf([100, 101, 102])
    const b = await pdfOf([200, 201])

    const out = await merge([
      { bytes: a, pages: [2, 0] },
      { bytes: b, pages: [1] },
    ])

    expect(out.pageCount).toBe(3)
    expect(out.skipped).toEqual([])
    expect(await widthsOf(out.pdf)).toEqual([102, 100, 201])
  })

  it('lets a caller interleave two files by naming one more than once, and reads each once', async () => {
    const a = await pdfOf([100, 101])
    const b = await pdfOf([200, 201])
    const load = vi.spyOn(PDFDocument, 'load')

    const out = await merge([
      { bytes: a, pages: [0] },
      { bytes: b, pages: [0] },
      { bytes: a, pages: [1] },
      { bytes: b, pages: [1] },
    ])

    expect(load).toHaveBeenCalledTimes(2)
    expect(await widthsOf(out.pdf)).toEqual([100, 200, 101, 201])
  })

  it('reads a file once for any number of entries, and equal bytes in another array as another file', async () => {
    const a = await pdfOf([100, 101, 102])
    const load = vi.spyOn(PDFDocument, 'load')

    await merge([
      { bytes: a, pages: [0] },
      { bytes: a, pages: [1] },
      { bytes: a, pages: [2] },
    ])
    expect(load).toHaveBeenCalledTimes(1)

    await merge([
      { bytes: a, pages: [0] },
      { bytes: a.slice(), pages: [1] },
    ])
    expect(load).toHaveBeenCalledTimes(1 + 2)
  })

  it('takes the same page twice', async () => {
    const a = await pdfOf([100, 101])

    const out = await merge([{ bytes: a, pages: [1, 1, 0] }])

    expect(await widthsOf(out.pdf)).toEqual([101, 101, 100])
  })

  it('passes over a page the file does not have, as React does', async () => {
    const a = await pdfOf([100, 101])

    const out = await merge([{ bytes: a, pages: [-1, 0, 2, 1.5, Number.NaN, 1, 99] }])

    expect(await widthsOf(out.pdf)).toEqual([100, 101])
    expect(out.skipped).toEqual([])
  })

  it('gives a page taken twice annotations of its own', async () => {
    const a = await pdfOf([100], (doc) => {
      const link = doc.context.register(
        doc.context.obj({ Type: 'Annot', Subtype: 'Link', Rect: [0, 0, 10, 10], Border: [0, 0, 0] }),
      )
      doc.getPage(0).node.set(PDFName.of('Annots'), doc.context.obj([link]))
    })

    const out = await merge([{ bytes: a, pages: [0, 0, 0] }])

    const refs = (await PDFDocument.load(out.pdf))
      .getPages()
      .map((page) => page.node.lookup(PDFName.of('Annots'), PDFArray).get(0)?.toString())
    expect(refs).toHaveLength(3)
    expect(new Set(refs).size).toBe(3)
  })

  it('keeps every page annotation', async () => {
    const a = await pdfOf([100, 101], (doc) => {
      const link = doc.context.register(
        doc.context.obj({ Type: 'Annot', Subtype: 'Link', Rect: [0, 0, 10, 10], Border: [0, 0, 0] }),
      )
      doc.getPage(1).node.set(PDFName.of('Annots'), doc.context.obj([link]))
    })

    const out = await merge([{ bytes: a, pages: [1, 0] }])

    const [first, second] = (await PDFDocument.load(out.pdf)).getPages()
    const annots = first?.node.lookup(PDFName.of('Annots'), PDFArray)
    expect(annots?.size()).toBe(1)
    expect(second?.node.get(PDFName.of('Annots'))).toBeUndefined()
  })

  describe('a file it cannot read', () => {
    it('is skipped, and the others are still merged', async () => {
      const good = await pdfOf([100, 101])

      const out = await merge([
        { bytes: bytes('not a pdf'), pages: [0] },
        { bytes: good, pages: [1] },
        { bytes: new Uint8Array(0), pages: [0] },
        { bytes: good, pages: [0] },
      ])

      expect(out.skipped).toEqual([0, 2])
      expect(await widthsOf(out.pdf)).toEqual([101, 100])
    })

    it('includes an encrypted file, which pdf-lib would copy as blank pages', async () => {
      const good = await pdfOf([100])

      const out = await merge([
        { bytes: await encrypted(), pages: [0, 1] },
        { bytes: good, pages: [0] },
      ])

      expect(out.skipped).toEqual([0])
      expect(await widthsOf(out.pdf)).toEqual([100])
    })

    it('includes a file whose page tree pdf-lib cannot walk, which loads and then throws on the page count', async () => {
      const broken = await pdfOf([100], (doc) => {
        doc.catalog.lookup(PDFName.of('Pages'), PDFDict).set(PDFName.of('Kids'), PDFName.of('NotAnArray'))
      })
      const good = await pdfOf([101])

      const out = await merge([
        { bytes: broken, pages: [0] },
        { bytes: good, pages: [0] },
      ])

      expect(out.skipped).toEqual([0])
      expect(await widthsOf(out.pdf)).toEqual([101])
    })

    it('is listed for each entry that names it', async () => {
      const bad = bytes('%PDF- but not one')

      const out = await merge([
        { bytes: bad, pages: [0] },
        { bytes: await pdfOf([100]), pages: [0] },
        { bytes: bad, pages: [1] },
      ])

      expect(out.skipped).toEqual([0, 2])
    })

    it('leaves no file at all when nothing else is taken', async () => {
      const out = await merge([{ bytes: bytes('nope'), pages: [0] }])

      expect(out).toEqual({ pageCount: 0, pdf: new Uint8Array(0), skipped: [0] })
    })
  })

  describe('nothing to merge', () => {
    it('returns no bytes for no entries, where pdf-lib would save a blank page', async () => {
      expect(await merge([])).toEqual({ pageCount: 0, pdf: new Uint8Array(0), skipped: [] })
    })

    it('does not read an entry that names no page', async () => {
      const load = vi.spyOn(PDFDocument, 'load')

      const out = await merge([{ bytes: bytes('not a pdf'), pages: [] }])

      expect(out).toEqual({ pageCount: 0, pdf: new Uint8Array(0), skipped: [] })
      expect(load).not.toHaveBeenCalled()
    })

    it('returns no bytes when every page asked for is out of range', async () => {
      const out = await merge([{ bytes: await pdfOf([100]), pages: [1, 5] }])

      expect(out).toEqual({ pageCount: 0, pdf: new Uint8Array(0), skipped: [] })
    })
  })

  it('takes its entries and pages from typed arrays, as the facade passes them', async () => {
    const a = await pdfOf([100, 101, 102])

    const out = await merge([{ bytes: a, pages: new Uint32Array([2, 1]) }])

    expect(await widthsOf(out.pdf)).toEqual([102, 101])
  })

  it('rejects when pdf-lib fails on a file it read, instead of skipping it', async () => {
    const a = await pdfOf([100])
    vi.spyOn(PDFDocument.prototype, 'copyPages').mockRejectedValue(new Error('out of memory'))

    await expect(merge([{ bytes: a, pages: [0] }])).rejects.toThrow('out of memory')
  })
})
