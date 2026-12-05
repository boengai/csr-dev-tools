import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { WorkerCallOptions } from '@/types/wasm/worker-bridge'

import { compileHtmlToPdf, compileMarkdownToPdf, PDF_COMPILE_TIMEOUT_MESSAGE, PDF_COMPILE_TIMEOUT_MS } from './pdf'
import { WorkerAbortError } from './worker-bridge'

// The compile path through the worker bridge, which `pdf.dom.spec.ts` skips:
// `MODE === 'test'` compiles in place. A fake bridge stands in for the worker.
const bridgeMock = vi.hoisted(() => ({
  call: vi.fn(),
  cancel: vi.fn(),
  hasPending: vi.fn(() => false),
}))

vi.mock('./worker-bridge', async (importOriginal) => ({
  ...(await importOriginal<typeof import('./worker-bridge')>()),
  createWorkerBridge: () => bridgeMock,
}))

vi.mock('./markdown', () => ({ htmlToMarkdown: vi.fn(async (html: string) => `md:${html}`) }))

const RESULT = { pdf: new Uint8Array([1]), svgs: ['<svg/>'] }

describe('compile through the worker bridge (#350)', () => {
  beforeEach(() => {
    vi.stubEnv('MODE', 'production')
    bridgeMock.call.mockReset().mockResolvedValue(RESULT)
    bridgeMock.cancel.mockReset()
    bridgeMock.hasPending.mockReset().mockReturnValue(false)
    return () => vi.unstubAllEnvs()
  })

  it('gives every compile a time limit', async () => {
    await expect(compileMarkdownToPdf('# a')).resolves.toBe(RESULT)
    expect(bridgeMock.call).toHaveBeenCalledWith(
      { md: '# a' },
      { signal: undefined, timeoutMs: PDF_COMPILE_TIMEOUT_MS },
    )
    expect(PDF_COMPILE_TIMEOUT_MS).toBeGreaterThan(0)
  })

  it('gives the HTML compile the same limit and the caller signal', async () => {
    const { signal } = new AbortController()
    await compileHtmlToPdf('<p>a</p>', { signal })
    expect(bridgeMock.call).toHaveBeenCalledWith({ md: 'md:<p>a</p>' }, { signal, timeoutMs: PDF_COMPILE_TIMEOUT_MS })
  })

  it('passes the pipeline signal so a superseded compile ends its worker', async () => {
    const controller = new AbortController()
    await compileMarkdownToPdf('# a', { signal: controller.signal })
    const options = bridgeMock.call.mock.calls[0]?.[1] as WorkerCallOptions
    expect(options.signal).toBe(controller.signal)
  })

  it('cancels a still-running compile before starting a new one', async () => {
    bridgeMock.hasPending.mockReturnValue(true)
    await compileMarkdownToPdf('# a')
    expect(bridgeMock.cancel).toHaveBeenCalledOnce()
    expect(bridgeMock.cancel.mock.invocationCallOrder[0]).toBeLessThan(
      bridgeMock.call.mock.invocationCallOrder[0] as number,
    )
  })

  it('does not cancel when nothing is running', async () => {
    await compileMarkdownToPdf('# a')
    expect(bridgeMock.cancel).not.toHaveBeenCalled()
  })

  it('turns a timeout into a readable error', async () => {
    bridgeMock.call.mockRejectedValue(new WorkerAbortError('timeout'))
    await expect(compileMarkdownToPdf('# a')).rejects.toThrow(PDF_COMPILE_TIMEOUT_MESSAGE)
  })

  it('lets a cancel through unchanged, so the pipeline can ignore it', async () => {
    const cancelled = new WorkerAbortError('cancel')
    bridgeMock.call.mockRejectedValue(cancelled)
    await expect(compileMarkdownToPdf('# a')).rejects.toBe(cancelled)
  })

  it('lets a compile error through unchanged', async () => {
    bridgeMock.call.mockRejectedValue(new Error('Typst compile failed: x'))
    await expect(compileMarkdownToPdf('# a')).rejects.toThrow('Typst compile failed: x')
  })
})
