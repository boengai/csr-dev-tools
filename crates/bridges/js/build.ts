// The bridge build (ADR-0033 §3): each bridge of bridges.json becomes one
// self-contained ES module, written where `platform`'s asset!() reads it, and
// not committed. One Vite library build per bridge, so no two can share a
// chunk. The build tooling comes from the repository's root package.json;
// package.json here lists only what a bridge ships.
import { readFileSync, rmSync } from 'node:fs'
import { join } from 'node:path'

import { build } from 'vite'

type Bridges = Record<string, { entry: string }>

const root = import.meta.dirname
const outDir = join(root, '../../platform/assets/bridges')
const bridges = JSON.parse(readFileSync(join(root, 'bridges.json'), 'utf8')) as Bridges

rmSync(outDir, { force: true, recursive: true })
for (const [name, { entry }] of Object.entries(bridges)) {
  await build({
    build: {
      emptyOutDir: false,
      lib: { entry, fileName: () => `bridge-${name}.js`, formats: ['es'] },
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
