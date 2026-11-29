// The bridge build (ADR-0033 §3): each bridge of bridges.json becomes one
// self-contained ES module, written where `platform`'s asset!() reads it, and
// not committed. One Vite library build per bridge, so no two can share a
// chunk. The build tooling comes from the repository's root package.json;
// package.json here lists only what a bridge ships.
// Usage: node build.ts [<bridges-package> <outputs>]. The gates' fixture
// (crates/gates/scripts/bridges-fixture.sh) builds a package of its own.
// The outputs directory is emptied first. One other than the default must be
// outside the checkout and the package, and hold nothing but bridge outputs.
import { existsSync, readdirSync, readFileSync, realpathSync, rmSync } from 'node:fs'
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path'

import { build } from 'vite'

type Bridges = Record<string, { entry: string }>

const ASSETS = 'crates/platform/assets/bridges'
const checkout = join(import.meta.dirname, '../../..')
const [packageDir = import.meta.dirname, outputDir = join(checkout, ASSETS)] = process.argv.slice(2)
const root = resolve(packageDir)
const outDir = resolve(outputDir)
const bridges = JSON.parse(readFileSync(join(root, 'bridges.json'), 'utf8')) as Bridges

/** The real path of `path`, through its nearest ancestor that exists. */
const real = (path: string): string =>
  existsSync(path) ? realpathSync.native(path) : join(real(dirname(path)), basename(path))
/** Whether `path` is `dir` or inside it. */
const within = (path: string, dir: string) => {
  const from = relative(dir, path)
  return !isAbsolute(from) && from.split(sep)[0] !== '..'
}

/** Why `outDir` may not be emptied, or undefined when it may. */
const refusal = () => {
  const out = real(outDir)
  // Spelled from the checkout's real path, so a link put there leads nowhere.
  if (within(out, join(real(checkout), ASSETS))) return undefined
  const overlaps = [real(checkout), real(root)].some((dir) => within(out, dir) || within(dir, out))
  if (overlaps) return 'it is, holds, or is inside the checkout or the bridges package'
  const holdsOther =
    existsSync(out) &&
    readdirSync(out, { withFileTypes: true }).some(
      (entry) => !entry.isFile() || !/^bridge-[a-z0-9.-]+\.(js|mjs|css|wasm)$/.test(entry.name),
    )
  return holdsOther ? 'it holds more than bridge outputs' : undefined
}

const refused = refusal()
if (refused !== undefined) {
  process.stderr.write(`build.ts will not empty ${outDir}: ${refused}. The default is ${ASSETS}.\n`)
  process.exit(1)
}
rmSync(outDir, { force: true, recursive: true })
for (const [name, { entry }] of Object.entries(bridges)) {
  await build({
    build: {
      emptyOutDir: false,
      // Vite would name each bridge's stylesheet for the package, so they
      // would all write one file.
      lib: { cssFileName: `bridge-${name}`, entry, fileName: () => `bridge-${name}.js`, formats: ['es'] },
      outDir,
      // Vite keeps the whitespace of an ES library; dx ships these bytes as they
      // are, so Rolldown removes it here.
      rolldownOptions: { output: { codeSplitting: false, minify: true } },
    },
    configFile: false,
    logLevel: 'warn',
    publicDir: false,
    root,
  })
}
