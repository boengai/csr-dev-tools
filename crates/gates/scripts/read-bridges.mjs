#!/usr/bin/env node
// Reads the Engine bridges for the bridge output check (docs/quality/gates.md →
// "Engine bridges"): the manifest and the package's dependencies, what each
// source and output file loads, each output's legal comments, each licences
// file's text, the licence id and licence files of what each bridge bundles, the
// notices of code a bundled package holds from elsewhere, and
// the hashes of the outputs and of what the Dioxus build ships. It reads syntax trees, from Vite's own parser, because
// text such as `from` and `import(` is also in strings and grammar data. The
// `gates` crate judges what it prints (tests/bridge_outputs.rs).
// A JavaScript-built worker (the regex worker, ADR-0040 §4) is declared in bridges.json as
// `worker-<name>`, with the one file `worker-<name>/entry.js`. Its output is in the workers
// directory, as `worker-<name>-dxh<hash>/entry.js` once the worker build has named the folder
// (or `worker-<name>/` before), and is read as that one key, whatever the hash is. dx
// re-minifies each script of a folder asset, so the one it ships is parsed too.
// Usage: node crates/gates/scripts/read-bridges.mjs <bridges-package> <outputs> <dist> [<workers>]
// <workers> is `workers` beside <outputs> when not given, and need not exist.
import { createHash } from 'node:crypto'
import { existsSync, readdirSync, readFileSync, realpathSync, statSync } from 'node:fs'
import { dirname, join, posix, relative, sep } from 'node:path'

import { parseSync, Visitor } from 'vite'

/**
 * A syntax tree node. oxc types its tree as a union of some 170 node types, which this script reads by
 * duck typing (`node.type === …`, then the fields of that type), so it takes a node as `any`.
 * @typedef {any} Node
 */
/**
 * What one file loads. `metaUrls` is added after the walk, so it is optional here.
 * @typedef {{
 *   computedImports: string[],
 *   expansions: string[],
 *   fixedImports: string[],
 *   imports: string[],
 *   metaUrls?: string[],
 *   reexports: string[],
 * }} Loads
 * @typedef {{ licence?: string, optional?: boolean, texts: string[] }} Notice
 * @typedef {{ [name: string]: string | undefined }} Dependencies
 * @typedef {{
 *   dependencies?: Dependencies,
 *   license?: unknown,
 *   name?: string,
 *   optionalDependencies?: Dependencies,
 *   peerDependencies?: Dependencies,
 *   peerDependenciesMeta?: { [name: string]: { optional?: boolean } | undefined },
 *   version?: string,
 * }} Manifest
 */

// The first three are all there when `dist` is: the usage check below refuses anything shorter.
const [packageDir, outputDir, dist, workersArg] = /** @type {[string, string, string, string?]} */ (process.argv.slice(2))
if (!dist) {
  process.stderr.write('usage: read-bridges.mjs <bridges-package> <outputs> <dist> [<workers>]\n')
  process.exit(2)
}

/**
 * Every file and symlink under `dir`, each as a `/`-separated path from it. A
 * link is listed apart and never followed, whatever it leads to.
 * @param {string} dir
 * @param {(name: string) => boolean} [skip]
 */
const walk = (dir, skip = () => false) => {
  /** @type {string[]} */
  const files = []
  /** @type {string[]} */
  const symlinks = []
  /** @param {string} current */
  const visit = (current) => {
    for (const entry of readdirSync(current, { withFileTypes: true })) {
      if (skip(entry.name)) continue
      const path = join(current, entry.name)
      const name = relative(dir, path).split(sep).join('/')
      if (entry.isSymbolicLink()) symlinks.push(name)
      else if (entry.isDirectory()) visit(path)
      else files.push(name)
    }
  }
  visit(dir)
  return { files: files.sort(), symlinks: symlinks.sort() }
}
/**
 * A build's files, a link among them hashed as what it leads to.
 * @param {string} dir
 */
const built = (dir) => Object.values(walk(dir)).flat().sort()

/** @param {string} path */
const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')
// Parentheses and TypeScript's type-only wrappers, none of which change a value.
const WRAPPERS = new Set([
  'ParenthesizedExpression',
  'TSAsExpression',
  'TSInstantiationExpression',
  'TSNonNullExpression',
  'TSSatisfiesExpression',
  'TSTypeAssertion',
])
/**
 * @param {Node} node
 * @returns {Node}
 */
const unwrapped = (node) => (WRAPPERS.has(node?.type) ? unwrapped(node.expression) : node)

/**
 * The string a node always is, or undefined when it is computed.
 * @param {Node} node
 * @returns {string | undefined}
 */
const fixedString = (node) => {
  const inner = unwrapped(node)
  if (inner?.type === 'Literal' && typeof inner.value === 'string') return inner.value
  if (inner?.type === 'TemplateLiteral' && inner.expressions.length === 0) return inner.quasis[0].value.cooked
  return undefined
}

/**
 * Whether a node only names a value: a variable, or a property of one.
 * @param {Node} node
 * @returns {boolean}
 */
const isName = (node) => {
  const inner = unwrapped(node)
  if (inner?.type === 'Identifier' || inner?.type === 'ThisExpression') return true
  if (inner?.type !== 'MemberExpression' || !isName(inner.object)) return false
  return !inner.computed || fixedString(inner.property) !== undefined || isName(inner.property)
}

/**
 * The key a member access on `import.meta` reads: undefined for any other node, null for a computed key.
 * @param {Node} node
 */
const importMetaKey = (node) => {
  const object = unwrapped(node.object)
  if (object?.type !== 'MetaProperty' || object.meta.name !== 'import') return undefined
  return node.computed ? (fixedString(node.property) ?? null) : node.property.name
}

/** @param {Node} callee */
const isUrlConstructor = (callee) =>
  callee.type === 'Identifier'
    ? callee.name === 'URL'
    : callee.type === 'MemberExpression' && callee.property.name === 'URL'

/**
 * One file's syntax tree and comments.
 * @param {string} name
 * @param {string} code
 */
const parse = (name, code) => {
  const { comments, errors, program } = parseSync(name, code, { sourceType: 'module' })
  if (errors.length > 0) {
    throw new Error(`${name} does not parse: ${errors.map((error) => error.message).join('; ')}`)
  }
  return { comments, program }
}

/**
 * What one file loads. A type-only import or re-export is erased, so it loads nothing.
 * @param {string} code
 * @param {Node} program
 * @returns {Loads}
 */
const loadsOf = (code, program) => {
  /** @type {Loads} */
  const loads = { computedImports: [], expansions: [], fixedImports: [], imports: [], reexports: [] }
  /** @param {Node} node */
  const written = (node) => code.slice(node.start, node.end)
  // What Vite may turn into files of the bundle, leaving nothing for the other
  // lists: `import.meta.glob`, `require`, and an `import()` or module-relative
  // `new URL` of anything but a fixed string (listed on its own) or a name.
  /** @param {Node} node */
  const expands = (node) => loads.expansions.push(written(node))
  /** @param {Node} node */
  const reexport = (node) => {
    if (node.source && node.exportKind !== 'type') loads.reexports.push(node.source.value)
  }
  // Each `import.meta.url` in the file, and each `new URL` with a base: one is
  // module-relative when its base holds one of the former. Text that only spells
  // it, in a string, is no such node. A computed key may be `url`, so it counts
  // too.
  /** @type {Node[]} */
  const moduleUrls = []
  /** @type {Node[]} */
  const basedUrls = []
  new Visitor({
    CallExpression: (node) => {
      const callee = unwrapped(node.callee)
      if (callee.type === 'Identifier' && callee.name === 'require') expands(node)
    },
    ExportAllDeclaration: reexport,
    ExportNamedDeclaration: reexport,
    ImportDeclaration: (node) => {
      if (node.importKind !== 'type') loads.imports.push(node.source.value)
    },
    ImportExpression: (node) => {
      const target = fixedString(node.source)
      if (target !== undefined) {
        loads.fixedImports.push(target)
        return
      }
      loads.computedImports.push(written(node))
      if (!isName(node.source)) expands(node)
    },
    MemberExpression: (node) => {
      const key = importMetaKey(node)
      if (key === 'url' || key === null) moduleUrls.push(node)
      if (key === 'glob' || key === 'globEager') expands(node)
    },
    NewExpression: (node) => {
      if (node.arguments.length > 1 && isUrlConstructor(node.callee)) basedUrls.push(node)
    },
  }).visit(program)
  /** @param {Node} node */
  const holdsModuleUrl = (node) => moduleUrls.some((url) => url.start >= node.start && url.end <= node.end)
  loads.metaUrls = []
  for (const node of basedUrls) {
    const [first, base] = node.arguments
    if (!holdsModuleUrl(base)) continue
    const target = fixedString(first)
    if (target !== undefined) loads.metaUrls.push(target)
    else if (!isName(first)) expands(node)
  }
  return loads
}

/**
 * @param {string} dir
 * @param {string} name
 */
const read = (dir, name) => readFileSync(join(dir, name), 'utf8')
/** @param {string} name */
const parsedSource = (name) => {
  const code = read(packageDir, name)
  return loadsOf(code, parse(name, code).program)
}
/**
 * Whether a minifier keeps a comment, by its text without delimiters, as
 * esbuild and Rolldown decide: it opens with `!` (`/*!` or `//!`), or holds
 * `@license` or `@preserve`.
 * @param {string} value
 */
const isLegal = (value) => value.startsWith('!') || value.includes('@license') || value.includes('@preserve')

/**
 * An output's loads, and each comment a minifier must keep, without its delimiters.
 * @param {string} name
 * @param {string} [dir]
 * @param {string} [file]
 */
const parsedOutput = (name, dir = outputDir, file = name) => {
  const code = read(dir, file)
  const { comments, program } = parse(name, code)
  const legalComments = comments.map((comment) => comment.value).filter(isLegal)
  return { ...loadsOf(code, program), legalComments }
}

// The sources that may ship: not the build tooling, nor a spec, nor a declaration file (all type,
// erased, so a side-effect import in it, for module augmentation, loads nothing), nor an installed package.
const packageFiles = walk(packageDir, (name) => name === 'node_modules')
const sources = packageFiles.files.filter(
  (name) =>
    /\.[cm]?[jt]sx?$/.test(name) &&
    name !== 'build.ts' &&
    !/\.spec\.[cm]?[jt]sx?$/.test(name) &&
    !/\.d\.[cm]?ts$/.test(name),
)
/**
 * @param {string} path
 * @returns {any}
 */
const readJson = (path) => JSON.parse(readFileSync(path, 'utf8'))
const manifest = readJson(join(packageDir, 'bridges.json'))

const workersDir = workersArg ?? join(outputDir, '..', 'workers')
/**
 * The folder a worker's build wrote: `worker-<name>`, or that with its hash.
 * @param {string} key
 */
const workerFolder = (key) => {
  const found = existsSync(workersDir)
    ? readdirSync(workersDir, { withFileTypes: true }).filter(
        (entry) =>
          entry.isDirectory() &&
          (entry.name === key ||
            (entry.name.startsWith(`${key}-dxh`) && /^[0-9a-f]+$/.test(entry.name.slice(key.length + 4)))),
      )
    : []
  if (found.length > 1)
    throw new Error(`${workersDir} holds ${found.length} builds of ${key}: ${found.map((e) => e.name).join(', ')}`)
  return found[0]?.name
}
/**
 * What the script dx ships for a worker's file loads, under the very folder the build
 * wrote. dx re-minifies it, so its bytes are not the build's, and it is read itself.
 * @param {string} folder
 * @param {string} file
 */
const shippedLoads = (folder, file) => {
  const shipped = join(dist, 'assets', folder, file)
  if (!/\.m?js$/.test(file) || !statSync(shipped, { throwIfNoEntry: false })?.isFile()) return {}
  const code = readFileSync(shipped, 'utf8')
  return { shippedLoads: loadsOf(code, parse(`assets/${folder}/${file}`, code).program) }
}
/** Each file of each declared JavaScript worker's folder, keyed `worker-<name>/<file>`. */
const workerOutputs = Object.keys(manifest)
  .filter((key) => key.startsWith('worker-'))
  .flatMap((key) => {
    const folder = workerFolder(key)
    if (folder === undefined) return []
    return built(join(workersDir, folder)).map((file) => [
      `${key}/${file}`,
      {
        folder,
        sha256: sha256(join(workersDir, folder, file)),
        ...(/\.m?js$/.test(file) ? parsedOutput(`${key}/${file}`, join(workersDir, folder), file) : {}),
        ...shippedLoads(folder, file),
      },
    ])
  })
const outputs = built(outputDir).map((name) => [
  name,
  {
    sha256: sha256(join(outputDir, name)),
    ...(/\.m?js$/.test(name) ? parsedOutput(name) : {}),
    ...(name.endsWith('.LICENSES.txt') ? { text: read(outputDir, name) } : {}),
  },
])
const loadsBySource = Object.fromEntries(sources.map((name) => [name, parsedSource(name)]))

// What each bridge bundles is worked out here, from the sources and each
// package.json, and never asked of build.ts, which a bridge PR may change.

/**
 * The package a bare specifier names: `@scope/name` or `name`.
 * @param {string} specifier
 */
const packageOf = (specifier) =>
  specifier
    .split('/')
    .slice(0, specifier.startsWith('@') ? 2 : 1)
    .join('/')

/**
 * Whether `path`, in the bridges package, is a file.
 * @param {string} path
 */
const isFile = (path) => existsSync(join(packageDir, path)) && statSync(join(packageDir, path)).isFile()

// Vite's default `resolve.extensions`, in its order.
const EXTENSIONS = ['.mjs', '.js', '.mts', '.ts', '.jsx', '.tsx', '.json']

/**
 * The file a relative import of `path` reads, tried as Vite 8 tries them: the
 * path itself, the TypeScript file a JavaScript name may stand for, each
 * extension in turn, then an index file. A directory with a package.json is not
 * resolved: Vite takes its `main`, or another field, over the index.
 * @param {string} path
 * @returns {string | undefined}
 */
const fileAt = (path) => {
  const typescript = /\.([cm]js|jsx?)$/.test(path)
    ? [path.replace(/js(x?)$/, 'ts$1'), ...(path.endsWith('.js') ? [path.replace(/js$/, 'tsx')] : [])]
    : []
  /** @param {string} stem */
  const withExtension = (stem) => EXTENSIONS.map((extension) => stem + extension)
  const file = [path, ...typescript, ...withExtension(path)].find(isFile)
  if (file !== undefined || isFile(posix.join(path, 'package.json'))) return file
  return withExtension(posix.join(path, 'index')).find(isFile)
}

/**
 * Whether the query of `specifier` holds the parameter `name`, bare, as Vite 8
 * tests it (`urlRE`, `rawRE`, `workerOrSharedWorkerRE`): `url` in `?url&inline`
 * or `?v=2&url`, but not in `?url=1` or `?urlx`.
 * @param {string} specifier
 * @param {string} name
 */
const hasParameter = (specifier, name) => {
  const start = specifier.indexOf('?')
  return start !== -1 && new RegExp(`[?&]${name}(?:&|$)`).test(specifier.slice(start))
}

/**
 * Whether Vite bundles the file a relative import reads as text (`raw`) or as a
 * URL (`url`, a `data:` one or an emitted file, whatever else the query holds,
 * such as `inline` or `no-inline`), and follows none of its imports. Vite's
 * worker plugin runs first, so with `worker` or `sharedworker` too it bundles a
 * worker, imports and all, and so does an import with neither parameter.
 * @param {string} specifier
 */
const isAsset = (specifier) =>
  (hasParameter(specifier, 'raw') || hasParameter(specifier, 'url')) &&
  !hasParameter(specifier, 'worker') &&
  !hasParameter(specifier, 'sharedworker')

/**
 * The npm packages the sources of a bridge import, from its entry through the
 * package's own files, and the imports of those files that lead nowhere. What
 * leaves the package is the source rule's to report.
 * @param {string} entry
 */
const importsOf = (entry) => {
  /** @type {Set<string>} */
  const names = new Set()
  /** @type {string[]} */
  const untraced = []
  /** @type {Set<string>} */
  const seen = new Set()
  const queue = [posix.normalize(entry)]
  while (queue.length > 0) {
    const file = /** @type {string} */ (queue.pop())
    if (seen.has(file) || !Object.hasOwn(loadsBySource, file)) continue
    seen.add(file)
    const { fixedImports, imports, reexports } = /** @type {Loads} */ (loadsBySource[file])
    for (const specifier of [...imports, ...reexports, ...fixedImports]) {
      if (!/^\.\.?\//.test(specifier)) {
        names.add(packageOf(specifier))
        continue
      }
      const path = posix.join(posix.dirname(file), specifier.replace(/\?.*$/, ''))
      if (path === '..' || path.startsWith('../')) continue
      if (isAsset(specifier)) continue
      const target = fileAt(path)
      if (target === undefined) untraced.push(specifier)
      // A file that is no source, such as a stylesheet, imports no package here:
      // the loop passes over it.
      else queue.push(target)
    }
  }
  return { names: [...names], untraced }
}

/**
 * The directory of the package `name`, found from `from` as Node finds it.
 * @param {string} from
 * @param {string} name
 * @returns {string | undefined}
 */
const installed = (from, name) => {
  for (let dir = from; ; dir = dirname(dir)) {
    const found = join(dir, 'node_modules', name)
    if (existsSync(join(found, 'package.json'))) return realpathSync(found)
    if (dirname(dir) === dir) return undefined
  }
}

/**
 * The text of each licence and notice file at a package's root.
 * @param {string} dir
 */
const licenceTexts = (dir) =>
  readdirSync(dir)
    .filter((name) => /^(licen[cs]e|copying|notice)([-.].*)?$/i.test(name) && !/\.([cm]?[jt]s|json)$/i.test(name))
    .filter((name) => statSync(join(dir, name)).isFile())
    .sort()
    .map((name) => readFileSync(join(dir, name), 'utf8'))

/**
 * What a package must have installed beside it: its dependencies and peers, but
 * the optional ones. Those may be for another platform, with no licence file,
 * and a name listed as an optional dependency too is optional, as npm reads it.
 * @param {Manifest} manifest
 * @returns {string[]}
 */
const requirements = ({ dependencies, optionalDependencies, peerDependencies, peerDependenciesMeta }) => [
  ...Object.keys(dependencies ?? {}).filter((name) => !Object.hasOwn(optionalDependencies ?? {}, name)),
  ...Object.keys(peerDependencies ?? {}).filter((name) => !peerDependenciesMeta?.[name]?.optional),
]

/**
 * The optional dependencies and peers of a package, which may be for another platform.
 * @param {Manifest} manifest
 * @returns {string[]}
 */
const optionals = ({ optionalDependencies, peerDependencies, peerDependenciesMeta }) => [
  ...Object.keys(optionalDependencies ?? {}),
  ...Object.keys(peerDependencies ?? {}).filter((name) => peerDependenciesMeta?.[name]?.optional),
]

/**
 * The exceptions of the npm licence check (`crates/gates/npm-licence-exceptions.json`,
 * "Dependencies"), by `<name>@<version>`, that stand for a licence the package's
 * own `package.json` does not name: those listed as `Unknown`.
 */
const unnamedLicences = new Map(
  readJson(join(import.meta.dirname, '..', 'npm-licence-exceptions.json'))
    .filter((/** @type {Node} */ exception) => exception.listed_as === 'Unknown')
    .map((/** @type {{ licence: string, package: string, version: string }} */ { licence, package: name, version }) => [`${name}@${version}`, licence]),
)

/**
 * The licence id of a package: the `license` string of its `package.json`, or,
 * when it names none, that of an exception pinned to this exact version. Any
 * other form, such as the old `licenses` list, names none.
 * @param {Manifest} manifest
 * @returns {string | undefined}
 */
const licenceOf = ({ license, name, version }) =>
  typeof license === 'string' && license !== '' ? license : unnamedLicences.get(`${name}@${version}`)

/**
 * Every package a bridge may bundle, by `<name>@<version>`, with the licence id
 * its package.json names and its licence files' text: what its sources import,
 * and all that those must have. That is more than a build takes when it shakes
 * a package out, never less. What cannot be found is listed with no text.
 * Then each installed package that only an optional dependency or peer leads
 * to, marked `optional`: the judge asks for its section only when its own legal
 * comment shows that the module holds it.
 * @param {{ entry: string }} bridge
 */
const bundledBy = ({ entry }) => {
  const { names, untraced } = importsOf(entry)
  /** @type {{ [name: string]: Notice }} */
  const packages = Object.fromEntries(untraced.map((specifier) => [specifier, { texts: [] }]))
  /** @type {Set<string>} */
  const seen = new Set()
  const root = realpathSync(packageDir)
  /** @type {[string, string][]} */
  const queue = names.map((name) => [root, name])
  /**
   * @param {string} dir
   * @param {Manifest} manifest
   * @param {{ optional?: boolean }} extra
   */
  const listed = (dir, manifest, extra) => {
    const licence = licenceOf(manifest)
    packages[`${manifest.name}@${manifest.version}`] = {
      ...(licence === undefined ? {} : { licence }),
      texts: licenceTexts(dir),
      ...extra,
    }
  }
  while (queue.length > 0) {
    const [from, name] = /** @type {[string, string]} */ (queue.pop())
    const dir = installed(from, name)
    if (dir === undefined) {
      packages[name] = { texts: [] }
      continue
    }
    if (seen.has(dir)) continue
    seen.add(dir)
    const manifest = readJson(join(dir, 'package.json'))
    listed(dir, manifest, {})
    queue.push(...requirements(manifest).map((next) => /** @type {[string, string]} */ ([dir, next])))
  }
  // Only after every package asked for is found, so that none is taken for an
  // optional one. One that is not installed is for no build here.
  /** @type {[string, string][]} */
  const optionalQueue = [...seen].flatMap((dir) =>
    optionals(readJson(join(dir, 'package.json'))).map((next) => /** @type {[string, string]} */ ([dir, next])),
  )
  while (optionalQueue.length > 0) {
    const [from, name] = /** @type {[string, string]} */ (optionalQueue.pop())
    const dir = installed(from, name)
    if (dir === undefined || seen.has(dir)) continue
    seen.add(dir)
    const manifest = readJson(join(dir, 'package.json'))
    if (!Object.hasOwn(packages, `${manifest.name}@${manifest.version}`)) listed(dir, manifest, { optional: true })
    optionalQueue.push(
      ...[...requirements(manifest), ...optionals(manifest)].map((next) => /** @type {[string, string]} */ ([dir, next])),
    )
  }
  return packages
}

/**
 * The notices of code that a bundled package holds from elsewhere, which no
 * package.json names: each entry of the bridges package's
 * `embedded-licences.json`, by the name the code's legal comment opens with,
 * with its licence id and the text of the file it names. An entry with no id,
 * or a file that cannot be read, is given an empty one, which the judge fails.
 */
const embeddedOf = () => {
  const table = join(packageDir, 'embedded-licences.json')
  if (!existsSync(table)) return {}
  /** @param {unknown} file */
  const textOf = (file) => {
    try {
      return typeof file === 'string' ? readFileSync(join(packageDir, file), 'utf8') : ''
    } catch {
      return ''
    }
  }
  return Object.fromEntries(
    Object.entries(readJson(table)).map(([name, { file, licence }]) => [
      name,
      { licence: typeof licence === 'string' ? licence : '', text: textOf(file) },
    ]),
  )
}

process.stdout.write(
  `${JSON.stringify({
    dependencies: Object.keys(readJson(join(packageDir, 'package.json')).dependencies ?? {}),
    embedded: embeddedOf(),
    manifest,
    notices: Object.fromEntries(Object.entries(manifest).map(([name, bridge]) => [name, bundledBy(bridge)])),
    outputs: Object.fromEntries([...outputs, ...workerOutputs]),
    shipped: Object.fromEntries(
      ['assets', 'licenses'].flatMap((directory) =>
        existsSync(join(dist, directory))
          ? built(join(dist, directory)).map((name) => [`${directory}/${name}`, sha256(join(dist, directory, name))])
          : [],
      ),
    ),
    sources: loadsBySource,
    symlinks: packageFiles.symlinks,
  })}\n`,
)
