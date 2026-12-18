// The bridge build (ADR-0033 §3): each bridge of bridges.json becomes one
// self-contained ES module, written where `platform`'s asset!() reads it, and
// not committed. One Vite library build per bridge, so no two can share a
// chunk. The build tooling comes from the repository's root package.json;
// package.json here lists only what a bridge ships.
// A module that bundles packages gets a licences file beside it,
// bridge-<name>.LICENSES.txt, with each package's name, version, licence id and
// licence and notice files, since MIT and Apache-2.0 ask for them with every
// copy. The module starts with a comment that names that file, and keeps the
// legal comments in the packages' own code. Code that a package holds from
// elsewhere, such as the Babel helpers in DOMPurify's dist, has no package.json
// to read: its legal comment names it, and embedded-licences.json, in the
// bridges package, gives its licence id and the file of its licence text.
// A library that ships a worker of its own (pdf.js) gets that file copied from the
// installed package: the bridge's `copies` maps the output file,
// bridge-<name>.<part>.<ext>, to `<package>/<path>`. It is one file, so dx hashes
// its name (a folder it would not), and it starts with the banner too. The copy is
// the package's file byte for byte, except for what the bridge's `prepends` puts
// ahead of it: a source file of the package that has no import and no export, which
// the build minifies and writes between the banner and the copy, for a worker has
// globals of its own, and what the bridge's page code does for them (pdf.js needs
// built-ins that Safari on iOS 18 lacks) it must do again there.
// A library that starts workers from files of its own, which are code to bundle
// (Monaco), gets each one built as one more self-contained module: the bridge's
// `workers` maps the output file, bridge-<name>.<part>.js, to its entry in the
// package. They are bridge files, so they sit under the bridge's licences file and
// start with the same banner, and dx hashes each name. Monaco's own fallback that
// starts its TypeScript worker by `new URL('ts.worker.js', import.meta.url)` is cut
// out of the bundle (`withoutWorkerFallbacks`), since it would emit an unbundled
// copy of that worker, and the output check forbids it. Its codicon font is
// inlined as `data:` (`assetsInlineLimit`), so no font file ships beside the CSS.
// A JavaScript worker of the app (the regex worker, ADR-0040 §4) is declared as
// `worker-<name>` and is no bridge: it is built the same way, as `entry.js` in the
// folder `worker-<name>` of the workers directory, `workers` beside the outputs,
// which `pnpm dioxus:workers` then names by the hash of its files.
// Usage: node build.ts [<bridges-package> <outputs>]. The gates' fixture
// (crates/gates/scripts/bridges-fixture.sh) builds a package of its own.
// The outputs directory is emptied first. One other than the default must be
// outside the checkout and the package, and hold nothing but bridge outputs.
import {
  copyFileSync,
  existsSync,
  readdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs'
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path'

import { build, parseSync, type Plugin } from 'vite'

import { leadName } from './lead-name.ts'

type Bridges = Record<
  string,
  {
    copies?: Record<string, string>
    entry: string
    prepends?: Record<string, string>
    workers?: Record<string, string>
  }
>
type Embedded = Record<string, { file: string; licence: string }>
type Manifest = {
  dependencies?: Record<string, string>
  license?: unknown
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
const workersDir = join(outDir, '..', 'workers')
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
      (entry) =>
        !entry.isFile() || !/^bridge-([a-z0-9.-]+\.(js|mjs|css|wasm)|[a-z0-9-]+\.LICENSES\.txt)$/.test(entry.name),
    )
  return holdsOther ? 'it holds more than bridge outputs' : undefined
}

// The gates work out the same set on their own (read-bridges.mjs), and fail a
// licences file that does not cover one of those packages.

const manifestOf = (dir: string) => JSON.parse(readFileSync(join(dir, 'package.json'), 'utf8')) as Manifest

/** The directory of the package `name`, found from `from` as Node finds it. */
const installed = (from: string, name: string): string | undefined => {
  const found = join(from, 'node_modules', name)
  if (existsSync(join(found, 'package.json'))) return realpathSync(found)
  return dirname(from) === from ? undefined : installed(dirname(from), name)
}

/**
 * The packages in the module graph, and all that each must have beside it,
 * loaded or not. An optional dependency or peer counts only when it is in the
 * graph: one that is not may be for another platform, with no licence file.
 */
const packagesOf = (moduleIds: Array<string>) => {
  const queue = moduleIds.flatMap((id) => /^[^\0]*\/node_modules\/(@[^/]+\/)?[^/]+(?=\/)/.exec(id)?.[0] ?? [])
  const found = new Set<string>()
  for (let dir = queue.pop(); dir !== undefined; dir = queue.pop()) {
    if (found.has(dir)) continue
    found.add(dir)
    const { dependencies, optionalDependencies, peerDependencies, peerDependenciesMeta } = manifestOf(dir)
    const peers = Object.keys(peerDependencies ?? {}).filter((name) => !peerDependenciesMeta?.[name]?.optional)
    // A name in both lists is optional, as npm reads it.
    const needed = Object.keys(dependencies ?? {}).filter((name) => !Object.hasOwn(optionalDependencies ?? {}, name))
    for (const name of [...needed, ...peers]) {
      const next = installed(dir, name)
      if (next === undefined) throw new Error(`${dir}: ${name} is not installed`)
      queue.push(next)
    }
  }
  return [...found]
}

/** The line that opens and closes a section's heading in a licences file. */
const DIVIDER = '='.repeat(80)

/**
 * The licence ids that the npm licence check's exceptions
 * (crates/gates/npm-licence-exceptions.json) give to a package whose
 * package.json names none, by `<name>@<version>`: the entries listed as
 * `Unknown`, which is how pnpm lists such a package. One is pinned to an exact
 * version, so a bumped package has no id here until a `gates` PR reviews it.
 */
const unnamedLicences = new Map(
  (
    JSON.parse(readFileSync(join(checkout, 'crates/gates/npm-licence-exceptions.json'), 'utf8')) as Array<{
      licence: string
      listed_as?: string
      package: string
      version: string
    }>
  )
    .filter((exception) => exception.listed_as === 'Unknown')
    .map(({ licence, package: name, version }) => [`${name}@${version}`, licence]),
)

/** A package's section of a licences file. */
const sectionOf = (dir: string) => {
  const { license: named, name, version } = manifestOf(dir)
  const label = `${name}@${version}`
  const license = typeof named === 'string' && named !== '' ? named : unnamedLicences.get(label)
  if (license === undefined) {
    throw new Error(`bridge notices: ${label} names no license in its package.json, and no exception gives one`)
  }
  const texts = readdirSync(dir)
    .filter((file) => /^(licen[cs]e|copying|notice)([-.].*)?$/i.test(file) && !/\.([cm]?[jt]s|json)$/i.test(file))
    .filter((file) => statSync(join(dir, file)).isFile())
    .sort()
    .map((file) => readFileSync(join(dir, file), 'utf8').replace(/\r\n?/g, '\n').trim())
  if (texts.length === 0 || texts.includes('')) {
    throw new Error(`bridge notices: ${label} holds no licence or notice file with text in it`)
  }
  return { label, text: `${DIVIDER}\n${label}\nLicence: ${license}\n${DIVIDER}\n\n${texts.join('\n\n')}\n` }
}

/**
 * The sections for code that the packages of `dirs` hold from elsewhere: one
 * for each name that a legal comment of `code` opens with and that is no
 * package's.
 */
const embeddedSections = (code: string, dirs: Array<string>) => {
  const packages = new Set(dirs.map((dir) => manifestOf(dir).name.toLowerCase()))
  const names = parseSync('bridge.js', code, { sourceType: 'module' })
    .comments.map((comment) => leadName(comment.value))
    .filter((name): name is string => name !== undefined && !packages.has(name.toLowerCase()))
  if (names.length === 0) return []
  const tablePath = join(root, 'embedded-licences.json')
  const table = (existsSync(tablePath) ? JSON.parse(readFileSync(tablePath, 'utf8')) : {}) as Embedded
  return [...new Set(names)].map((name) => {
    const entry = Object.hasOwn(table, name) ? table[name] : undefined
    const text = entry && readFileSync(join(root, entry.file), 'utf8').replace(/\r\n?/g, '\n').trim()
    if (!entry?.licence || !text) {
      throw new Error(
        `bridge notices: a legal comment names ${name}, which is no bundled package and has no licence id and text in embedded-licences.json`,
      )
    }
    const label = `${name} (inside a bundled package)`
    return { label, text: `${DIVIDER}\n${label}\nLicence: ${entry.licence}\n${DIVIDER}\n\n${text}\n` }
  })
}

/**
 * The licences file of `module`: one section for each of `dirs`' packages, by
 * name, and the `embedded` sections.
 */
const licencesFile = (module: string, dirs: Array<string>, embedded: Array<{ label: string; text: string }>) => {
  // A package installed twice, for two sets of peers, is listed once.
  const sections = new Map([...dirs.map(sectionOf), ...embedded].map(({ label, text }) => [label, text]))
  const sorted = [...sections].sort(([a], [b]) => (a < b ? -1 : 1)).map(([, text]) => text)
  return [`Licences of the packages that ${module} bundles.\n`, ...sorted].join('\n')
}

/**
 * The comment that heads a bridge's files and names its licences file, by the path the site serves it
 * at: `build-dioxus.sh` moves the file to `licenses/`, and the files are in `assets/`, so the file's
 * name alone points at nothing. The gates hold the path to a file of the build (`bridge_notices.rs`).
 */
const banner = (name: string): string => `/*! Licences: /licenses/bridge-${name}.LICENSES.txt */`

/**
 * Writes the licences file of a bridge that bundles packages, and heads its
 * module with a comment that names it. The comment goes into the finished
 * chunk, so no minifier or comment option can take it out.
 */
const notices = (name: string, writeFile = true): Plugin => ({
  generateBundle(_options, bundle) {
    const dirs = packagesOf([...this.getModuleIds()])
    if (dirs.length === 0) return
    const module = `bridge-${name}.js`
    const fileName = `bridge-${name}.LICENSES.txt`
    const embedded = []
    for (const file of Object.values(bundle)) {
      if (file.type !== 'chunk') continue
      embedded.push(...embeddedSections(file.code, dirs))
      file.code = `${banner(name)}\n${file.code}`
    }
    // A worker's build bundles a part of the module's packages, which the module's own
    // licences file covers: only the module's build writes it.
    if (writeFile) this.emitFile({ fileName, source: licencesFile(module, dirs, embedded), type: 'asset' })
  },
  name: 'bridge-notices',
})

/** The cut-out fallback: what a Monaco language service does with no `MonacoEnvironment.getWorker`. */
const NO_WORKER_FALLBACK = `createWorker: () => { throw new Error('Monaco has no worker for this language: MonacoEnvironment.getWorker gives them') }`

/**
 * Cuts Monaco's `new Worker(new URL('ts.worker.js', import.meta.url))` out of its
 * TypeScript language service (ADR-0033 §3: "Vite's dead fallbacks are stripped"). The
 * bridge always sets `getWorker`, so the fallback never runs, and left in, Vite would
 * ship an unbundled copy of the worker as an asset. A Monaco that no longer holds the
 * text fails the build, so a version bump cannot leave the fallback in unseen.
 */
const withoutWorkerFallbacks = (): Plugin => ({
  name: 'bridge-monaco-no-worker-fallbacks',
  transform(code, id) {
    if (!/\/monaco-editor\/esm\/vs\/language\/typescript\/workerManager\.js$/.test(id)) return undefined
    const fallback =
      /createWorker:\s*\(\)\s*=>\s*new Worker\(new URL\('ts\.worker\.js', import\.meta\.url\), \{ type: "module" \}\)/
    if (!fallback.test(code)) {
      throw new Error(`bridge monaco: ${id} no longer holds the ts.worker fallback this build cuts out`)
    }
    return code.replace(fallback, NO_WORKER_FALLBACK)
  },
})

/**
 * DOMPurify's `unapply` makes the helper behind every regular-expression and string call it
 * makes: `regExpTest(re, value)`, `stringReplace(...)` and the rest. It collects the extra
 * arguments with Babel's loop over `arguments`, and Rolldown's minifier folds that loop into
 * `[...arguments].slice(1)`, which V8 runs about 1.6 times slower in the sanitiser's hot path
 * (a 466 KB page of Typst's SVG took 69 ms instead of 42 ms, #923). Written with a rest
 * parameter, the minifier keeps it as it is. The sanitiser's output is the same; a DOMPurify
 * that no longer holds the loop fails the build, so a version bump cannot leave this in unseen.
 */
const UNAPPLY_LOOP =
  /return function\(thisArg\) \{\s*if \(thisArg instanceof RegExp\) thisArg\.lastIndex = 0;\s*for \(var _len3 = arguments\.length[^\n]*\n\s*return apply\(func, thisArg, args\);\s*\};/
const UNAPPLY_REST =
  'return function(thisArg, ...args) { if (thisArg instanceof RegExp) thisArg.lastIndex = 0; return apply(func, thisArg, args); };'

const withRestUnapply = (): Plugin => ({
  name: 'bridge-dompurify-rest-unapply',
  transform(code, id) {
    if (!/\/dompurify\/dist\/purify\.es\.mjs$/.test(id)) return undefined
    if (!UNAPPLY_LOOP.test(code)) {
      throw new Error(`bridge dompurify: ${id} no longer holds the unapply loop this build rewrites`)
    }
    return code.replace(UNAPPLY_LOOP, UNAPPLY_REST)
  },
})

/**
 * The minified code of a source file of the package that stands alone, to be put
 * ahead of a copied file: one script with no import and no export, since it is not
 * a module of its own there, in a function that runs at once.
 */
const standalone = async (name: string, source: string): Promise<string> => {
  const built = await build({
    build: {
      lib: { entry: source, fileName: () => 'prepend.js', formats: ['es'] },
      rolldownOptions: { output: { codeSplitting: false, comments: { legal: true }, minify: true } },
      write: false,
    },
    configFile: false,
    logLevel: 'warn',
    publicDir: false,
    root,
  })
  const chunks = (Array.isArray(built) ? built : [built]).flatMap((one) =>
    'output' in one ? one.output.filter((file) => file.type === 'chunk') : [],
  )
  const [chunk] = chunks
  if (chunks.length !== 1 || chunk === undefined) throw new Error(`bridge ${name}: ${source} did not build to one file`)
  const linked = parseSync('prepend.js', chunk.code, { sourceType: 'module' }).program.body.some((node) =>
    /^(Import|Export)/.test(node.type),
  )
  if (linked) throw new Error(`bridge ${name}: ${source} is put ahead of a copied file, so it has no import or export`)
  // In a function of its own: its variables would otherwise be top-level ones of the file it heads.
  return `(()=>{${chunk.code}})();`
}

/**
 * Copies each file of a bridge's `copies` from its package into the outputs,
 * under the banner that names the licences file, and the code of the file's
 * `prepends` entry, if it has one, ahead of the copy. The package must be one the
 * bridges package depends on, found as Node finds it, and the path stays inside it.
 */
const copyFiles = async (name: string, copies: Record<string, string>, prepends: Record<string, string> = {}) => {
  for (const file of Object.keys(prepends)) {
    if (!Object.hasOwn(copies, file)) throw new Error(`bridge ${name}: ${file} is prepended to, but is not copied`)
  }
  for (const [file, source] of Object.entries(copies)) {
    // A name that is a text file of the outputs, as `refusal` reads one: no directory
    // in it, and no `.wasm`, which the banner would corrupt.
    if (!/^bridge-[a-z0-9.-]+\.(js|mjs|css)$/.test(file)) {
      throw new Error(`bridge ${name}: ${file} is not the name of a bridge output file that can start with a banner`)
    }
    const [, packageName = '', inside = ''] = /^((?:@[^/]+\/)?[^/]+)\/(.+)$/.exec(source) ?? []
    const dir = installed(root, packageName)
    const path = dir === undefined ? undefined : resolve(dir, inside)
    // The real path, so a link inside the package cannot lead out of it; `dir` is real already.
    const actual = path !== undefined && existsSync(path) ? realpathSync.native(path) : undefined
    if (dir === undefined || actual === undefined || !within(actual, dir)) {
      throw new Error(`bridge ${name}: ${file} is copied from ${source}, which is not a file of an installed package`)
    }
    const target = join(outDir, file)
    const head = Object.hasOwn(prepends, file) ? `${await standalone(name, prepends[file] as string)}\n` : ''
    copyFileSync(actual, target)
    writeFileSync(target, `${banner(name)}\n${head}${readFileSync(target, 'utf8')}`)
  }
}

const refused = refusal()
if (refused !== undefined) {
  process.stderr.write(`build.ts will not empty ${outDir}: ${refused}. The default is ${ASSETS}.\n`)
  process.exit(1)
}
rmSync(outDir, { force: true, recursive: true })
/** One Vite library build: `entry` becomes the one self-contained module `file` of `dir`. */
const buildModule = (name: string, entry: string, file: string, writeLicences: boolean, dir = outDir) =>
  build({
    build: {
      // The codicon font goes into the stylesheet as `data:` (`font-src` allows it); every
      // other asset keeps Vite's own limit.
      assetsInlineLimit: (path) => (path.endsWith('/codicon.ttf') ? true : undefined),
      emptyOutDir: false,
      // Vite would name each bridge's stylesheet for the package, so they
      // would all write one file.
      lib: { cssFileName: `bridge-${name}`, entry, fileName: () => file, formats: ['es'] },
      outDir: dir,
      // Vite keeps the whitespace of an ES library; dx ships these bytes as they
      // are, so Rolldown removes it here.
      rolldownOptions: { output: { codeSplitting: false, comments: { legal: true }, minify: true } },
    },
    configFile: false,
    logLevel: 'warn',
    // The DOMPurify bridge alone: Mermaid's copy of the package is its own, and its row is its own.
    plugins: [
      withoutWorkerFallbacks(),
      ...(name === 'dompurify' ? [withRestUnapply()] : []),
      notices(name, writeLicences),
    ],
    publicDir: false,
    root,
  })

/**
 * A `worker-<name>` entry. Only the folder under its plain name is emptied: one that an
 * earlier run named by its hash is what `platform` compiles against until the worker
 * build replaces it. It is outside the outputs, so it has its own refusal: no link may
 * lead to it, and it may hold nothing but the `entry.js` of an earlier build.
 */
const buildWorker = async (name: string, entry: string) => {
  if (!/^worker-[a-z0-9-]+$/.test(name)) throw new Error(`${name} is not the name of a worker`)
  const dir = join(workersDir, name)
  // Spelled from the real path beside the outputs, so a link at `workers` or at the folder differs.
  const linked = real(dir) !== join(real(dirname(outDir)), 'workers', name)
  const holdsOther =
    !linked &&
    existsSync(dir) &&
    readdirSync(dir, { withFileTypes: true }).some((file) => !file.isFile() || file.name !== 'entry.js')
  if (linked || holdsOther) {
    throw new Error(`build.ts will not empty ${dir}: ${linked ? 'a link leads to it' : 'it holds more than entry.js'}`)
  }
  rmSync(dir, { force: true, recursive: true })
  await buildModule(name, entry, 'entry.js', true, dir)
}

for (const [name, { copies, entry, prepends, workers }] of Object.entries(bridges)) {
  if (name.startsWith('worker-')) {
    await buildWorker(name, entry)
    continue
  }
  await buildModule(name, entry, `bridge-${name}.js`, true)
  for (const [file, source] of Object.entries(workers ?? {})) {
    if (!/^bridge-[a-z0-9.-]+\.js$/.test(file)) {
      throw new Error(`bridge ${name}: ${file} is not the name of a bridge worker file`)
    }
    await buildModule(name, source, file, false)
  }
  if (copies !== undefined) await copyFiles(name, copies, prepends)
}
