// The bridge build (ADR-0033 §3): each bridge of bridges.json becomes one
// self-contained ES module, written where `platform`'s asset!() reads it, and
// not committed. One Vite library build per bridge, so no two can share a
// chunk. The build tooling comes from the repository's root package.json;
// package.json here lists only what a bridge ships.
// Usage: node build.ts [<bridges-package> <outputs>]. The gates' fixture
// (crates/gates/scripts/bridges-fixture.sh) builds a package of its own.
import { readFileSync, rmSync } from 'node:fs'
import { join, resolve } from 'node:path'

import { build } from 'vite'

type Bridges = Record<string, { entry: string }>

const [packageDir = import.meta.dirname, outputDir = join(import.meta.dirname, '../../platform/assets/bridges')] =
  process.argv.slice(2)
const root = resolve(packageDir)
const outDir = resolve(outputDir)
const bridges = JSON.parse(readFileSync(join(root, 'bridges.json'), 'utf8')) as Bridges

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
