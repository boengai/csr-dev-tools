// Makes dx's split-module loader report a failed download (issue 371).
//
// dx 0.7.10 bundles wasm-split's `makeLoad` into the app's script. When a
// module's fetch or instantiation fails, its `catch` logs the error and returns
// without calling the loader's callback, so the Rust side (`LazyLoader::load`)
// never settles and a Tool would show its loading indicator forever. React's
// `lazy()` on `main` rejects at once instead, and the page shows its error.
// After the `catch` logs, this calls the callback with `false`, which
// wasm-splitter already handles: `load` returns `false`.
//
// dx writes the bundle minified, so names differ between builds; the pattern
// reads them from the code around the `catch`. It is pinned to dx =0.7.10: a
// build whose loader no longer matches fails here rather than ship unpatched.
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const MESSAGE = 'Failed to load wasm-split module'
const NAME = String.raw`[\w$]+`

// `let alreadyLoaded = false; return async (callbackIndex, callbackData) => { ... (initIt ||
// globalThis.__wasm_split_main_initSync) ... } catch (e) { console.error(MESSAGE, e, url, deps,
// fusedImports); return }`, up to that `return`.
const LOADER = new RegExp(
  String.raw`(let (${NAME})=!1;return async\((${NAME}),(${NAME})\)=>\{` +
    String.raw`if\(await Promise\.all\(${NAME}\.map\(${NAME}=>${NAME}\(\)\)\),!\2\)` +
    String.raw`try\{let ${NAME}=await fetch\(${NAME}\),${NAME}=\((${NAME})\|\|globalThis\.__wasm_split_main_initSync\)\(void 0,void 0\)` +
    String.raw`[\s\S]*?\}catch\(${NAME}\)\{console\.error\("${MESSAGE}",(?:${NAME},){3}${NAME}\);)return\}`,
  'g',
)

// A loader this has already patched: its `catch` reports, then returns.
const PATCHED = new RegExp(
  String.raw`console\.error\("${MESSAGE}",(?:${NAME},){3}${NAME}\);try\{!${NAME}&&${NAME}!==void 0&&`,
  'g',
)

/**
 * `script` with each split loader's `catch` calling the callback with `false`.
 * A script patched already is left as it is, since a build may be stamped twice.
 */
export const reportFailedLoads = (script: string): string => {
  const found = script.split(MESSAGE).length - 1
  if (found > 0 && (script.match(PATCHED) ?? []).length === found) return script
  let patched = 0
  const result = script.replace(
    LOADER,
    (_, head: string, loaded: string, index: string, data: string, initIt: string) => {
      patched += 1
      // The main module is instantiated by now, so initSync returns its exports. A module that
      // loaded has called back already, and its callback must not run twice: it frees its data.
      const initSync = `(${initIt}||globalThis.__wasm_split_main_initSync)(void 0,void 0)`
      return `${head}try{!${loaded}&&${index}!==void 0&&${initSync}.__indirect_function_table.get(${index})(${data},!1)}catch{}return}`
    },
  )
  if (patched !== found) {
    throw new Error(
      `[stamp] dx's split loader is not the one this patch knows: ${found} "${MESSAGE}" and ${patched} loaders matched`,
    )
  }
  return result
}

/**
 * Patches the script in `dist/assets` that holds the split loader. A build that
 * emits a Tool's module must hold exactly one such script.
 */
export const patchSplitLoader = (dist: string): void => {
  const assets = join(dist, 'assets')
  const files = readdirSync(assets)
  const scripts = files
    .filter((file) => file.endsWith('.js'))
    .filter((file) => readFileSync(join(assets, file), 'utf8').includes(MESSAGE))
  const modules = files.filter((file) => /^module_\d+_.+\.wasm$/.test(file))
  if (scripts.length > 1 || (modules.length > 0 && scripts.length === 0)) {
    throw new Error(
      `[stamp] the build has ${modules.length} split modules and ${scripts.length} split loaders, not one`,
    )
  }
  for (const file of scripts) {
    const path = join(assets, file)
    writeFileSync(path, reportFailedLoads(readFileSync(path, 'utf8')))
  }
}
