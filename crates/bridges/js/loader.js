// The loader shim (ADR-0033 §2), which every Bridge facade loads its bridge
// through. It is bundled into the app's own JavaScript by dx, as the facades'
// wasm-bindgen module. A bridge's URL comes from Rust's asset!().
const modules = new Map()

/**
 * The bridge module at `url`, imported once. A failed import is dropped, so the
 * next call tries again.
 */
export const load = (url) => {
  const cached = modules.get(url)
  if (cached) return cached
  const module = import(url)
  modules.set(url, module)
  module.catch(() => modules.delete(url))
  return module
}
