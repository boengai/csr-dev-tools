// The pdf.js bridge (ADR-0033 §2, and its hayro amendment): one opened PDF file
// behind a handle, which is what React's `PdfBytesPreview` and Combine PDF's
// thumbnails do with pdf.js today. `bridges::pdfjs` is its facade.
//
// pdfjs-dist 6.4.299 is what React pins. The file is parsed once, in pdf.js's own
// worker, and every page shares that document's font and glyph caches. The worker
// is a file of its own, `bridge-pdfjs.worker.mjs`: pdf.js starts it from the URL
// that Rust's asset!() gives, which is passed to `open`, and stops it when the
// document is closed. React's `getDocument({ data })` starts one worker for each
// document in the same way.
//
// pdf.js 6's default build calls `Map.prototype.getOrInsertComputed` and a few more
// built-ins with no fallback, and Safari before 26.2 (iOS 18) has none of them, so
// every file is a failed `open`. `pdfjs-fallback.ts` defines the missing ones, on the
// page by the import below and in the worker by a copy of it at the head of the
// worker file (`prepends` in bridges.json, build.ts), since the worker has globals
// of its own.
//
// What React does with a failure, this keeps: a file that needs a password, a file
// that is not a PDF and a damaged file are all a rejected `open`, with pdf.js's
// message unchanged ("No password given", "Invalid PDF structure."), and the worker
// the failed load started is stopped. A file encrypted with an empty user password
// opens, as in React: pdf.js tries the empty password itself.
// First, so that it runs before pdf.js: the built-ins that Safari on iOS 18 lacks (see the file).
import './pdfjs-fallback.ts'
import { getDocument, GlobalWorkerOptions, type PDFDocumentLoadingTask, type PDFDocumentProxy } from 'pdfjs-dist'

/** One page, drawn. */
export type Page = {
  /** The image's height in pixels. */
  height: number
  /** The page as a PNG file. */
  png: Uint8Array
  /** The image's width in pixels. */
  width: number
}

/** One opened file. */
export type Doc = {
  /** Frees the document, and the worker that holds it. Closing a closed document does nothing. */
  close: () => Promise<void>
  /** How many pages the file has. */
  pageCount: number
  /** Draws a 0-based page at a scale, where 1 is 72 dots to the inch. */
  renderPage: (index: number, scale: number) => Promise<Page>
}

/**
 * The most pixels one page may take. Safari and iOS cannot draw a canvas past
 * 16,777,216 pixels, and quietly give a blank one, so a page asked for beyond that
 * is an error, not a blank image.
 */
const MAX_PIXELS = 16_777_216

/** What `discard` stops a pending `open` with: its load, and a way to end its promise at once. */
const loading = new WeakMap<Promise<Doc>, { cancel: () => void; task: PDFDocumentLoadingTask }>()

/** The teardown each task has started, so stopping it twice, from whichever side, is one `destroy()`. */
const stopping = new WeakMap<PDFDocumentLoadingTask, Promise<void>>()
const stop = (task: PDFDocumentLoadingTask): Promise<void> => {
  let teardown = stopping.get(task)
  if (teardown === undefined) {
    teardown = task.destroy()
    stopping.set(task, teardown)
  }
  return teardown
}

/**
 * The document of a load that has started, as a handle. `cancelled` rejects when
 * `discard` says so, and ends this promise at once: pdf.js may stop a load it is
 * told to destroy without ever settling its own promise, which would leave the
 * caller's callbacks held.
 */
const finish = async (
  task: PDFDocumentLoadingTask,
  cancelled: Promise<never>,
  isCancelled: () => boolean,
): Promise<Doc> => {
  let pdf: PDFDocumentProxy
  try {
    pdf = await Promise.race([task.promise, cancelled])
    // The parse can win the race by a tick, with `discard` already said: the
    // document is of a worker that is stopping, so the open ends as cancelled.
    if (isCancelled()) throw new Error('Loading aborted')
  } catch (thrown) {
    // The task owns a worker by now, which a rejected load does not stop. Not
    // waited for: a stop that waits for a worker still starting would hold the
    // rejection back, and `open` must end when it is told to.
    void stop(task).catch(() => undefined)
    throw thrown
  }

  let closing: Promise<void> | undefined
  const close = (): Promise<void> => (closing ??= stop(task))

  const renderPage = async (index: number, scale: number): Promise<Page> => {
    if (closing !== undefined) throw new Error('The PDF document is closed.')
    if (!Number.isInteger(index) || index < 0 || index >= pdf.numPages) {
      throw new Error(`Page ${index + 1} is not in a document of ${pdf.numPages} pages.`)
    }
    if (!Number.isFinite(scale) || scale <= 0) throw new Error('The scale must be a number above zero.')
    const page = await pdf.getPage(index + 1)
    // One canvas for each call, so pages drawn at once cannot meet on one.
    const canvas = document.createElement('canvas')
    try {
      const viewport = page.getViewport({ scale })
      const width = Math.max(1, Math.ceil(viewport.width))
      const height = Math.max(1, Math.ceil(viewport.height))
      // Before the canvas has a size: its setters take a number modulo 2^32, so
      // 4,294,967,297 would be 1 and pass for a small page.
      if (width * height > MAX_PIXELS) {
        throw new Error(`Page ${index + 1} at scale ${scale} is ${width}x${height} pixels: too large to draw.`)
      }
      canvas.width = width
      canvas.height = height
      await page.render({ canvas, viewport }).promise
      const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/png'))
      if (blob === null) throw new Error(`Page ${index + 1} could not be written as a PNG.`)
      return { height: canvas.height, png: new Uint8Array(await blob.arrayBuffer()), width: canvas.width }
    } finally {
      // The page's own caches and the canvas's pixels, which Safari keeps until the size changes.
      canvas.width = 0
      canvas.height = 0
      page.cleanup()
    }
  }

  return { close, pageCount: pdf.numPages, renderPage }
}

/**
 * Opens a PDF file. `workerUrl` is where pdf.js finds its worker, the asset!()
 * URL of `bridge-pdfjs.worker.mjs`. `bytes` is taken over: pdf.js hands the
 * buffer to its worker, which leaves the caller's view empty, so the facade
 * passes a copy.
 *
 * pdf.js 6 has no `new Function` left, so it needs no `'unsafe-eval'` of the
 * post-migration CSP, and no option turns it off. `verbosity: 0` keeps its
 * warnings out of the console: only errors are left.
 */
export const open = (workerUrl: string, bytes: Uint8Array): Promise<Doc> => {
  GlobalWorkerOptions.workerSrc = workerUrl
  let task: PDFDocumentLoadingTask
  try {
    task = getDocument({ data: bytes, verbosity: 0 })
  } catch (thrown) {
    return Promise.reject(thrown)
  }
  let cancel = () => {}
  let aborted = false
  const cancelled = new Promise<never>((_, reject) => {
    cancel = () => {
      aborted = true
      reject(new Error('Loading aborted'))
    }
  })
  const opening = finish(task, cancelled, () => aborted)
  loading.set(opening, { cancel, task })
  return opening
}

/**
 * Closes a document, or stops the load that `opening` is, and reports nothing.
 * The facade calls it when it drops a `Doc`, which has nowhere to report to, and
 * when it drops an `open` that has not ended, so the worker the load started is
 * not left parsing, or running, with no one holding its document. React's preview
 * does the same when its effect ends: `loadingTask.destroy()`, at once, not after
 * the parse. The `open` it stops rejects (`Loading aborted`) whatever pdf.js
 * does with its own promise, and nobody reads that.
 */
export const discard = (opening: Doc | Promise<Doc>): void => {
  if (opening instanceof Promise) {
    const load = loading.get(opening)
    load?.cancel()
    if (load !== undefined) void stop(load.task).catch(() => undefined)
    opening.catch(() => undefined)
    return
  }
  void opening.close().catch(() => undefined)
}
