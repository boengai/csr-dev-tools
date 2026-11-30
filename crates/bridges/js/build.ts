// The bridge build (ADR-0033 §3): each bridge of bridges.json becomes one
// self-contained ES module, written where `platform`'s asset!() reads it, and
// not committed. One Vite library build per bridge, so no two can share a
// chunk. The build tooling comes from the repository's root package.json;
// package.json here lists only what a bridge ships.
// Each module starts with a comment that holds the licence and notice files of
// the packages it bundles, since MIT and Apache-2.0 ask for them in every copy.
// The legal comments in those packages' own code are kept too.
// Usage: node build.ts [<bridges-package> <outputs>]. The gates' fixture
// (crates/gates/scripts/bridges-fixture.sh) builds a package of its own.
// The outputs directory is emptied first. One other than the default must be
// outside the checkout and the package, and hold nothing but bridge outputs.
import { existsSync, readdirSync, readFileSync, realpathSync, rmSync, statSync } from 'node:fs'
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path'

import { build, type Plugin } from 'vite'

type Bridges = Record<string, { entry: string }>
type Manifest = {
  dependencies?: Record<string, string>
  name: string
  optionalDependencies?: Record<string, string>
  peerDependencies?: Record<string, string>
  peerDependenciesMeta?: Record<string, { optional?: boolean }>
  version: string
}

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

// The gates work out the same set on their own (read-bridges.mjs), and fail a
// module that lacks one of its notices.

const manifestOf = (dir: string) => JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8')) as Manifest

/** The directory of the package `name`, found from `from` as Node finds it. */
const installed = (from: string, name: string): string | undefined => {
  const found = join(from, 'node_modules', name)
  if (existsSync(join(found, 'package.json'))) return realpathSync(found)
  return dirname(from) === from ? undefined : installed(dirname(from), name)
}

/** The packages in the module graph, and all that they ask for, loaded or not. */
const packagesOf = (moduleIds: Array<string>) => {
  const queue = moduleIds.flatMap((id) => /^[^\0]*\/node_modules\/(@[^/]+\/)?[^/]+(?=\/)/.exec(id)?.[0] ?? [])
  const found = new Set<string>()
  for (let dir = queue.pop(); dir !== undefined; dir = queue.pop()) {
    if (found.has(dir)) continue
    found.add(dir)
    const { dependencies, optionalDependencies, peerDependencies, peerDependenciesMeta } = manifestOf(dir)
    const peers = Object.keys(peerDependencies ?? {}).filter((name) => !peerDependenciesMeta?.[name]?.optional)
    for (const name of Object.keys({ ...dependencies, ...optionalDependencies })) {
      const next = installed(dir, name)
      if (next !== undefined) queue.push(next)
      // An optional dependency of another platform is not installed.
      else if (!Object.hasOwn(optionalDependencies ?? {}, name)) throw new Error(`${dir}: ${name} is not installed`)
    }
    for (const name of peers) {
      const next = installed(dir, name)
      if (next === undefined) throw new Error(`${dir}: its peer ${name} is not installed`)
      queue.push(next)
    }
  }
  return [...found]
}

/** A package's licence and notice files, as a comment can hold them. */
const noticeOf = (dir: string) => {
  const { name, version } = manifestOf(dir)
  const texts = readdirSync(dir)
    .filter((file) => /^(licen[cs]e|copying|notice)([-.].*)?$/i.test(file) && !/\.([cm]?[jt]s|json)$/i.test(file))
    .filter((file) => statSync(join(dir, file)).isFile())
    .sort()
    // `*/` would end the comment.
    .map((file) => readFileSync(join(dir, file), 'utf8').replace(/\r\n?/g, '\n').replaceAll('*/', '* /').trim())
  if (texts.length === 0 || texts.includes('')) {
    throw new Error(`bridge notices: ${name}@${version} holds no licence or notice file with text in it`)
  }
  return { label: `${name}@${version}`, text: texts.join('\n\n') }
}

/** The comment for `dirs`' packages: each text once, under all that share it. */
const noticeComment = (dirs: Array<string>) => {
  const labelsByText = new Map<string, Set<string>>()
  for (const { label, text } of dirs.map(noticeOf).sort((a, b) => (a.label < b.label ? -1 : 1))) {
    labelsByText.set(text, (labelsByText.get(text) ?? new Set()).add(label))
  }
  if (labelsByText.size === 0) return ''
  const groups = [...labelsByText].map(([text, labels]) => `${[...labels].join(', ')}\n\n${text}`)
  return `/*!\nThird-party notices: this file bundles these packages.\n\n${groups.join('\n\n----\n\n')}\n*/\n`
}

/**
 * Heads each module with its notices. It writes them into the finished chunk,
 * so no minifier or comment option can take them out.
 */
const notices = (): Plugin => ({
  generateBundle(_options, bundle) {
    const comment = noticeComment(packagesOf([...this.getModuleIds()]))
    for (const file of Object.values(bundle)) {
      if (file.type === 'chunk') file.code = comment + file.code
    }
  },
  name: 'bridge-notices',
})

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
      rolldownOptions: { output: { codeSplitting: false, comments: { legal: true }, minify: true } },
    },
    configFile: false,
    logLevel: 'warn',
    plugins: [notices()],
    publicDir: false,
    root,
  })
}
