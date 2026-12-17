// The answers of `main`'s Protobuf to JSON that the Rust port is held to
// (tests/javascript.rs): for each schema, what `parseProtobufSchema` (the
// `parsers` wasm of `main`, `wasm-pack --target nodejs`) read, and what the page
// shows of each entry: `buildBrowsableEntries`, `generateSampleJson`,
// `annotateJsonWithEnums` and the JSON that Copy takes
// (`src/utils/protobuf-to-json.ts`, `src/components/feature/code/ProtobufToJson.tsx`).
//
// Regenerate the corpus with Node 24, over `main`'s wasm/ at the commit the
// corpus names, built with `wasm-pack build wasm/crates/parsers --release
// --target nodejs --out-dir <dir> --out-name parsers`:
//   MAIN_PARSERS_PKG=<dir>/parsers.js node crates/logic/parsers/tests/javascript/corpus.mjs > crates/logic/parsers/tests/javascript/corpus.json
import { createRequire } from 'node:module'

import { annotateJsonWithEnums, buildBrowsableEntries } from '../../../../../src/utils/protobuf-to-json.ts'
import { HAND, SAMPLE, STOPS, TEMPLATES } from './cases.mjs'

const require = createRequire(import.meta.url)
const PACKAGE = process.env.MAIN_PARSERS_PKG
if (!PACKAGE) throw new Error('MAIN_PARSERS_PKG is the parsers.js that wasm-pack wrote')

// A fresh instance for each schema, so that one that traps cannot spoil the next.
const wasm = () => {
  delete require.cache[require.resolve(PACKAGE)]
  return require(PACKAGE)
}

// Seeded, so the corpus is the same on every run.
let seed = 20261204
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

// What the page does with a message: the sample from the wasm, matched by name.
const sample = (parsers, message, schema) => {
  const schemaJson = JSON.stringify({ enums: schema.enums, messages: schema.messages, package: null, syntax: null })
  return JSON.parse(parsers.generate_sample_json_from_schema(schemaJson, message.name))
}

const collectAllEnumsFlat = (schema) => {
  const result = [...schema.enums]
  const traverse = (messages) => {
    for (const message of messages) {
      result.push(...message.nestedEnums)
      traverse(message.nestedMessages)
    }
  }
  traverse(schema.messages)
  return result
}

const detail = (parsers, schema, entry) => {
  try {
    if (entry.kind === 'enum') {
      const json = JSON.stringify({ name: entry.enumInfo.name, values: entry.enumInfo.values }, null, 2)
      return { copy: json, display: json }
    }
    const json = sample(parsers, entry.messageInfo, schema)
    return { copy: JSON.stringify(json, null, 2), display: annotateJsonWithEnums(json, entry.messageInfo, schema) }
  } catch (error) {
    return { failed: String(error) }
  }
}

// A long text as what the test compares it by: its length and both ends.
const digest = (text) => ({ head: text.slice(0, 160), length: text.length, tail: text.slice(-160) })
const digested = (shown) =>
  shown.failed === undefined ? { copy: digest(shown.copy), display: digest(shown.display) } : shown

const read = (source, { full, only }) => {
  let parsers
  try {
    parsers = wasm()
    const result = JSON.parse(parsers.parse_protobuf_schema(source))
    if (!result.success) return { error: result.error, kind: 'error', line: result.line }
    const entries = buildBrowsableEntries(result.schema)
    const picked = only === undefined ? entries : [...entries.slice(0, only), ...entries.slice(Math.max(only, entries.length - only))]
    const details = {}
    for (const entry of picked) {
      if (details[entry.fullName] !== undefined) continue
      const shown = detail(parsers, result.schema, entry)
      details[entry.fullName] = full ? shown : digested(shown)
    }
    const listed = entries.map((entry) => ({ fullName: entry.fullName, kind: entry.kind, name: entry.name }))
    // The whole list, or for a long one its count and both ends.
    return {
      details,
      entries: full ? { all: listed, count: listed.length } : { count: listed.length, head: listed.slice(0, 3), tail: listed.slice(-3) },
      kind: 'ok',
    }
  } catch (error) {
    // A trap, or a stack that ran out.
    return { kind: 'trap', message: String(error).split('\n')[0] }
  }
}

const cases = []
const known = new Set()
const add = (name, source, options = {}) => {
  if (known.has(source) && !options.keep) return
  known.add(source)
  const { template, n, ...rest } = options
  cases.push({ name, ...(template ? { n, template } : { source }), expected: read(source, rest) })
}

for (const [name, source] of HAND) add(name, source, { full: true })
for (const [index, source] of STOPS.entries()) add(`stops ${index}`, source, { full: true })

// Every prefix of the sample, cut where it stops partway through a statement.
for (let at = 1; at < SAMPLE.length; at += 23) add(`sample prefix ${at}`, SAMPLE.slice(0, at), { only: 4 })

// The sample and the oddest hand cases, mutated: a span cut out, a character
// replaced, a token doubled.
const PARTS = ['{', '}', ';', '=', '<', '>', '[', ']', '(', ')', '"', ',', '.', 'message', 'enum', 'oneof', 'map', 'repeated', 'optional', '1', 'x', '/*', '//', '\n']
const bases = [SAMPLE, ...HAND.slice(1, 20).map(([, source]) => source)]
for (let index = 0; index < 220; index += 1) {
  const base = bases[next(bases.length)]
  const at = next(base.length)
  const how = next(3)
  const mutated =
    how === 0 ? base.slice(0, at) + base.slice(at + 1 + next(20))
    : how === 1 ? base.slice(0, at) + PARTS[next(PARTS.length)] + base.slice(at + 1)
    : base.slice(0, at) + PARTS[next(PARTS.length)] + base.slice(at)
  add(`mutation ${index}`, mutated, { only: 4 })
}

// Big ones. Each is built again from its template, and the page's answer is
// kept by its size and ends.
const BIG = [
  ['fan', 4], ['fan', 12], ['fan', 16], ['fan', 25], ['fan', 40],
  ['chain', 10], ['chain', 100], ['chain', 127], ['chain', 128], ['chain', 129], ['chain', 200], ['chain', 1000], ['chain', 3000], ['chain', 8000],
  ['nest', 10], ['nest', 100], ['nest', 128], ['nest', 129], ['nest', 500], ['nest', 5000],
  ['wide', 100], ['wide', 2000],
  ['fields', 100], ['fields', 3000],
  ['values', 100], ['values', 2000],
  ['hints', 10], ['hints', 2000],
  ['junk', 3], ['junk', 2000],
]
for (const [template, n] of BIG) add(`${template} ${n}`, TEMPLATES[template](n), { keep: true, n, only: 3, template })

process.stdout.write(`[\n${cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]\n`)
