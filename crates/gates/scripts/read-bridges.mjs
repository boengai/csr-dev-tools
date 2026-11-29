#!/usr/bin/env node
// Reads the Engine bridges for the bridge output check (docs/quality/gates.md →
// "Engine bridges"): the manifest and the package's dependencies, what each
// source and output file loads, and the hashes of the outputs and of what the
// Dioxus build ships. It reads syntax trees, from Vite's own parser, because
// text such as `from` and `import(` is also in strings and grammar data. The
// `gates` crate judges what it prints (tests/bridge_outputs.rs).
// Usage: node crates/gates/scripts/read-bridges.mjs <bridges-package> <outputs> <dist>
import { createHash } from 'node:crypto'
import { readdirSync, readFileSync } from 'node:fs'
import { join, relative, sep } from 'node:path'
import { parseSync, Visitor } from 'vite'

const [packageDir, outputDir, dist] = process.argv.slice(2)
if (!dist) {
  process.stderr.write('usage: read-bridges.mjs <bridges-package> <outputs> <dist>\n')
  process.exit(2)
}

/**
 * Every file and symlink under `dir`, each as a `/`-separated path from it. A
 * link is listed apart and never followed, whatever it leads to.
 */
const walk = (dir, skip = () => false) => {
  const files = []
  const symlinks = []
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
/** A build's files, a link among them hashed as what it leads to. */
const built = (dir) => Object.values(walk(dir)).flat().sort()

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
const unwrapped = (node) => (WRAPPERS.has(node?.type) ? unwrapped(node.expression) : node)

/** The string a node always is, or undefined when it is computed. */
const fixedString = (node) => {
  const inner = unwrapped(node)
  if (inner?.type === 'Literal' && typeof inner.value === 'string') return inner.value
  if (inner?.type === 'TemplateLiteral' && inner.expressions.length === 0) return inner.quasis[0].value.cooked
  return undefined
}

/** Whether a node only names a value: a variable, or a property of one. */
const isName = (node) => {
  const inner = unwrapped(node)
  if (inner?.type === 'Identifier' || inner?.type === 'ThisExpression') return true
  if (inner?.type !== 'MemberExpression' || !isName(inner.object)) return false
  return !inner.computed || fixedString(inner.property) !== undefined || isName(inner.property)
}

/** The key a member access on `import.meta` reads: undefined for any other node, null for a computed key. */
const importMetaKey = (node) => {
  const object = unwrapped(node.object)
  if (object?.type !== 'MetaProperty' || object.meta.name !== 'import') return undefined
  return node.computed ? (fixedString(node.property) ?? null) : node.property.name
}

const isUrlConstructor = (callee) =>
  callee.type === 'Identifier'
    ? callee.name === 'URL'
    : callee.type === 'MemberExpression' && callee.property.name === 'URL'

/** What one file loads. A type-only import or re-export is erased, so it loads nothing. */
const loadsOf = (name, code) => {
  const { errors, program } = parseSync(name, code, { sourceType: 'module' })
  if (errors.length > 0) {
    throw new Error(`${name} does not parse: ${errors.map((error) => error.message).join('; ')}`)
  }
  const loads = { computedImports: [], expansions: [], fixedImports: [], imports: [], reexports: [] }
  const written = (node) => code.slice(node.start, node.end)
  // What Vite may turn into files of the bundle, leaving nothing for the other
  // lists: `import.meta.glob`, `require`, and an `import()` or module-relative
  // `new URL` of anything but a fixed string (listed on its own) or a name.
  const expands = (node) => loads.expansions.push(written(node))
  const reexport = (node) => {
    if (node.source && node.exportKind !== 'type') loads.reexports.push(node.source.value)
  }
  // Each `import.meta.url` in the file, and each `new URL` with a base: one is
  // module-relative when its base holds one of the former. Text that only spells
  // it, in a string, is no such node. A computed key may be `url`, so it counts
  // too.
  const moduleUrls = []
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

const parsed = (dir, name) => loadsOf(name, readFileSync(join(dir, name), 'utf8'))

// The sources that may ship: not the build tooling, nor a spec, nor an installed package.
const packageFiles = walk(packageDir, (name) => name === 'node_modules')
const sources = packageFiles.files.filter(
  (name) => /\.[cm]?[jt]sx?$/.test(name) && name !== 'build.ts' && !/\.spec\.[cm]?[jt]sx?$/.test(name),
)
const outputs = built(outputDir).map((name) => [
  name,
  { sha256: sha256(join(outputDir, name)), ...(/\.m?js$/.test(name) ? parsed(outputDir, name) : {}) },
])
const readJson = (name) => JSON.parse(readFileSync(join(packageDir, name), 'utf8'))

process.stdout.write(
  `${JSON.stringify({
    dependencies: Object.keys(readJson('package.json').dependencies ?? {}),
    manifest: readJson('bridges.json'),
    outputs: Object.fromEntries(outputs),
    shipped: Object.fromEntries(
      built(join(dist, 'assets')).map((name) => [`assets/${name}`, sha256(join(dist, 'assets', name))]),
    ),
    sources: Object.fromEntries(sources.map((name) => [name, parsed(packageDir, name)])),
    symlinks: packageFiles.symlinks,
  })}\n`,
)
