// Head-stamps a Dioxus build, after dx (crates/gates/scripts/build-dioxus.sh):
// a page for each ported Tool, the home page's head, and `_headers`. A Tool is
// ported when it has a crates/tools/<key> directory (ADR-0035 §6), in the
// checkout this file is in.
// Usage: node scripts/dioxus/stamp.ts <dist-dioxus>
import { resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

import { shortenImports } from './short-imports.ts'
import { portedKeys, stampBuild } from './stamp-build.ts'

const [dist] = process.argv.slice(2)
if (!dist) {
  process.stderr.write('usage: stamp.ts <dist-dioxus>\n')
  process.exit(2)
}

const keys = portedKeys(fileURLToPath(new URL('../..', import.meta.url)))
// Before the stamping, which reads the main module's size and name for each page's early fetch.
shortenImports(resolve(dist))
stampBuild(resolve(dist), keys)
process.stdout.write(`stamped ${dist}: the home page and ${keys.length} Tool pages\n`)
