// Loads `main`'s SSH Key Fingerprint as `main` runs it, for corpus.mjs: its own
// `SshKeyFingerprint.tsx` (the `compute` it hands the shell) over its own
// `src/utils/ssh-fingerprint.ts`, bundled by Vite from a checkout of `main`. Only what the
// browser gives them is stood in for: the shell (a component that hands back its props), the
// tool registry (the description), the util barrel (the one function the component takes) and the
// JSX runtime. `atob`, `btoa`, `TextDecoder` and `crypto.subtle` are Node's own.
import { existsSync } from 'node:fs'
import { mkdtemp, rm, writeFile } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

const stubs = (root) => {
  const virtual = {
    '@/components/common': 'export const TransformerShell = "TransformerShell"',
    '@/constants': 'export const TOOL_REGISTRY_MAP = { "ssh-key-fingerprint": { description: "d" } }',
    '@/utils': `export { analyzeSshKey } from ${JSON.stringify(join(root, 'src/utils/ssh-fingerprint.ts'))}`,
    'react/jsx-runtime':
      'export const jsx = (type, props) => ({ type, props }); export const jsxs = jsx; export const Fragment = "Fragment"',
  }
  return {
    name: 'stubs',
    enforce: 'pre',
    resolveId(id) {
      if (id in virtual) return `\0${id}`
      if (!id.startsWith('@/')) return null
      const base = join(root, 'src', id.slice(2))
      return ['.ts', '.tsx', '/index.ts'].map((tail) => base + tail).find(existsSync) ?? null
    },
    load: (id) => (id.startsWith('\0') && id.slice(1) in virtual ? virtual[id.slice(1)] : null),
  }
}

/** `main`'s `compute` and `analyzeSshKey`: what the page would have drawn, and what it drew it from. */
export const loadMain = async (mainCheckout) => {
  const root = resolve(mainCheckout)
  const { build } = await import(pathToFileURL(resolve('node_modules/vite/dist/node/index.js')).href)
  const entry = join(root, 'src/components/feature/security/SshKeyFingerprint.tsx')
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
  const directory = await mkdtemp(join(tmpdir(), 'ssh-key-fingerprint-'))
  const file = join(directory, 'main.mjs')
  await writeFile(file, `${code}\nexport { analyzeSshKey }\n`)
  const { SshKeyFingerprint, analyzeSshKey } = await import(pathToFileURL(file).href)
  await rm(directory, { recursive: true, force: true })
  const { compute } = SshKeyFingerprint({}).props
  return { analyzeSshKey, compute }
}
