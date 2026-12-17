// The pdf-lib bridge (ADR-0033 §2, and its hayro-write amendment): the page merge
// of React's `combinePdfPages`, from the bytes of some PDFs and the pages to take
// from each, to one PDF. `bridges::pdf_lib` is its facade. Only the merge is
// here: Image to PDF is built with `krilla`, and decrypting is `logic-pdf-decrypt`,
// which the caller runs first.
//
// pdf-lib 1.17.1 is what React pins. Its merge keeps every page annotation and
// none of the catalog (`/AcroForm`, `/Outlines`, `/Names`, `/Dests`), and that is
// the parity baseline.
import { PDFDocument } from 'pdf-lib'

type Source = {
  /** One PDF file, decrypted. */
  bytes: Uint8Array
  /** The 0-based pages to take, in order. A page the file does not have is passed over, as in React. */
  pages: ArrayLike<number>
}

type Merged = {
  /** How many pages `pdf` has. */
  pageCount: number
  /** The merged file, or no bytes at all when no page was taken. */
  pdf: Uint8Array
  /** The index in `sources` of each entry whose file could not be read, in order. */
  skipped: Array<number>
}

/**
 * Reads a PDF for copying, or says it cannot. pdf-lib does not decrypt: with
 * `ignoreEncryption` it copies blank pages out of an encrypted file (React's
 * bug #61), so it is not set, and an encrypted file, one that is not a PDF and
 * one that is damaged all give `null`, which the caller lists as skipped. Any
 * failed load is `null`, not only `EncryptedPDFError`: pdf-lib ships ES5
 * classes, so `instanceof` cannot tell that error from another. The page count
 * is read here too, since a page tree pdf-lib cannot walk (a `/Kids` that is no
 * array) loads and then throws on the first count.
 */
const read = async (bytes: Uint8Array): Promise<{ count: number; document: PDFDocument } | null> => {
  try {
    const document = await PDFDocument.load(bytes)
    return { count: document.getPageCount(), document }
  } catch {
    return null
  }
}

/** Whether `page` is a page of a file with `count` pages. */
const isPage = (page: number, count: number): boolean => Number.isInteger(page) && page >= 0 && page < count

/**
 * Splits `pages` into runs that name no page twice, in order. One `copyPages`
 * call copies the objects two pages share (an annotation, a resource) once, so
 * a page taken twice in one call would have the same annotation objects on both
 * copies, which a PDF may not have. Each run is its own call, with objects of
 * its own.
 */
const runsOf = (pages: Array<number>): Array<Array<number>> => {
  const runs: Array<Array<number>> = []
  let run = new Set<number>()
  for (const page of pages) {
    if (run.has(page)) {
      runs.push([...run])
      run = new Set()
    }
    run.add(page)
  }
  runs.push([...run])
  return runs
}

/**
 * Copies the pages `sources` name, entry by entry and in the order given, into
 * one new PDF.
 *
 * A file is read once per call, however many entries hold its `bytes` (the same
 * `Uint8Array`, not an equal one), so a caller can interleave the pages of two
 * files by naming each more than once.
 * An entry with no pages is not read. An entry whose file cannot be read adds
 * nothing, and its index goes in `skipped`, once for each entry. The same page
 * may be taken twice, and each copy has its own annotations. A page the file does not have is passed over without a
 * word, as React does. A file that reads but fails while it is copied rejects
 * the merge, and so does `save`.
 *
 * pdf-lib saves a document with no pages as a one-page blank file, which would
 * offer a download of nothing, so when no page was taken `pdf` is empty and
 * `pageCount` is 0.
 */
export const merge = async (sources: ArrayLike<Source>): Promise<Merged> => {
  const merged = await PDFDocument.create()
  const seen = new Map<Uint8Array, Awaited<ReturnType<typeof read>>>()
  const skipped: Array<number> = []

  for (let index = 0; index < sources.length; index++) {
    const { bytes, pages } = sources[index] as Source
    if (pages.length === 0) continue
    if (!seen.has(bytes)) seen.set(bytes, await read(bytes))
    const file = seen.get(bytes)
    if (!file) {
      skipped.push(index)
      continue
    }
    const { count, document } = file
    const wanted = Array.from(pages).filter((page) => isPage(page, count))
    for (const run of wanted.length === 0 ? [] : runsOf(wanted)) {
      for (const page of await merged.copyPages(document, run)) merged.addPage(page)
    }
  }

  const pageCount = merged.getPageCount()
  if (pageCount === 0) return { pageCount, pdf: new Uint8Array(0), skipped }
  return { pageCount, pdf: await merged.save(), skipped }
}
