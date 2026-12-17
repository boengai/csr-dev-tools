// The pdf.js bridge's drawing, with pdf.js replaced: jsdom has no canvas, so this
// checks what the bridge does around `page.render` (the sizes, the one canvas for
// each call, the clean-up, the limits) and what it does when a load fails. The
// pages themselves need a browser to draw.
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { discard, open } from './pdfjs.ts'

type Viewport = { height: number; width: number }

const pdfjs = vi.hoisted(() => ({
  destroy: vi.fn<() => Promise<void>>(),
  drawn: [] as Array<{ canvas: HTMLCanvasElement; viewport: Viewport }>,
  load: undefined as undefined | (() => Promise<unknown>),
  options: [] as Array<Record<string, unknown>>,
  pageCleanups: 0,
  pageSize: { height: 792, width: 612 },
  worker: { workerSrc: '' },
}))

vi.mock('pdfjs-dist', () => ({
  getDocument: (options: Record<string, unknown>) => {
    pdfjs.options.push(options)
    return {
      destroy: pdfjs.destroy,
      promise: pdfjs.load
        ? pdfjs.load()
        : Promise.resolve({
            getPage: () =>
              Promise.resolve({
                cleanup: () => {
                  pdfjs.pageCleanups += 1
                },
                getViewport: ({ scale }: { scale: number }) => ({
                  height: pdfjs.pageSize.height * scale,
                  width: pdfjs.pageSize.width * scale,
                }),
                render: ({ canvas, viewport }: { canvas: HTMLCanvasElement; viewport: Viewport }) => {
                  pdfjs.drawn.push({ canvas, viewport })
                  return { promise: Promise.resolve() }
                },
              }),
            numPages: 3,
          }),
    }
  },
  GlobalWorkerOptions: pdfjs.worker,
}))

/** What `toBlob` gives, with the canvas it was asked of. */
const encoded = vi.hoisted(() => ({ blob: undefined as Blob | null | undefined, sizes: [] as Array<string> }))

beforeEach(() => {
  pdfjs.destroy.mockReset().mockResolvedValue(undefined)
  pdfjs.drawn.length = 0
  pdfjs.load = undefined
  pdfjs.options.length = 0
  pdfjs.pageCleanups = 0
  pdfjs.pageSize = { height: 792, width: 612 }
  pdfjs.worker.workerSrc = ''
  encoded.blob = new Blob([new Uint8Array([0x89, 0x50, 0x4e, 0x47])], { type: 'image/png' })
  encoded.sizes.length = 0
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation(function toBlob(
    this: HTMLCanvasElement,
    callback,
  ) {
    encoded.sizes.push(`${this.width}x${this.height}`)
    callback(encoded.blob ?? null)
  })
})

describe('opening', () => {
  it('points pdf.js at the worker it is given', async () => {
    const bytes = new Uint8Array([1, 2, 3])
    await open('/assets/bridge-pdfjs.worker-dxh1.mjs', bytes)
    expect(pdfjs.worker.workerSrc).toBe('/assets/bridge-pdfjs.worker-dxh1.mjs')
    expect(pdfjs.options).toEqual([{ data: bytes, verbosity: 0 }])
  })

  it("destroys the load a failed open started, so its worker stops, and rejects with pdf.js's error", async () => {
    const error = new Error('Invalid PDF structure.')
    pdfjs.load = () => Promise.reject(error)
    await expect(open('/worker.mjs', new Uint8Array())).rejects.toBe(error)
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)
  })

  it("rejects with pdf.js's error even when stopping the worker fails too", async () => {
    const error = new Error('No password given')
    pdfjs.load = () => Promise.reject(error)
    pdfjs.destroy.mockRejectedValue(new Error('worker gone'))
    await expect(open('/worker.mjs', new Uint8Array())).rejects.toBe(error)
  })

  it('destroys the load once, however often the document is closed', async () => {
    const doc = await open('/worker.mjs', new Uint8Array())
    await Promise.all([doc.close(), doc.close()])
    await doc.close()
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)
  })

  it('discard destroys a pending load at once, not after its parse, and reads its rejection', async () => {
    const parse = Promise.withResolvers<unknown>()
    pdfjs.load = () => parse.promise
    const pending = open('/worker.mjs', new Uint8Array())
    discard(pending)
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)
    // pdf.js rejects the load it was told to destroy; no one reads that but discard.
    parse.reject(new Error('Loading aborted'))
    await expect(pending).rejects.toThrow('Loading aborted')
    // The open's own teardown meets the one discard started: one destroy, not two.
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)
  })

  it('discard ends the open as cancelled even when the parse has already won', async () => {
    const pending = open('/worker.mjs', new Uint8Array())
    discard(pending)
    await expect(pending).rejects.toThrow('Loading aborted')
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)
  })

  it('discard ends the open even when pdf.js never settles its own promise', async () => {
    pdfjs.load = () => new Promise(() => {})
    const pending = open('/worker.mjs', new Uint8Array())
    discard(pending)
    await expect(pending).rejects.toThrow('Loading aborted')
    expect(pdfjs.destroy).toHaveBeenCalled()
  })

  it('discard ends the open without waiting for the teardown of its worker', async () => {
    pdfjs.load = () => new Promise(() => {})
    pdfjs.destroy.mockReturnValue(new Promise(() => {}))
    const pending = open('/worker.mjs', new Uint8Array())
    discard(pending)
    await expect(pending).rejects.toThrow('Loading aborted')
  })

  it('discard closes a document it is given, and a failed open is no error', async () => {
    const doc = await open('/worker.mjs', new Uint8Array())
    discard(doc)
    expect(pdfjs.destroy).toHaveBeenCalledTimes(1)

    pdfjs.load = () => Promise.reject(new Error('Invalid PDF structure.'))
    discard(open('/worker.mjs', new Uint8Array()))
    await vi.waitFor(() => expect(pdfjs.destroy.mock.calls.length).toBeGreaterThan(1))
  })
})

describe('drawing a page', () => {
  it('gives the page as a PNG at the size of its viewport', async () => {
    const doc = await open('/worker.mjs', new Uint8Array())
    const page = await doc.renderPage(2, 0.5)
    expect(page.png).toEqual(new Uint8Array([0x89, 0x50, 0x4e, 0x47]))
    expect(page).toMatchObject({ height: 396, width: 306 })
    expect(pdfjs.drawn[0]?.viewport).toEqual({ height: 396, width: 306 })
    expect(encoded.sizes).toEqual(['306x396'])
  })

  it('rounds a size up to a whole pixel, and never to none', async () => {
    pdfjs.pageSize = { height: 0.2, width: 100.1 }
    const doc = await open('/worker.mjs', new Uint8Array())
    expect(await doc.renderPage(0, 1)).toMatchObject({ height: 1, width: 101 })
  })

  it('draws each call on a canvas of its own, empties it, and cleans the page up', async () => {
    const doc = await open('/worker.mjs', new Uint8Array())
    await Promise.all([doc.renderPage(0, 1), doc.renderPage(1, 1)])
    const [first, second] = pdfjs.drawn
    expect(first?.canvas).not.toBe(second?.canvas)
    expect([first?.canvas.width, first?.canvas.height, second?.canvas.width]).toEqual([0, 0, 0])
    expect(pdfjs.pageCleanups).toBe(2)
  })

  it('refuses a page past the pixels Safari can draw, without drawing it', async () => {
    const doc = await open('/worker.mjs', new Uint8Array())
    await expect(doc.renderPage(0, 10)).rejects.toThrow('too large to draw')
    expect(pdfjs.drawn).toEqual([])
    expect(pdfjs.pageCleanups).toBe(1)
  })

  it('counts the pixels before a canvas takes a size, which it would take modulo 2^32', async () => {
    pdfjs.pageSize = { height: 1, width: 1 }
    const doc = await open('/worker.mjs', new Uint8Array())
    // 4,294,967,297 pixels wide would be 1 on a canvas, and pass for a small page.
    await expect(doc.renderPage(0, 4_294_967_297)).rejects.toThrow('too large to draw')
    await expect(doc.renderPage(0, Number.MAX_VALUE)).rejects.toThrow('too large to draw')
    expect(pdfjs.drawn).toEqual([])
    expect(encoded.sizes).toEqual([])
  })

  it('says so when the canvas cannot be written as a PNG', async () => {
    encoded.blob = null
    const doc = await open('/worker.mjs', new Uint8Array())
    await expect(doc.renderPage(0, 1)).rejects.toThrow('could not be written as a PNG')
    expect(pdfjs.pageCleanups).toBe(1)
  })
})
