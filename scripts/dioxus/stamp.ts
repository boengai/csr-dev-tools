// Head-stamps a Dioxus build, after dx (crates/gates/scripts/build-dioxus.sh):
// a page for each ported Tool, the home page's head, and `_headers`. A Tool is
// ported when it has a crates/tools/<key> directory (ADR-0035 §6), in the
// checkout this file is in.
// Usage: node scripts/dioxus/stamp.ts <dist-dioxus>
import { registerHooks } from 'node:module'
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

// React's prerender is written for Vite, which resolves an import with no
// extension: it imports `../src/constants/site`. Node does not, so a relative
// import that finds nothing is tried again as `.ts`. The hook has to be in
// place before the stamper is loaded, so that is the import() below.
registerHooks({
  resolve(specifier, context, nextResolve) {
    try {
      return nextResolve(specifier, context)
    } catch (error) {
      const missing = (error as NodeJS.ErrnoException).code === 'ERR_MODULE_NOT_FOUND'
      if (!missing || !/^\.\.?\//.test(specifier)) throw error
      return nextResolve(`${specifier}.ts`, context)
    }
  },
})

const [dist] = process.argv.slice(2)
if (!dist) {
  process.stderr.write('usage: stamp.ts <dist-dioxus>\n')
  process.exit(2)
}

const { shortenImports } = await import('./short-imports.ts')
const { portedKeys, stampBuild } = await import('./stamp-build.ts')
const keys = portedKeys(fileURLToPath(new URL('../..', import.meta.url)))
// Before the stamping, which reads the main module's size and name for each page's early fetch.
shortenImports(resolve(dist))
stampBuild(resolve(dist), keys)
process.stdout.write(`stamped ${dist}: the home page and ${keys.length} Tool pages\n`)
