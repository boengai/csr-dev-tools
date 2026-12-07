import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { renderWorkerEntry } from './build-workers.ts'

/** What the entry reads of a worker's global scope, and what the test's wasm module does. */
type Scope = {
  onmessage?: (event: { data: unknown }) => void
  postMessage: (message: unknown, transfer?: Array<unknown>) => void
}
type Stub = {
  handle: (payload: unknown, progress: (value: number) => void) => unknown
  init: () => Promise<void>
}

let dir = ''
let posted: Array<{ message: Record<string, unknown>; transfer?: Array<unknown> }> = []
let scope: Scope
let counter = 0

beforeEach(() => {
  dir = mkdtempSync(join(tmpdir(), 'worker-entry-'))
  posted = []
  scope = { postMessage: (message, transfer) => posted.push({ message: message as Record<string, unknown>, transfer }) }
  vi.stubGlobal('self', scope)
})
afterEach(() => {
  vi.unstubAllGlobals()
  rmSync(dir, { force: true, recursive: true })
})

/**
 * Loads the entry the build writes for a worker named `probe`, over a glue module that is the
 * test's `stub`. Each load is a new module, so no test sees another's `loading`.
 */
const load = async (stub: Stub): Promise<void> => {
  const folder = join(dir, String(counter++))
  mkdirSync(folder)
  ;(globalThis as { __entryStub?: Stub }).__entryStub = stub
  writeFileSync(
    join(folder, 'probe.js'),
    'const stub = () => globalThis.__entryStub\nexport default () => stub().init()\nexport const handle = (...args) => stub().handle(...args)\n',
  )
  const template = readFileSync(join(import.meta.dirname, 'worker-entry.template.js'), 'utf8')
  writeFileSync(join(folder, 'entry.js'), renderWorkerEntry(template, 'probe'))
  await import(pathToFileURL(join(folder, 'entry.js')).href)
}
const send = async (id: number, payload: unknown) => {
  scope.onmessage?.({ data: { id, payload } })
  await vi.waitFor(() => expect(posted.some(({ message }) => message.id === id && !('progress' in message))).toBe(true))
}
const replies = (id: number) => posted.filter(({ message }) => message.id === id).map(({ message }) => message)

describe('the entry of a Rust worker', () => {
  it('sets onmessage while it loads, before the wasm has', async () => {
    const init = vi.fn(() => new Promise<void>(() => {}))
    await load({ handle: () => '', init })
    expect(scope.onmessage).toBeTypeOf('function')
    expect(init).not.toHaveBeenCalled()
  })

  it('loads the wasm on the first request, once, and answers each request by its id', async () => {
    const init = vi.fn(async () => {})
    await load({ handle: (payload) => `echo ${String(payload)}`, init })
    scope.onmessage?.({ data: { id: 1, payload: 'a' } })
    await send(2, 'b')
    await vi.waitFor(() => expect(replies(1)).toEqual([{ id: 1, result: 'echo a' }]))
    expect(replies(2)).toEqual([{ id: 2, result: 'echo b' }])
    expect(init).toHaveBeenCalledTimes(1)
  })

  it('sends what handle reports as progress, which ends nothing, before its result', async () => {
    await load({
      handle: (_payload, progress) => {
        progress(0)
        progress(0.5)
        return 'done'
      },
      init: async () => {},
    })
    await send(7, 'x')
    expect(replies(7)).toEqual([
      { id: 7, progress: 0 },
      { id: 7, progress: 0.5 },
      { id: 7, result: 'done' },
    ])
  })

  it('moves the buffer of a bytes result and copies nothing else', async () => {
    const bytes = new Uint8Array([1, 2, 3])
    await load({ handle: (payload) => (payload === 'bytes' ? bytes : 'text'), init: async () => {} })
    await send(1, 'bytes')
    await send(2, 'text')
    expect(posted.find(({ message }) => message.id === 1)?.transfer).toEqual([bytes.buffer])
    expect(posted.find(({ message }) => message.id === 2)?.transfer).toEqual([])
  })

  it('answers a thrown error with its message, or the text of what was thrown', async () => {
    await load({
      handle: (payload) => {
        if (payload === 'error') throw new Error('Cost must be between 4 and 31')
        throw 'plain' // oxlint-disable-line no-throw-literal
      },
      init: async () => {},
    })
    await send(1, 'error')
    await send(2, 'other')
    expect(replies(1)).toEqual([{ error: 'Cost must be between 4 and 31', id: 1 }])
    expect(replies(2)).toEqual([{ error: 'plain', id: 2 }])
  })

  it('forgets a load that failed, so the next request loads again', async () => {
    const init = vi.fn<Stub['init']>().mockRejectedValueOnce(new Error('offline')).mockResolvedValue(undefined)
    await load({ handle: () => 'ok', init })
    await send(1, 'a')
    await send(2, 'b')
    expect(replies(1)).toEqual([{ error: 'offline', id: 1 }])
    expect(replies(2)).toEqual([{ id: 2, result: 'ok' }])
    expect(init).toHaveBeenCalledTimes(2)
  })

  it('lets a panic out of the worker and answers nothing, so the bridge drops it', async () => {
    const escaped: Array<unknown> = []
    // A microtask that throws is an uncaught error of the worker, which the page sees as `error`.
    vi.stubGlobal('queueMicrotask', (callback: () => void) => {
      try {
        callback()
      } catch (error) {
        escaped.push(error)
      }
    })
    const { RuntimeError } = (globalThis as unknown as { WebAssembly: { RuntimeError: ErrorConstructor } }).WebAssembly
    const trap = new RuntimeError('unreachable')
    await load({
      handle: () => {
        throw trap
      },
      init: async () => {},
    })
    scope.onmessage?.({ data: { id: 1, payload: 'x' } })
    await vi.waitFor(() => expect(escaped).toEqual([trap]))
    expect(posted).toEqual([])
  })

  // The call stack running out unwinds the wasm part-way too, and it is not a `RuntimeError`:
  // V8 and JavaScriptCore throw a `RangeError`, SpiderMonkey an `InternalError`.
  it.each([
    new RangeError('Maximum call stack size exceeded'),
    Object.assign(new Error('too much recursion'), { name: 'InternalError' }),
  ])('treats $name, the stack running out, as a trap', async (overflow) => {
    const escaped: Array<unknown> = []
    vi.stubGlobal('queueMicrotask', (callback: () => void) => {
      try {
        callback()
      } catch (error) {
        escaped.push(error)
      }
    })
    const handle = vi.fn(() => {
      throw overflow
    })
    await load({ handle, init: async () => {} })
    scope.onmessage?.({ data: { id: 1, payload: 'x' } })
    await vi.waitFor(() => expect(escaped).toEqual([overflow]))
    scope.onmessage?.({ data: { id: 2, payload: 'y' } })
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(handle).toHaveBeenCalledTimes(1)
    expect(posted).toEqual([])
  })

  it('runs no request on the wasm after a trap, queued behind the load or not', async () => {
    vi.stubGlobal('queueMicrotask', () => {})
    const { RuntimeError } = (globalThis as unknown as { WebAssembly: { RuntimeError: ErrorConstructor } }).WebAssembly
    let release = () => {}
    const handle = vi.fn(() => {
      throw new RuntimeError('unreachable')
    })
    const init = vi.fn(() => new Promise<void>((resolve) => (release = resolve)))
    await load({ handle, init })
    scope.onmessage?.({ data: { id: 1, payload: 'x' } })
    scope.onmessage?.({ data: { id: 2, payload: 'y' } })
    // The queue starts a request in a microtask of its own: the load is not asked for yet here.
    await vi.waitFor(() => expect(init).toHaveBeenCalled())
    release()
    await vi.waitFor(() => expect(handle).toHaveBeenCalled())
    scope.onmessage?.({ data: { id: 3, payload: 'z' } })
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(handle).toHaveBeenCalledTimes(1)
    expect(posted).toEqual([])
  })

  it('waits for a handler that answers with a promise, and moves its bytes', async () => {
    const bytes = new Uint8Array([4, 5])
    await load({
      handle: async (payload) => (payload === 'fail' ? Promise.reject(new Error('no model')) : bytes),
      init: async () => {},
    })
    await send(1, 'x')
    await send(2, 'fail')
    expect(replies(1)).toEqual([{ id: 1, result: bytes }])
    expect(posted.find(({ message }) => message.id === 1)?.transfer).toEqual([bytes.buffer])
    expect(replies(2)).toEqual([{ error: 'no model', id: 2 }])
  })

  it('runs one request at a time, in the order they came', async () => {
    const started: Array<unknown> = []
    const finish: Array<() => void> = []
    await load({
      handle: (payload) => {
        started.push(payload)
        return new Promise<string>((resolve) => finish.push(() => resolve(`done ${String(payload)}`)))
      },
      init: async () => {},
    })
    scope.onmessage?.({ data: { id: 1, payload: 'a' } })
    scope.onmessage?.({ data: { id: 2, payload: 'b' } })
    await vi.waitFor(() => expect(started).toEqual(['a']))
    await new Promise((resolve) => setTimeout(resolve, 20))
    expect(started).toEqual(['a'])
    finish[0]?.()
    await vi.waitFor(() => expect(started).toEqual(['a', 'b']))
    finish[1]?.()
    await vi.waitFor(() => expect(replies(2)).toEqual([{ id: 2, result: 'done b' }]))
    expect(replies(1)).toEqual([{ id: 1, result: 'done a' }])
  })

  it('runs the next request after one that failed', async () => {
    const handle = vi.fn<Stub['handle']>().mockRejectedValueOnce(new Error('first')).mockResolvedValue('second')
    await load({ handle, init: async () => {} })
    scope.onmessage?.({ data: { id: 1, payload: 'a' } })
    await send(2, 'b')
    expect(replies(1)).toEqual([{ error: 'first', id: 1 }])
    expect(replies(2)).toEqual([{ id: 2, result: 'second' }])
  })
})
