import type { PdfWasm } from '@/types/wasm/ffi'
import type { CompileResultDto, PdfCompileOptions, PdfWorkerRequest } from '@/types/wasm/pdf'
import type { WorkerBridge } from '@/types/wasm/worker-bridge'

import { compileMarkdownToDto } from '../workers/pdf-compile'
import { loadWasm } from './init'
import { htmlToMarkdown } from './markdown'
import { createWorkerBridge, isWorkerAbortError } from './worker-bridge'

export const MAX_HTML_INPUT_BYTES = 256 * 1024
export const MAX_MD_INPUT_BYTES = 256 * 1024

/**
 * Longest a compile may run in the worker. Typst compiles one synchronous wasm
 * call, so only ending the worker stops a job that never returns (#350); the
 * bridge does that when this elapses. Sized for a first compile (wasm download
 * and font setup) of the largest accepted input on a slow device.
 */
export const PDF_COMPILE_TIMEOUT_MS = 60_000
export const PDF_COMPILE_TIMEOUT_MESSAGE = 'PDF compile timed out. Simplify the document and try again.'

/**
 * UTF-8 size of `input`: `String.length` counts UTF-16 units, not bytes.
 * Counted in place, so an input over the limit never gets a second copy of
 * itself in memory before it is refused. A lone surrogate counts as the three
 * bytes of U+FFFD, as `TextEncoder` would write it.
 */
const utf8ByteLength = (input: string): number => {
  let bytes = 0
  for (let i = 0; i < input.length; i++) {
    const unit = input.charCodeAt(i)
    if (unit < 0x80) {
      bytes += 1
    } else if (unit < 0x800) {
      bytes += 2
    } else if (unit >= 0xd800 && unit <= 0xdbff) {
      const next = input.charCodeAt(i + 1)
      if (next >= 0xdc00 && next <= 0xdfff) {
        bytes += 4
        i++
      } else {
        bytes += 3
      }
    } else {
      bytes += 3
    }
  }
  return bytes
}

const createPdfBridge = (): WorkerBridge<PdfWorkerRequest> =>
  createWorkerBridge<PdfWorkerRequest>(
    () => new Worker(new URL('../workers/pdf.worker.ts', import.meta.url), { type: 'module' }),
  )

// One bridge, so one worker, for each Tool: both can be open on the dashboard,
// and ending a compile (a superseded input, a timeout) ends its worker and every
// call pending on it. A worker starts on its Tool's first compile.
const markdownBridge = createPdfBridge()
const htmlBridge = createPdfBridge()

export async function compileMarkdownToPdf(md: string, options: PdfCompileOptions = {}): Promise<CompileResultDto> {
  return compileMarkdownOn(markdownBridge, md, options)
}

async function compileMarkdownOn(
  bridge: WorkerBridge<PdfWorkerRequest>,
  md: string,
  options: PdfCompileOptions,
): Promise<CompileResultDto> {
  if (md.trim().length === 0) {
    return { svgs: [], pdf: new Uint8Array(0) }
  }
  const mdBytes = utf8ByteLength(md)
  if (mdBytes > MAX_MD_INPUT_BYTES) {
    throw new Error(`Input too large (${mdBytes} bytes). Maximum is ${MAX_MD_INPUT_BYTES} bytes.`)
  }

  // Specs run without Web Workers; Vite constant-folds MODE so production
  // bundles drop this branch.
  if (import.meta.env.MODE === 'test') {
    const wasm = await loadWasm<PdfWasm>('pdf')
    return compileMarkdownToDto(wasm, md)
  }

  // A superseded compile ends through its own signal, which the Tool pipeline
  // aborts, and a runaway one through the time limit. Either ends this Tool's
  // worker: the bridge has no narrower way to stop a wasm call.
  try {
    return await bridge.call<CompileResultDto>({ md }, { signal: options.signal, timeoutMs: PDF_COMPILE_TIMEOUT_MS })
  } catch (err) {
    if (isWorkerAbortError(err, 'timeout')) throw new Error(PDF_COMPILE_TIMEOUT_MESSAGE)
    throw err
  }
}

export async function compileHtmlToPdf(html: string, options: PdfCompileOptions = {}): Promise<CompileResultDto> {
  if (html.trim().length === 0) {
    return { svgs: [], pdf: new Uint8Array(0) }
  }
  const htmlBytes = utf8ByteLength(html)
  if (htmlBytes > MAX_HTML_INPUT_BYTES) {
    throw new Error(`Input too large (${htmlBytes} bytes). Maximum is ${MAX_HTML_INPUT_BYTES} bytes.`)
  }
  const md = await htmlToMarkdown(html)
  return compileMarkdownOn(htmlBridge, md, options)
}
