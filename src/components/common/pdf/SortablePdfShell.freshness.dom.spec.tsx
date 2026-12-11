/**
 * @vitest-environment jsdom
 */
import { act, fireEvent, render, screen } from '@testing-library/react'
import { useLayoutEffect } from 'react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import type { BytesPdfResult } from '@/types'

import { SortablePdfShell } from './SortablePdfShell'

// Runs the real `useToolComputation` (the sibling spec mocks it) so the window
// between an edit and the pipeline noticing it is the real one. See CONTEXT.md
// → "Sortable PDF shell" invariant 4.

// The preview draws with pdf.js; the stub shows which bytes it was given.
vi.mock('./PdfBytesPreview', () => ({
  PdfBytesPreview: ({ bytes }: { bytes: Uint8Array }) => <div data-testid="preview">{bytes.join(',')}</div>,
}))

type Item = { id: string; rev: number }
type Extras = { onePerPage: boolean }

type Deferred = { resolve: (value: BytesPdfResult) => void; reject: (err: unknown) => void; rev: string }

const pdfOf = (...bytes: Array<number>): BytesPdfResult => ({ pdf: new Uint8Array(bytes), pageCount: 1, skipped: [] })

// One entry per committed frame: the revisions the cards show and whether the
// Download button handed out the previous output at that moment.
type Frame = { revs: string; downloadable: boolean }
let frames: Array<Frame> = []
let pending: Array<Deferred> = []
let downloaded: Array<Uint8Array> = []

const downloadButton = () => screen.getByRole('button', { name: /^Download$/i })
const isDownloadable = (): boolean => {
  const button = screen.queryByRole('button', { name: /^Download$/i })
  return button !== null && !button.hasAttribute('disabled') && button.getAttribute('aria-disabled') !== 'true'
}

// A sibling's layout effect runs once the whole tree is committed to the DOM
// and before any passive effect, so it records the frame the user could see.
const FrameProbe = () => {
  useLayoutEffect(() => {
    const revs = [...document.querySelectorAll('[data-rev]')].map((el) => el.getAttribute('data-rev')).join(',')
    frames.push({ revs, downloadable: isDownloadable() })
  })
  return null
}

beforeEach(() => {
  vi.useFakeTimers()
  frames = []
  pending = []
  downloaded = []
  Object.defineProperty(URL, 'createObjectURL', { value: vi.fn(() => 'blob:mock'), configurable: true, writable: true })
  Object.defineProperty(URL, 'revokeObjectURL', { value: vi.fn(), configurable: true, writable: true })
  // The download button hands its Blob to an anchor click; capture the bytes.
  vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => {
    void (blob as Blob).arrayBuffer().then((buf) => downloaded.push(new Uint8Array(buf)))
    return 'blob:mock'
  })
  vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(() => {})
})

afterEach(() => {
  vi.useRealTimers()
  vi.restoreAllMocks()
})

const renderShell = () =>
  render(
    <SortablePdfShell<Item, Extras>
      accept="image/*"
      autoOpen
      compute={(items) =>
        new Promise<BytesPdfResult>((resolve, reject) => {
          pending.push({ reject, resolve, rev: items.map((i) => i.rev).join(',') })
        })
      }
      extensionRe={/\.png$/i}
      filenameSlug="test"
      initialExtras={{ onePerPage: true }}
      onAcceptedFiles={(files, { addItems }) => addItems(files.map((_, idx) => ({ id: `i${idx}`, rev: 1 })))}
      renderCard={(item, { onRemove, update }) => (
        <div data-rev={item.rev} data-testid={`card-${item.id}`}>
          <button onClick={() => update({ rev: item.rev + 1 })} type="button">
            Rotate
          </button>
          <button onClick={onRemove} type="button">
            Remove
          </button>
        </div>
      )}
      renderControls={({ extras, setExtras }) => (
        <button onClick={() => setExtras({ onePerPage: !extras.onePerPage })} type="button">
          Layout
        </button>
      )}
      renderExtraCards={() => <FrameProbe />}
      title="Sortable PDF Test"
      triggers={[{ label: 'Open' }]}
      uploadButtonLabel="Select files"
      uploadInputName="sortable-pdf-test"
    />,
  )

const upload = () => {
  const input = screen.getByLabelText(/Select files/i) as HTMLInputElement
  Object.defineProperty(input, 'files', {
    value: [new File(['a'], 'a.png', { type: 'image/png' })],
    configurable: true,
  })
  fireEvent.change(input)
}

// Lets the debounce fire (compute starts), then settles the call it started.
const settle = async (result: BytesPdfResult) => {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(150)
  })
  const call = pending.pop()
  expect(call).toBeDefined()
  await act(async () => {
    call!.resolve(result)
    await vi.advanceTimersByTimeAsync(0)
  })
}

const loadFirstResult = async () => {
  renderShell()
  upload()
  await settle(pdfOf(1))
  expect(isDownloadable()).toBe(true)
}

describe('SortablePdfShell — Download never hands out the output from before an edit', () => {
  it('is not downloadable in any committed frame after an edit, until its compile ends', async () => {
    await loadFirstResult()
    frames = []

    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))

    // The edit's own commit, the effect that hands the pipeline the new input,
    // and the 150 ms debounce all pass before the compile starts.
    expect(frames.length).toBeGreaterThan(0)
    await act(async () => {
      await vi.advanceTimersByTimeAsync(149)
    })
    expect(isDownloadable()).toBe(false)

    await settle(pdfOf(2))

    // Frames that already show the edit (rev 2) are never downloadable while
    // they still carry the first compile's bytes; the last one is the new output.
    const afterEdit = frames.filter((f) => f.revs === '2')
    expect(afterEdit.length).toBeGreaterThan(1)
    expect(afterEdit.slice(0, -1).every((f) => !f.downloadable)).toBe(true)
    expect(afterEdit.at(-1)!.downloadable).toBe(true)
  })

  it('keeps the preview and the button on screen while the output is out of date', async () => {
    await loadFirstResult()
    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))

    expect(downloadButton()).toBeInTheDocument()
    expect(downloadButton()).toHaveAttribute('aria-disabled', 'true')
    expect(screen.getByTestId('preview')).toHaveTextContent('1')
    await act(async () => {
      await vi.advanceTimersByTimeAsync(150)
    })
    expect(screen.getByTestId('preview')).toHaveTextContent('1')
  })

  it('holds Download back when only an option changes', async () => {
    await loadFirstResult()
    fireEvent.click(screen.getByRole('button', { name: 'Layout' }))

    expect(isDownloadable()).toBe(false)
    await settle(pdfOf(2))
    expect(isDownloadable()).toBe(true)
    expect(screen.getByTestId('preview')).toHaveTextContent('2')
  })

  it('is not downloadable in any committed frame after the last item is removed', async () => {
    await loadFirstResult()
    frames = []

    fireEvent.click(screen.getByRole('button', { name: 'Remove' }))

    // The first frame still carries the old bytes: the pipeline drops them in
    // the effect that follows it.
    expect(frames.length).toBeGreaterThan(1)
    expect(frames.every((f) => f.revs === '' && !f.downloadable)).toBe(true)
    expect(screen.queryByRole('button', { name: /^Download$/i })).toBeNull()
    expect(screen.queryByTestId('preview')).toBeNull()
  })

  it('does not download the old bytes when the button is activated mid-compile', async () => {
    await loadFirstResult()
    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    await act(async () => {
      await vi.advanceTimersByTimeAsync(150)
    })

    fireEvent.click(downloadButton())
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0)
    })
    expect(downloaded).toEqual([])

    const call = pending.pop()!
    await act(async () => {
      call.resolve(pdfOf(2))
      await vi.advanceTimersByTimeAsync(0)
    })
    fireEvent.click(downloadButton())
    await act(async () => {
      await vi.advanceTimersByTimeAsync(0)
    })
    expect(downloaded).toEqual([new Uint8Array([2])])
  })

  it('keeps keyboard focus on the button when it turns unavailable', async () => {
    await loadFirstResult()
    downloadButton().focus()
    expect(downloadButton()).toHaveFocus()

    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    expect(isDownloadable()).toBe(false)
    expect(downloadButton()).toHaveFocus()
  })

  it('is downloadable again after a compile that a newer edit superseded', async () => {
    await loadFirstResult()

    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    await act(async () => {
      await vi.advanceTimersByTimeAsync(150)
    })
    // Second edit lands while the first edit's compile is still running.
    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    await act(async () => {
      await vi.advanceTimersByTimeAsync(149)
    })
    expect(isDownloadable()).toBe(false)

    // The superseded compile settles late; its result is dropped.
    const superseded = pending.shift()!
    await act(async () => {
      superseded.resolve(pdfOf(9))
      await vi.advanceTimersByTimeAsync(1)
    })
    expect(isDownloadable()).toBe(false)

    await settle(pdfOf(3))
    expect(isDownloadable()).toBe(true)
  })

  it('stays unavailable while a compile fails, and recovers after the next edit compiles', async () => {
    await loadFirstResult()
    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    await act(async () => {
      await vi.advanceTimersByTimeAsync(150)
    })
    await act(async () => {
      pending.pop()!.reject(new Error('boom'))
      await vi.advanceTimersByTimeAsync(0)
    })
    expect(screen.getByRole('alert')).toHaveTextContent('boom')
    expect(screen.queryByRole('button', { name: /^Download$/i })).toBeNull()

    fireEvent.click(screen.getByRole('button', { name: 'Rotate' }))
    await settle(pdfOf(4))
    expect(isDownloadable()).toBe(true)
  })
})
