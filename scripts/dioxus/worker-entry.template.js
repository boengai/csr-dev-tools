// The entry module of a Rust worker: build-workers.ts writes it as `entry.js` into the
// worker's folder, with `__WORKER__` the name `wasm-bindgen` gave the glue (ADR-0040 §3).
// The bridge (`platform::worker`) spawns `entry.js` as a module worker and posts
// `{ id, payload }`, a payload being a string or a Uint8Array. Each reply is `{ id, result }`
// (a string or a Uint8Array), `{ id, error }` (a string) or `{ id, progress }` (a number,
// which does not end the call). The worker's one export, `handle(payload, progress)`,
// returns a string or bytes, or throws; it may return a promise of one, for a worker that waits
// on the browser. Requests are run one at a time, in the order they came.
import init, { handle } from './__WORKER__.js'

// `onmessage` is set while this module runs, before the wasm has loaded, so a request posted
// at once is not lost; the first one starts the load.
let loading
/** The load of the wasm, once. A load that fails is forgotten, so the next request tries again. */
const ready = () => {
  loading ??= init().catch((error) => {
    loading = undefined
    throw error
  })
  return loading
}

/** Set by a trap: the wasm may be half-written, so no request after it, queued or not, runs on it. */
let trapped = false

/**
 * What the engine throws and a refusal of `handle` never does: a trap (a panic, or an access out
 * of bounds), or the call stack running out, which V8 and JavaScriptCore throw as a `RangeError`
 * and SpiderMonkey as an `InternalError`. Either unwinds the wasm part-way, with nothing restored,
 * so a later request on it may fail or take the whole tab down.
 */
const isTrap = (error) =>
  error instanceof WebAssembly.RuntimeError || error instanceof RangeError || error?.name === 'InternalError'

const serve = async ({ id, payload }) => {
  try {
    await ready()
    if (trapped) return
    const result = await handle(payload, (progress) => self.postMessage({ id, progress }))
    // The bytes are a copy that only this reply holds, so they move and are not copied again.
    self.postMessage({ id, result }, result instanceof Uint8Array ? [result.buffer] : [])
  } catch (error) {
    if (isTrap(error)) {
      trapped = true
      // The wasm may be half-written. Let it reach the worker's `error` event, which the bridge
      // answers by ending every call in flight and dropping this worker.
      queueMicrotask(() => {
        throw error
      })
      return
    }
    self.postMessage({ id, error: error instanceof Error ? error.message : String(error) })
  }
}

/** The requests so far: the next one waits, so a handler that is waiting is never entered again. */
let queue = Promise.resolve()

self.onmessage = (event) => {
  // `serve` answers every error, so the chain never rejects. A trap inside a handler's promise is
  // thrown from the glue's own microtask and the promise never settles: the `error` event it fires
  // has the bridge drop this worker, queue and all.
  queue = queue.then(() => serve(event.data))
}
