/**
 * @vitest-environment jsdom
 */
import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { useToast } from '@/hooks'

// A stand-in for Monaco: the real editor needs a CDN script and a web worker.
// The fake TypeScript editor mounts when `mocks.mountEditor` is true and hands
// back a model whose emit output the test controls; the fake JavaScript editor
// shows its `value` in a <pre>.
const mocks = vi.hoisted(() => ({
  emit: vi.fn(),
  fireChange: { current: undefined as undefined | (() => void) },
  loaderInit: vi.fn(),
  mountEditor: { current: true },
}))

vi.mock('@monaco-editor/react', async () => {
  const React = await import('react')
  const model = { uri: { toString: () => 'file:///main.tsx' } }
  const editor = { getModel: () => model }
  const worker = async () => ({ getEmitOutput: mocks.emit })
  const monaco = {
    MarkerSeverity: { Error: 8, Warning: 4 },
    languages: {
      typescript: {
        JsxEmit: { ReactJSX: 4 },
        ModuleKind: { ESNext: 99 },
        ModuleResolutionKind: { NodeJs: 2 },
        ScriptTarget: { ESNext: 99 },
        getTypeScriptWorker: async () => worker,
        typescriptDefaults: { setCompilerOptions: () => {} },
      },
    },
  }
  const Editor = ({
    beforeMount,
    defaultLanguage,
    loading,
    onChange,
    onMount,
    value,
  }: {
    beforeMount?: (m: unknown) => void
    defaultLanguage: string
    loading?: React.ReactNode
    onChange?: () => void
    onMount?: (e: unknown, m: unknown) => void
    value?: string
  }) => {
    const isSource = defaultLanguage === 'typescript'
    const [mounted, setMounted] = React.useState(false)
    React.useEffect(() => {
      if (!mocks.mountEditor.current) return
      if (isSource) {
        beforeMount?.(monaco)
        onMount?.(editor, monaco)
        mocks.fireChange.current = () => onChange?.()
      }
      setMounted(true)
      // eslint-disable-next-line react-hooks/exhaustive-deps -- mount-once stand-in
    }, [])
    if (!mounted) return <div>{loading}</div>
    return isSource ? <div data-testid="ts-editor" /> : <pre data-testid="js-output">{value}</pre>
  }
  return { default: Editor, loader: { init: () => mocks.loaderInit() } }
})

const { TypescriptPlayground } = await import('./TypescriptPlayground')

const errorToasts = () =>
  useToast
    .getState()
    .items.filter((t) => t.type === 'error')
    .map((t) => t.label)

const emitted = (text: string) => ({ outputFiles: [{ text }] })

const flush = async () => {
  await act(async () => {
    await vi.advanceTimersByTimeAsync(0)
  })
}

const typeAndWait = async () => {
  act(() => {
    mocks.fireChange.current?.()
  })
  await act(async () => {
    await vi.advanceTimersByTimeAsync(500)
  })
}

const copyButton = () => screen.getByRole('button', { name: 'Copy JS to clipboard' })

beforeEach(() => {
  vi.useFakeTimers()
  useToast.setState({ items: [] })
  mocks.emit.mockReset().mockResolvedValue(emitted('const a = 1;'))
  mocks.loaderInit.mockReset().mockResolvedValue({})
  mocks.mountEditor.current = true
  mocks.fireChange.current = undefined
})

afterEach(() => {
  vi.useRealTimers()
})

describe('TypescriptPlayground: JavaScript output', () => {
  it('names the copy button "Copy JS to clipboard"', async () => {
    render(<TypescriptPlayground autoOpen />)
    await flush()

    expect(copyButton()).toBeEnabled()
    expect(screen.queryByRole('button', { name: /Copy Copy/ })).toBeNull()
  })

  it('keeps the last output visible while a recompute runs and disables Copy until it lands', async () => {
    render(<TypescriptPlayground autoOpen />)
    await flush()
    expect(screen.getByTestId('js-output')).toHaveTextContent('const a = 1;')

    let settle!: (v: ReturnType<typeof emitted>) => void
    mocks.emit.mockReturnValueOnce(new Promise((resolve) => (settle = resolve)))
    await typeAndWait()

    expect(screen.getByTestId('js-output')).toHaveTextContent('const a = 1;')
    expect(copyButton()).toBeDisabled()

    await act(async () => {
      settle(emitted('const b = 2;'))
    })
    expect(screen.getByTestId('js-output')).toHaveTextContent('const b = 2;')
    expect(copyButton()).toBeEnabled()
  })

  it('disables Copy from the keystroke, before the debounced recompute has even started', async () => {
    render(<TypescriptPlayground autoOpen />)
    await flush()
    expect(copyButton()).toBeEnabled()

    act(() => {
      mocks.fireChange.current?.()
    })

    expect(copyButton()).toBeDisabled()
    expect(screen.getByTestId('js-output')).toHaveTextContent('const a = 1;')
  })

  it('clears the output and toasts when the emit fails, so no stale JS is offered', async () => {
    render(<TypescriptPlayground autoOpen />)
    await flush()
    expect(screen.getByTestId('js-output')).toHaveTextContent('const a = 1;')

    mocks.emit.mockRejectedValueOnce(new Error('worker died'))
    await typeAndWait()

    expect(screen.getByTestId('js-output')).toHaveTextContent('')
    expect(copyButton()).toBeDisabled()
    expect(errorToasts()).toEqual(['Failed to transpile TypeScript'])
  })

  it.each(['landed before it closed', 'lands after it closed'])(
    'a reopened dialog never shows the JS of the last opening, when that %s',
    async (when) => {
      render(<TypescriptPlayground />)
      fireEvent.click(screen.getByRole('button', { name: 'Open' }))
      await flush()
      expect(screen.getByTestId('js-output')).toHaveTextContent('const a = 1;')

      let settleLate!: (v: ReturnType<typeof emitted>) => void
      mocks.emit.mockReturnValueOnce(new Promise((resolve) => (settleLate = resolve)))
      await typeAndWait()
      if (when === 'landed before it closed') await act(async () => settleLate(emitted('const edited = 2;')))

      fireEvent.click(screen.getByRole('button', { name: /close/i }))
      await act(async () => {
        await vi.advanceTimersByTimeAsync(1000)
      })
      expect(screen.queryByTestId('js-output')).toBeNull()
      if (when === 'lands after it closed') await act(async () => settleLate(emitted('const edited = 2;')))

      // The sample's own emit is still running: nothing to show or copy yet.
      mocks.emit.mockReturnValueOnce(new Promise(() => {}))
      fireEvent.click(screen.getByRole('button', { name: 'Open' }))
      await flush()
      expect(screen.getByTestId('js-output').textContent).toBe('')
      expect(copyButton()).toBeDisabled()
    },
  )
})

describe('TypescriptPlayground: Monaco cannot load', () => {
  it('says so in one alert instead of loading for ever, and never claims "No errors"', async () => {
    mocks.mountEditor.current = false
    mocks.loaderInit.mockRejectedValue(new Event('error'))
    render(<TypescriptPlayground autoOpen />)
    await flush()

    const alerts = screen.getAllByRole('alert')
    expect(alerts).toHaveLength(1)
    expect(alerts[0]).toHaveTextContent(/editor could not be loaded/i)
    expect(screen.queryByText('Loading editor...')).toBeNull()
    expect(screen.queryByText('No errors')).toBeNull()
  })

  it('shows the normal loading state, and no "No errors", until the editor has mounted', async () => {
    mocks.mountEditor.current = false
    mocks.loaderInit.mockReturnValue(new Promise(() => {}))
    render(<TypescriptPlayground autoOpen />)
    await flush()

    expect(screen.getAllByText('Loading editor...').length).toBeGreaterThan(0)
    expect(screen.queryByRole('alert')).toBeNull()
    expect(screen.queryByText('No errors')).toBeNull()
  })

  it('shows "No errors" once the editor has mounted', async () => {
    render(<TypescriptPlayground autoOpen />)
    await flush()

    expect(screen.getByText('No errors')).toBeInTheDocument()
    expect(screen.queryByRole('alert')).toBeNull()
  })

  it('does not start the CDN fetch for a tool left before the editor module arrived', async () => {
    const { unmount } = render(<TypescriptPlayground autoOpen />)
    expect(mocks.loaderInit).not.toHaveBeenCalled()
    unmount()
    await flush()

    expect(mocks.loaderInit).not.toHaveBeenCalled()
  })

  it('ignores a cancelled load (not a failure)', async () => {
    mocks.mountEditor.current = false
    mocks.loaderInit.mockRejectedValue({ msg: 'operation is manually canceled', type: 'cancelation' })
    render(<TypescriptPlayground autoOpen />)
    await flush()

    expect(screen.queryByRole('alert')).toBeNull()
  })
})

describe('TypescriptPlayground: the Monaco chunk cannot load', () => {
  it('shows the same alert instead of crashing the tree', async () => {
    vi.resetModules()
    vi.doMock('@monaco-editor/react', () => {
      throw new Error('Failed to fetch dynamically imported module')
    })
    const { TypescriptPlayground: Playground } = await import('./TypescriptPlayground')
    render(<Playground autoOpen />)
    await flush()

    expect(screen.getAllByRole('alert')).toHaveLength(1)
    expect(screen.queryByText('No errors')).toBeNull()
    vi.doUnmock('@monaco-editor/react')
  })
})
