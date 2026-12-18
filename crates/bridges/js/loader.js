// The loader shim (ADR-0033 §2), which every Bridge facade loads its bridge
// through. It is bundled into the app's own JavaScript by dx, as the facades'
// wasm-bindgen module. A bridge's URL comes from Rust's asset!().
const modules = new Map()
/** How many imports of each URL have failed. */
const failures = new Map()

/**
 * The bridge module at `url`, imported once. A failed import is dropped, so the
 * next call tries again, under a new query: some browsers, Firefox before 155
 * among them (Mozilla bug 2055211), keep a failed fetch under its URL and do
 * not ask the server again. An asset!() URL has no query of its own, and names
 * the same file with one added.
 */
export const load = (url) => {
  const cached = modules.get(url)
  if (cached) return cached
  const failed = failures.get(url) ?? 0
  const request = failed ? `${url}?retry=${failed}` : url
  const module = import(request)
  modules.set(url, module)
  module.catch(() => {
    modules.delete(url)
    failures.set(url, failed + 1)
  })
  return module
}

/**
 * Starts the downloads a bridge will need, for a user who has just shown they
 * will use it: the module at `url` is imported (so `load` finds it), and each
 * of `files`, such as the bridge's worker script, is fetched, so that the
 * worker's own request is answered from the HTTP cache. Nothing waits for them,
 * and a download that fails is dropped: `load` asks again when it is needed.
 */
export const warm = (url, ...files) => {
  load(url).catch(() => {})
  for (const file of files) fetch(file).catch(() => {})
}
