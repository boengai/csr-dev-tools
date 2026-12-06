// How Monaco gets its two workers (ADR-0033 §3, and its amendment of 2026-11-29,
// "Monaco under the post-migration CSP"). Monaco asks `MonacoEnvironment.getWorker`
// for each worker, and this is the only way the bridge makes one:
// - never `getWorkerUrl`: from Monaco 0.57 it wraps the URL in a `blob:` worker,
//   which `worker-src 'self'` blocks;
// - never no hook: Monaco 0.55.1 then runs its editor worker on the main thread,
//   and says nothing under a CSP that allows it (a hook that throws is not silent:
//   the throw is logged);
// - never Monaco's own fallback, `new Worker(new URL('ts.worker.js', import.meta.url))`,
//   which `build.ts` strips from the bundle.
// The URLs are the workers' `asset!()` URLs, which only Rust knows: `mount` hands
// them over before the first worker is wanted, since Monaco asks for a worker when
// a feature needs one and not when it loads.

/** The URLs of the two workers' files, which `platform::bridges` holds. */
export type WorkerUrls = { editorWorker: string; tsWorker: string }

let urls: WorkerUrls | undefined

/** Names the two worker files, as `mount` was given them. */
export const setWorkerUrls = (next: WorkerUrls): void => {
  urls = next
}

/**
 * The worker file for the label Monaco asks with: `editorWorkerService` for the
 * editor's own worker, and the language's id for the TypeScript language service.
 */
const urlFor = (label: string, known: WorkerUrls): string | undefined => {
  if (label === 'editorWorkerService') return known.editorWorker
  return label === 'typescript' || label === 'javascript' ? known.tsWorker : undefined
}

const failureListeners = new Set<(label: string) => void>()

/**
 * Calls `listener` with the label of a worker that failed: its script did not
 * load (a 404, a wrong type, a CSP block) or it threw. Monaco reports such an
 * error without ending the requests the worker had, so the bridge ends them.
 * Returns the function that stops the listening.
 */
export const onWorkerFailure = (listener: (label: string) => void): (() => void) => {
  failureListeners.add(listener)
  return () => failureListeners.delete(listener)
}

/**
 * The module worker Monaco asked for. A label the bridge has no file for, a URL
 * from another origin, or no URLs given yet, throw. That is a bridge bug, and it
 * is loud: Monaco logs it, and no worker is made. Monaco then runs its editor
 * worker's work on the main thread (its `EditorWorkerClient` catches the throw), and
 * has no TypeScript worker at all, which the specs and the browser probe would show.
 * A worker that starts and then fails does not do that: it reaches `onWorkerFailure`.
 */
export const getWorker = (_moduleId: string, label: string): Worker => {
  if (urls === undefined) {
    throw new Error(`Monaco asked for its ${label} worker before the bridge was given the workers' URLs`)
  }
  const url = urlFor(label, urls)
  if (url === undefined) throw new Error(`The bridge has no worker for Monaco's "${label}"`)
  if (new URL(url, location.href).origin !== location.origin) {
    throw new Error(`The ${label} worker is at ${url}, which is not the page's origin`)
  }
  const worker = new Worker(url, { type: 'module' })
  worker.addEventListener('error', () => {
    for (const listener of failureListeners) listener(label)
  })
  return worker
}
