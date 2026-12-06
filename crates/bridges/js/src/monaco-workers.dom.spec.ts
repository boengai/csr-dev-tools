// What `MonacoEnvironment.getWorker` does with each label, and what it refuses,
// with a `Worker` that records its arguments. `monaco.dom.spec.ts` runs the same
// hook under the real Monaco.
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { getWorker, setWorkerUrls } from './monaco-workers.ts'

const made = vi.hoisted(() => ({ calls: [] as Array<[string, unknown]> }))

vi.stubGlobal(
  'Worker',
  class {
    constructor(url: string, options: unknown) {
      made.calls.push([url, options])
    }
    addEventListener() {}
  },
)

const URLS = { editorWorker: '/assets/editor-dxh1.js', tsWorker: '/assets/ts-dxh2.js' }

beforeEach(() => {
  made.calls.length = 0
})

describe('getWorker', () => {
  it('refuses a worker asked for before the bridge was given the URLs, so none falls back to the main thread', () => {
    expect(() => getWorker('workerMain.js', 'editorWorkerService')).toThrow(/before the bridge was given/)
    expect(made.calls).toEqual([])
  })

  it('starts the editor worker for the editor’s own label, as a module worker', () => {
    setWorkerUrls(URLS)
    getWorker('workerMain.js', 'editorWorkerService')
    expect(made.calls).toEqual([[URLS.editorWorker, { type: 'module' }]])
  })

  it('starts the one TypeScript worker for both of the language service’s labels', () => {
    setWorkerUrls(URLS)
    getWorker('workerMain.js', 'typescript')
    getWorker('workerMain.js', 'javascript')
    expect(made.calls).toEqual([
      [URLS.tsWorker, { type: 'module' }],
      [URLS.tsWorker, { type: 'module' }],
    ])
  })

  it('refuses a label it has no file for, as Monaco’s JSON, CSS and HTML workers', () => {
    setWorkerUrls(URLS)
    for (const label of ['json', 'css', 'html', '']) {
      expect(() => getWorker('workerMain.js', label)).toThrow(/no worker/)
    }
    expect(made.calls).toEqual([])
  })

  it('refuses a URL of another origin, as the CSP would', () => {
    setWorkerUrls({ ...URLS, tsWorker: 'https://example.com/ts.js' })
    expect(() => getWorker('workerMain.js', 'typescript')).toThrow(/not the page's origin/)
    expect(made.calls).toEqual([])
  })
})
