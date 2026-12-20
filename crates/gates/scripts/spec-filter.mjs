#!/usr/bin/env node
// Prints the Dioxus spec filter (e2e/parity/dioxus-filter.ts) for the `gates`
// crate to judge (tests/spec_filter.rs):
// - `rows`: JOURNEYS as Playwright sees it, in its own key order. Node runs the
//   TypeScript itself, so no hand-written parser has to guess what an
//   expression means.
// - `entries`: what the JOURNEYS object literal holds, from Vite's own parser,
//   with each one's line. Evaluating the object loses a key written twice, and
//   says nothing of lines. It also says whether each one's row is written out.
// - `outside`: the line of each piece of other code in the file.
// Usage: node crates/gates/scripts/spec-filter.mjs <filter.ts> > spec-filter.json
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

import { parseSync } from 'vite'

/**
 * A syntax tree node. oxc types its tree as a union of some 170 node types, which this script reads by
 * duck typing (`node.type === …`, then the fields of that type), so it takes a node as `any`.
 * @typedef {any} Node
 */

const [filter] = process.argv.slice(2)
if (!filter) {
  process.stderr.write('usage: spec-filter.mjs <filter.ts>\n')
  process.exit(2)
}
const path = resolve(filter)
const code = readFileSync(path, 'utf8')
const { errors, program } = parseSync(path, code, { sourceType: 'module' })
if (errors.length > 0) {
  throw new Error(`${filter} does not parse: ${errors.map((error) => error.message).join('; ')}`)
}

/** @param {Node} node */
const declaratorsOf = (node) => (node.type === 'ExportNamedDeclaration' ? (node.declaration?.declarations ?? []) : [])
/** @param {Node} declarator */
const isJourneys = (declarator) => declarator.id.name === 'JOURNEYS'
const declarator = program.body.flatMap(declaratorsOf).find(isJourneys)
const journeys = declarator?.init
if (journeys?.type !== 'ObjectExpression') {
  throw new Error(`${filter}: JOURNEYS must be exported as an object literal, so that its lines can be read`)
}

/**
 * The key a property names, or null for a spread, a computed key, a shorthand, a getter or a method.
 * @param {Node} property
 */
const keyOf = (property) => {
  if (property.type !== 'Property' || property.computed || property.shorthand || property.method) return null
  if (property.kind !== 'init') return null
  return property.key.type === 'Identifier' ? property.key.name : String(property.key.value)
}

/** @param {Node} value */
const isData = (value) =>
  value.type === 'ArrayExpression' ? value.elements.every((/** @type {Node} */ item) => item?.type === 'Literal') : value.type === 'Literal'

/**
 * Whether a row is data alone: an object of `grep` and `testMatch`, neither
 * twice, each a literal or an array of literals. What is worked out could be one
 * thing here and another in Playwright's run.
 * @param {Node} row
 */
const isWrittenOut = (row) => {
  if (row.type !== 'ObjectExpression') return false
  const keys = row.properties.map(keyOf)
  if (new Set(keys).size !== keys.length) return false
  return row.properties.every((/** @type {Node} */ field, /** @type {number} */ index) => ['grep', 'testMatch'].includes(keys[index]) && isData(field.value))
}

/** @param {Node} node */
const lineOf = (node) => code.slice(0, node.start).split('\n').length

// All but `import type` lines and the JOURNEYS declaration: any other code could
// replace or change what a line says, perhaps in some runs only. A plain import
// runs its module, so it is other code too.
const outside = program.body
  .flatMap((node) => {
    if (node.type === 'ImportDeclaration' && node.importKind === 'type') return []
    const declarators = declaratorsOf(node)
    return declarators.includes(declarator) ? declarators.filter((/** @type {Node} */ other) => other !== declarator) : [node]
  })
  .map(lineOf)

// What may follow an entry on its line: its comma and comments. A block comment
// ends at its first `*/`, so two of them cannot hide the code between.
const TRAILING = /^(?:\s|,|\/\*(?:(?!\*\/).)*\*\/)*(?:\/\/.*)?$/

const lines = code.split('\n')
const entries = journeys.properties.map((/** @type {Node} */ property) => {
  const line = lineOf(property)
  const written = code.slice(property.start, property.end)
  const text = /** @type {string} */ (lines[line - 1]).trim()
  // Alone: the line is the entry, with at most its comma and comments after it.
  const alone = text.startsWith(written) && TRAILING.test(text.slice(written.length))
  const tool = keyOf(property)
  return { alone, line, tool, writtenOut: tool !== null && isWrittenOut(property.value) }
})

const { JOURNEYS } = await import(pathToFileURL(path).href)
const rows = Object.entries(JOURNEYS).map(([tool, row]) => ({
  grep: row.grep instanceof RegExp ? { flags: row.grep.flags, source: row.grep.source } : null,
  testMatch: row.testMatch ?? [],
  tool,
}))

process.stdout.write(`${JSON.stringify({ entries, outside, rows })}\n`)
