// The Monaco bridge with the real Monaco, in jsdom, and a `Worker` that records
// how it was started. jsdom has no workers, so the language service never answers
// (what it says is checked in a browser, and `emit` with it); what jsdom does show is
// which workers Monaco asks for, from which URLs, and when they stop. ADR-0033's
// amendment of 2026-11-29 asks the bridge's own test for this, since the CSP check
// alone passes Monaco 0.55.1 with no `getWorker` at all: its editor worker then
// falls back to the main thread without a word.
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'

type Started = { fail: () => void; options: unknown; terminated: boolean; url: string }

const world = vi.hoisted(() => {
  const started: Array<{ fail: () => void; options: unknown; terminated: boolean; url: string }> = []
  class RecordingWorker {
    onmessage = null
    onerror = null
    #entry: { fail: () => void; options: unknown; terminated: boolean; url: string }
    readonly #errors: Array<(event: Event) => void> = []
    constructor(url: string | URL, options?: unknown) {
      this.#entry = {
        // The bridge's listener is the first, added before Monaco gets the worker. Monaco's own
        // reports an error by throwing it in a timer, which would fail the run, so it is not called.
        fail: () => this.#errors[0]?.(new Event('error')),
        options,
        terminated: false,
        url: String(url),
      }
      started.push(this.#entry)
    }
    addEventListener(type: string, listener: (event: Event) => void) {
      if (type === 'error') this.#errors.push(listener)
    }
    postMessage() {}
    removeEventListener() {}
    terminate() {
      this.#entry.terminated = true
    }
  }
  const view = globalThis as unknown as Record<string, unknown>
  view.Worker = RecordingWorker
  view.ResizeObserver = class {
    disconnect() {}
    observe() {}
    unobserve() {}
  }
  const query = (media: string) => ({
    addEventListener() {},
    addListener() {},
    dispatchEvent: () => false,
    matches: false,
    media,
    onchange: null,
    removeEventListener() {},
    removeListener() {},
  })
  view.matchMedia = query
  // Monaco asks the document what the clipboard may do while its modules evaluate.
  Object.assign(document, { queryCommandSupported: () => false })
  // And a 2D canvas, for the pixel ratio and for text it measures: every method does nothing.
  const context = new Proxy(
    {},
    { get: (_target, name) => (name === 'measureText' ? () => ({ width: 8 }) : () => undefined) },
  )
  HTMLCanvasElement.prototype.getContext = (() => context) as unknown as HTMLCanvasElement['getContext']
  Object.defineProperty(globalThis.window, 'matchMedia', { value: query, writable: true })
  return { started }
})

const URLS = {
  editorWorker: '/assets/bridge-monaco.editor.worker-dxhaaaa.js',
  stylesheet: '/assets/bridge-monaco-dxhbbbb.css',
  tsWorker: '/assets/bridge-monaco.ts.worker-dxhcccc.js',
}

type Environment = { getWorker: (id: string, label: string) => Worker; getWorkerUrl?: unknown; globalAPI?: boolean }
const environment = () => (globalThis as unknown as { MonacoEnvironment: Environment }).MonacoEnvironment

/** The labels Monaco asked `getWorker` for, by wrapping the bridge's own hook. */
const labels: Array<string> = []

let bridge: typeof import('./monaco.ts')

// The import loads the whole of Monaco: seconds on an idle core, and more than the
// 10 s a hook gets by default on a loaded CI runner. Only this hook waits longer.
beforeAll(async () => {
  bridge = await import('./monaco.ts')
  const real = environment().getWorker
  environment().getWorker = (id, label) => {
    labels.push(label)
    return real(id, label)
  }
}, 60_000)

/** Mounts a playground. The stylesheet never loads in jsdom, so the test says it did. */
const mount = async (markers: Array<unknown> = []) => {
  document.body.innerHTML = '<div id="ts" style="height: 300px"></div><div id="js" style="height: 300px"></div>'
  const mounting = bridge.mount(
    URLS,
    { doc: 'const x: number = "a"', jsParentId: 'js', theme: 'dark', tsParentId: 'ts' },
    () => undefined,
    (list) => markers.push(list),
  )
  await vi.waitFor(() => expect(document.querySelector('link[rel=stylesheet]')).not.toBeNull())
  document.querySelector('link[rel=stylesheet]')?.dispatchEvent(new Event('load'))
  return mounting
}

/** The workers started from `url` and not stopped. */
const running = (url?: string): Array<Started> =>
  world.started.filter((worker) => !worker.terminated && (url === undefined || worker.url === url))

afterEach(() => {
  labels.length = 0
  world.started.length = 0
})

describe('the Monaco bridge’s workers', () => {
  it('sets MonacoEnvironment before Monaco runs: globalAPI, a getWorker hook and no getWorkerUrl', () => {
    expect(environment().globalAPI).toBe(true)
    expect(typeof environment().getWorker).toBe('function')
    expect(environment().getWorkerUrl).toBeUndefined()
    // `globalAPI` is read while Monaco's modules evaluate, so `window.monaco` is the proof of the order.
    expect((globalThis as unknown as { monaco?: { editor?: unknown } }).monaco?.editor).toBeDefined()
  })

  // The file's first mount: Monaco loads its TypeScript mode for it, which on a loaded runner
  // takes longer than `waitFor`'s 1 s and can pass a test's 5 s. Only this test waits longer.
  it('starts one editor worker and one ts.worker, same-origin module workers from their asset URLs', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2), { timeout: 30_000 })

    const [editor] = running(URLS.editorWorker)
    const [typescript] = running(URLS.tsWorker)
    expect(running(URLS.editorWorker)).toHaveLength(1)
    expect(running(URLS.tsWorker)).toHaveLength(1)
    for (const worker of [editor, typescript]) {
      expect(worker?.options).toEqual({ type: 'module' })
      expect(new URL(worker?.url ?? '', location.href).origin).toBe(location.origin)
    }
    expect(labels.toSorted()).toEqual(['editorWorkerService', 'typescript'])
    playground.dispose()
  }, 60_000)

  it('starts no second ts.worker for the read-only output pane', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    playground.setOutput('const x = "a";\n')
    await new Promise((resolve) => setTimeout(resolve, 300))

    expect(running(URLS.tsWorker)).toHaveLength(1)
    expect(labels).not.toContain('javascript')
    playground.dispose()
  })

  it('stops the workers when the last playground is disposed, and starts new ones for the next', async () => {
    const first = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))

    first.dispose()
    first.dispose()
    await vi.waitFor(() => expect(running()).toEqual([]))

    const again = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    expect(running(URLS.editorWorker)).toHaveLength(1)
    expect(running(URLS.tsWorker)).toHaveLength(1)
    again.dispose()
    await vi.waitFor(() => expect(running()).toEqual([]))
  })

  it('refuses an emit after the playground is closed, and starts no worker for it', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    playground.dispose()
    await vi.waitFor(() => expect(running()).toEqual([]))

    await expect(playground.emit()).rejects.toThrow('The playground is closed')
    await new Promise((resolve) => setTimeout(resolve, 100))
    expect(running()).toEqual([])
  })

  it('ends an emit that waits when the playground closes, so nothing hangs', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    const waiting = playground.emit()
    playground.dispose()
    await expect(waiting).rejects.toThrow('The playground is closed')
  })

  it('ends an emit that waits when a worker fails to start, as a missing worker file does', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    const waiting = playground.emit()
    running(URLS.tsWorker)[0]?.fail()
    await expect(waiting).rejects.toThrow("Monaco's typescript worker failed")
    playground.dispose()
  })

  it('takes down the models Monaco made too, so a peeked library file does not keep a worker', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    const monaco = (
      globalThis as unknown as {
        monaco: {
          Uri: { parse: (uri: string) => unknown }
          editor: {
            createModel: (text: string, language: string, uri: unknown) => unknown
            getModels: () => Array<unknown>
          }
        }
      }
    ).monaco
    monaco.editor.createModel('declare const a: 1', 'typescript', monaco.Uri.parse('ts:lib.peeked.d.ts'))
    expect(monaco.editor.getModels()).toHaveLength(3)

    playground.dispose()
    expect(monaco.editor.getModels()).toEqual([])
    await vi.waitFor(() => expect(running()).toEqual([]))
  })

  it('ends a mount taken back before its editors are made, and makes none', async () => {
    const cancel = { cancelled: false }
    const taken = bridge.mount(
      URLS,
      { doc: 'const a = 1', jsParentId: 'js', theme: 'light', tsParentId: 'ts' },
      () => undefined,
      () => undefined,
      cancel,
    )
    cancel.cancelled = true
    await expect(taken).rejects.toThrow('The mount was cancelled')
    expect(document.querySelector('.monaco-editor')).toBeNull()
    expect(running()).toEqual([])
  })

  it('keeps a pending emit when only the editor worker fails', async () => {
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    const waiting = playground.emit()
    const outcome = vi.fn()
    waiting.then(outcome, outcome)
    running(URLS.editorWorker)[0]?.fail()
    await new Promise((resolve) => setTimeout(resolve, 50))
    expect(outcome).not.toHaveBeenCalled()
    playground.dispose()
    await expect(waiting).rejects.toThrow('The playground is closed')
  })

  it('leaves the models it did not make, and those an editor of someone else shows, when it closes', async () => {
    const monaco = (
      globalThis as unknown as {
        monaco: {
          editor: {
            create: (parent: HTMLElement, options: unknown) => { dispose: () => void }
            createModel: (
              text: string,
              language: string,
            ) => { dispose: () => void; getValue: () => string; isDisposed: () => boolean }
          }
        }
      }
    ).monaco
    const before = monaco.editor.createModel('const before = 1', 'typescript')
    const playground = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    const shown = monaco.editor.createModel('const shown = 2', 'typescript')
    document.body.insertAdjacentHTML('beforeend', '<div id="theirs"></div>')
    const theirs = monaco.editor.create(document.getElementById('theirs') as HTMLElement, { model: shown })
    const stray = monaco.editor.createModel('const stray = 3', 'typescript')

    playground.dispose()

    expect(before.isDisposed()).toBe(false)
    expect(shown.isDisposed()).toBe(false)
    expect(shown.getValue()).toBe('const shown = 2')
    expect(stray.isDisposed()).toBe(true)
    theirs.dispose()
    shown.dispose()
    before.dispose()
  })

  it('keeps the workers while one of two playgrounds is mounted', async () => {
    const first = await mount()
    await vi.waitFor(() => expect(running()).toHaveLength(2))
    document.body.insertAdjacentHTML('beforeend', '<div id="ts2"></div><div id="js2"></div>')
    const second = await bridge.mount(
      URLS,
      { doc: '', jsParentId: 'js2', theme: 'dark', tsParentId: 'ts2' },
      () => undefined,
      () => undefined,
    )

    // A second playground leaves the running language service alone: no worker was stopped or started.
    expect(world.started).toHaveLength(2)
    expect(running()).toHaveLength(2)
    first.dispose()
    await new Promise((resolve) => setTimeout(resolve, 300))
    expect(running()).toHaveLength(2)

    second.dispose()
    await vi.waitFor(() => expect(running()).toEqual([]))
  })
})
