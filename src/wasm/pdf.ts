import type { PdfWasm } from '@/types/wasm/ffi'
import type { CompileResultDto, PdfWorkerRequest } from '@/types/wasm/pdf'

import { compileMarkdownToDto } from '../workers/pdf-compile'
import { loadWasm } from './init'
import { htmlToMarkdown } from './markdown'
import { createWorkerBridge } from './worker-bridge'

export const MAX_HTML_INPUT_BYTES = 256 * 1024
export const MAX_MD_INPUT_BYTES = 256 * 1024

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

const bridge = createWorkerBridge<PdfWorkerRequest>(
  () => new Worker(new URL('../workers/pdf.worker.ts', import.meta.url), { type: 'module' }),
)

export async function compileMarkdownToPdf(md: string): Promise<CompileResultDto> {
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

  return bridge.call<CompileResultDto>({ md })
}

export async function compileHtmlToPdf(html: string): Promise<CompileResultDto> {
  if (html.trim().length === 0) {
    return { svgs: [], pdf: new Uint8Array(0) }
  }
  const htmlBytes = utf8ByteLength(html)
  if (htmlBytes > MAX_HTML_INPUT_BYTES) {
    throw new Error(`Input too large (${htmlBytes} bytes). Maximum is ${MAX_HTML_INPUT_BYTES} bytes.`)
  }
  const md = await htmlToMarkdown(html)
  return compileMarkdownToPdf(md)
}
