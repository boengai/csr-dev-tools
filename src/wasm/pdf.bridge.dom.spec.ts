import { beforeEach, describe, expect, it, vi } from 'vitest'

import type { WorkerCallOptions } from '@/types/wasm/worker-bridge'

import { compileHtmlToPdf, compileMarkdownToPdf, PDF_COMPILE_TIMEOUT_MESSAGE, PDF_COMPILE_TIMEOUT_MS } from './pdf'
import { WorkerAbortError } from './worker-bridge'

// The compile path through the worker bridge, which `pdf.dom.spec.ts` skips:
// `MODE === 'test'` compiles in place. A fake bridge stands in for the worker.
// Markdown to PDF's bridge is created first, HTML to PDF's second.
const { bridgeMock, htmlBridgeMock, created } = vi.hoisted(() => {
  const fake = () => ({ call: vi.fn(), cancel: vi.fn(), hasPending: vi.fn(() => false) })
  return { bridgeMock: fake(), created: [] as Array<unknown>, htmlBridgeMock: fake() }
})

vi.mock('./worker-bridge', async (importOriginal) => ({
  ...(await importOriginal<typeof import('./worker-bridge')>()),
  createWorkerBridge: () => {
    const bridge = created.length === 0 ? bridgeMock : htmlBridgeMock
    created.push(bridge)
    return bridge
  },
}))

vi.mock('./markdown', () => ({ htmlToMarkdown: vi.fn(async (html: string) => `md:${html}`) }))

const RESULT = { pdf: new Uint8Array([1]), svgs: ['<svg/>'] }

describe('compile through the worker bridge (#350)', () => {
  beforeEach(() => {
    vi.stubEnv('MODE', 'production')
    bridgeMock.call.mockReset().mockResolvedValue(RESULT)
    htmlBridgeMock.call.mockReset().mockResolvedValue(RESULT)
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
    expect(htmlBridgeMock.call).toHaveBeenCalledWith(
      { md: 'md:<p>a</p>' },
      { signal, timeoutMs: PDF_COMPILE_TIMEOUT_MS },
    )
  })

  it('compiles each Tool on its own worker, so one ending its compile leaves the other running', async () => {
    // Both Tools can be open on the dashboard; an abort or timeout ends a
    // bridge's worker and every call pending on it.
    expect(created).toEqual([bridgeMock, htmlBridgeMock])
    await compileMarkdownToPdf('# a')
    await compileHtmlToPdf('<p>b</p>')
    expect(bridgeMock.call).toHaveBeenCalledTimes(1)
    expect(htmlBridgeMock.call).toHaveBeenCalledTimes(1)
    expect(bridgeMock.call).toHaveBeenCalledWith({ md: '# a' }, expect.anything())
    expect(htmlBridgeMock.call).toHaveBeenCalledWith({ md: 'md:<p>b</p>' }, expect.anything())
  })

  it('passes the pipeline signal so a superseded compile ends its worker', async () => {
    const controller = new AbortController()
    await compileMarkdownToPdf('# a', { signal: controller.signal })
    const options = bridgeMock.call.mock.calls[0]?.[1] as WorkerCallOptions
    expect(options.signal).toBe(controller.signal)
  })

  it('leaves a running compile to its own signal, not cancelling it for a new one', async () => {
    // Markdown to PDF and HTML to PDF share this bridge: a compile in one must
    // not end the other's. Within one Tool the pipeline aborts the superseded
    // compile's signal, which ends its worker.
    bridgeMock.hasPending.mockReturnValue(true)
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
