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
// fusedImports); return }`. The groups: the code up to the `catch`, alreadyLoaded, callbackIndex,
// callbackData, initIt, the catch's error, and the three names it logs after the error.
const LOADER = new RegExp(
  String.raw`(let (${NAME})=!1;return async\((${NAME}),(${NAME})\)=>\{` +
    String.raw`if\(await Promise\.all\(${NAME}\.map\(${NAME}=>${NAME}\(\)\)\),!\2\)` +
    String.raw`try\{let ${NAME}=await fetch\(${NAME}\),${NAME}=\((${NAME})\|\|globalThis\.__wasm_split_main_initSync\)\(void 0,void 0\)` +
    String.raw`[\s\S]*?\})catch\((${NAME})\)\{console\.error\("${MESSAGE}",\6,((?:${NAME},){2}${NAME})\);return\}`,
  'g',
)

/**
 * A name for the catch's error that hides none of `read`, the names the patched catch reads. A
 * minifier may give the error any outer name the original catch does not read, initIt's say.
 */
const errorName = (error: string, read: ReadonlyArray<string>): string =>
  read.includes(error) ? errorName(`${error}$`, read) : error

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
    (_, head: string, loaded: string, index: string, data: string, initIt: string, thrown: string, logged: string) => {
      patched += 1
      const error = errorName(thrown, [loaded, index, data, initIt, ...logged.split(',')])
      // The main module is instantiated by now, so initSync returns its exports. A module that
      // loaded has called back already, and its callback must not run twice: it frees its data.
      const initSync = `(${initIt}||globalThis.__wasm_split_main_initSync)(void 0,void 0)`
      return (
        `${head}catch(${error}){console.error("${MESSAGE}",${error},${logged});` +
        `try{!${loaded}&&${index}!==void 0&&${initSync}.__indirect_function_table.get(${index})(${data},!1)}catch{}return}`
      )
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
 * The scripts of `dist/assets` that `dist/index.html` runs, named by a `<script src>` (not a
 * preload, which only fetches), so a stale bundle an older build left behind is never one.
 */
export const scriptsRun = (dist: string): Array<string> => {
  const page = readFileSync(join(dist, 'index.html'), 'utf8')
  // Each `<script src>` value, absolute or relative, names its file after `assets/`.
  const run = new Set(
    [...page.matchAll(/<script\b[^>]*\ssrc\s*=\s*["']?([^"'\s>]+)/gi)].map(
      ([, src]) => /(?:^|\/)assets\/([^/?#]+\.js)(?:[?#]|$)/.exec(src ?? '')?.[1],
    ),
  )
  return readdirSync(join(dist, 'assets')).filter((file) => run.has(file))
}

/**
 * Patches the script in `dist/assets` that holds the split loader, among those the page
 * runs, so a stale bundle can neither take the patch nor fail the build. A build that emits
 * a Tool's module must run exactly one such script. Returns the names of the scripts it patched.
 */
export const patchSplitLoader = (
  dist: string,
  patch: (script: string) => string = reportFailedLoads,
): Array<string> => {
  const assets = join(dist, 'assets')
  const scripts = scriptsRun(dist).filter((file) => readFileSync(join(assets, file), 'utf8').includes(MESSAGE))
  const modules = readdirSync(assets).filter((file) => /^module_\d+_.+\.wasm$/.test(file))
  if (scripts.length > 1 || (modules.length > 0 && scripts.length === 0)) {
    throw new Error(
      `[stamp] the build has ${modules.length} split modules and ${scripts.length} split loaders, not one`,
    )
  }
  for (const file of scripts) {
    const path = join(assets, file)
    writeFileSync(path, patch(readFileSync(path, 'utf8')))
  }
  return scripts
}
