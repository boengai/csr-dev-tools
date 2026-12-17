// Loads `main`'s Certificate Decoder as `main` runs it, for corpus.mjs: its own
// `CertificateDecoder.tsx` (its `compute` and `notices`) over its own
// `src/utils/certificate-decoder.ts` and `src/wasm/certificate.ts`, bundled by Vite from a
// checkout of `main`. Only what the browser gives them is stood in for: the shell (a component
// that hands back its props), the tool registry (the description), `loadWasm` (the `certificate`
// package that `wasm-pack build wasm/crates/certificate --target nodejs` makes from `main`), the
// JSX runtime, and the clock, which is fixed so that "in 3 days" is the same on every run.
import { existsSync } from 'node:fs'
import { createRequire } from 'node:module'
import { mkdtemp, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

export const NOW = Date.UTC(2026, 2, 1)

const VIRTUAL = {
  '@/components/common': 'export const TransformerShell = "TransformerShell"',
  '@/constants': 'export const TOOL_REGISTRY_MAP = { "certificate-decoder": { description: "d" } }',
  'react/jsx-runtime':
    'export const jsx = (type, props) => ({ type, props }); export const jsxs = jsx; export const Fragment = "Fragment"',
  './init': 'export const loadWasm = async () => globalThis.__certificateWasm',
}

// The stubs, and `@/` as `main`'s own configuration reads it: `src/`.
const stubs = (root) => ({
  name: 'stubs',
  enforce: 'pre',
  resolveId(id) {
    if (id in VIRTUAL) return `\0${id}`
    if (!id.startsWith('@/')) return null
    const base = join(root, 'src', id.slice(2))
    return ['.ts', '.tsx', '/index.ts'].map((tail) => base + tail).find(existsSync) ?? null
  },
  load: (id) => (id.startsWith('\0') && id.slice(1) in VIRTUAL ? VIRTUAL[id.slice(1)] : null),
})

/** `main`'s `compute` and `notices`, run on a source: what the page would have drawn. */
export const loadMain = async (mainCheckout, wasmPackage) => {
  const root = resolve(mainCheckout)
  const { build } = await import(pathToFileURL(resolve('node_modules/vite/dist/node/index.js')).href)
  const entry = join(root, 'src/components/feature/security/CertificateDecoder.tsx')
  const output = await build({
    root,
    configFile: false,
    logLevel: 'silent',
    plugins: [stubs(root)],
    build: {
      write: false,
      ssr: entry,
      rolldownOptions: { output: { format: 'esm', codeSplitting: false } },
    },
    ssr: { noExternal: true },
  })
  const code = (Array.isArray(output) ? output[0] : output).output[0].code
  const directory = await mkdtemp(join(tmpdir(), 'certificate-decoder-'))
  const file = join(directory, 'main.mjs')
  await writeFile(file, code)
  globalThis.__certificateWasm = createRequire(import.meta.url)(resolve(wasmPackage, 'certificate.js'))
  const RealDate = Date
  globalThis.Date = class extends RealDate {
    constructor(...args) {
      if (args.length === 0) super(NOW)
      else super(...args)
    }
    static now() {
      return NOW
    }
  }
  const { CertificateDecoder } = await import(pathToFileURL(file).href)
  const { compute, notices } = CertificateDecoder({}).props
  return { compute, notices }
}
