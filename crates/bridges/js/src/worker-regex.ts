// The regex worker (ADR-0033 §4, ADR-0040 §4): the entry module the worker bridge
// (`platform::worker`) spawns. It runs the user's pattern off the main thread, so
// that a runaway one is stopped by terminating the worker. The 2000 ms timeout, its
// message and "the latest call wins" are the caller's: a worker that is
// backtracking can do none of them.
//
// The bridge posts `{ id, payload }` and takes `{ id, result }` or `{ id, error }`.
// `onmessage` is set while this module runs, so no early request is lost.
import { answer } from './worker-regex.execute.ts'

self.onmessage = ({ data: { id, payload } }: MessageEvent<{ id: number; payload: string }>) => {
  try {
    self.postMessage({ id, result: answer(payload) })
  } catch (error) {
    self.postMessage({ id, error: error instanceof Error ? error.message : String(error) })
  }
}
