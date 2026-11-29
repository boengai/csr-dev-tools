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

/** Every file under `dir`, as `/`-separated paths from it. */
const walk = (dir, skip = () => false) => {
  const visit = (current) =>
    readdirSync(current, { withFileTypes: true }).flatMap((entry) => {
      if (skip(entry.name)) return []
      const path = join(current, entry.name)
      return entry.isDirectory() ? visit(path) : [relative(dir, path).split(sep).join('/')]
    })
  return visit(dir).sort()
}

const sha256 = (path) => createHash('sha256').update(readFileSync(path)).digest('hex')
const unwrapped = (node) => (node?.type === 'ParenthesizedExpression' ? unwrapped(node.expression) : node)

/** The string a node always is, or undefined when it is computed. */
const fixedString = (node) => {
  const inner = unwrapped(node)
  if (inner?.type === 'Literal' && typeof inner.value === 'string') return inner.value
  if (inner?.type === 'TemplateLiteral' && inner.expressions.length === 0) return inner.quasis[0].value.cooked
  return undefined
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
  const loads = { computedImports: [], fixedImports: [], imports: [], metaUrls: [], reexports: [] }
  const reexport = (node) => {
    if (node.source && node.exportKind !== 'type') loads.reexports.push(node.source.value)
  }
  new Visitor({
    ExportAllDeclaration: reexport,
    ExportNamedDeclaration: reexport,
    ImportDeclaration: (node) => {
      if (node.importKind !== 'type') loads.imports.push(node.source.value)
    },
    ImportExpression: (node) => {
      const target = fixedString(node.source)
      if (target === undefined) loads.computedImports.push(code.slice(node.start, node.end))
      else loads.fixedImports.push(target)
    },
    NewExpression: (node) => {
      const [first, base] = node.arguments
      const target = fixedString(first)
      if (target === undefined || !base || !isUrlConstructor(node.callee)) return
      if (/\bimport\s*\.\s*meta\b/.test(code.slice(base.start, base.end))) loads.metaUrls.push(target)
    },
  }).visit(program)
  return loads
}

const parsed = (dir, name) => loadsOf(name, readFileSync(join(dir, name), 'utf8'))

// The sources that may ship: not the build tooling, nor a spec, nor an installed package.
const sources = walk(packageDir, (name) => name === 'node_modules').filter(
  (name) => /\.[cm]?[jt]sx?$/.test(name) && name !== 'build.ts' && !/\.spec\.[cm]?[jt]sx?$/.test(name),
)
const outputs = walk(outputDir).map((name) => [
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
      walk(join(dist, 'assets')).map((name) => [`assets/${name}`, sha256(join(dist, 'assets', name))]),
    ),
    sources: Object.fromEntries(sources.map((name) => [name, parsed(packageDir, name)])),
  })}\n`,
)
