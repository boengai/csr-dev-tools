// The answers of `main`'s Protobuf Codec that the Rust port is held to
// (tests/codec_javascript.rs): what the `parsers` wasm of `main`
// (`wasm-pack --target nodejs`) answers to `encode_protobuf`,
// `decode_protobuf` and `detect_protobuf_format`, which are the calls that
// `src/wasm/parsers.ts` makes for the Codec (`encodeProtobuf`,
// `decodeProtobuf`, `detectProtobufFormat`).
//
// Regenerate the corpus with Node 24, over `main`'s wasm/ at the commit the
// corpus names, built with `wasm-pack build wasm/crates/parsers --release
// --target nodejs --out-dir <dir> --out-name parsers`:
//   MAIN_PARSERS_PKG=<dir>/parsers.js node crates/logic/parsers/tests/javascript/codec_corpus.mjs > crates/logic/parsers/tests/javascript/codec_corpus.json
import { createRequire } from 'node:module'

import {
  BAD_SCHEMAS,
  DECODE_SCHEMAS,
  ENCODES,
  FORMATS,
  MESSAGE_FOR_WIRE,
  RAW_INPUTS,
  SCHEMAS,
  TEMPLATES,
  WIRE,
} from './codec_cases.mjs'

const require = createRequire(import.meta.url)
const PACKAGE = process.env.MAIN_PARSERS_PKG
if (!PACKAGE) throw new Error('MAIN_PARSERS_PKG is the parsers.js that wasm-pack wrote')

// A fresh instance for each call, so that one that traps cannot spoil the next.
const wasm = () => {
  delete require.cache[require.resolve(PACKAGE)]
  return require(PACKAGE)
}

let seed = 20261206
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

// A long text as the corpus keeps it: its length (in UTF-16 units), both ends
const KEEP = 2000
// and a checksum of every unit between them (FNV-1a over the UTF-16 units).
const checksum = (text) => {
  let hash = 2166136261
  for (let i = 0; i < text.length; i += 1) hash = Math.imul(hash ^ text.charCodeAt(i), 16777619) >>> 0
  return hash
}
const kept = (text) =>
  text.length <= KEEP
    ? text
    : { head: text.slice(0, 160), length: text.length, sum: checksum(text), tail: text.slice(-160) }

const call = (fn, args) => {
  try {
    return { answer: kept(wasm()[fn](...args)) }
  } catch (error) {
    // A trap, or a stack that ran out.
    return { trap: String(error).split('\n')[0] }
  }
}

const cases = []
const add = (name, fn, args, options = {}) => {
  const { template, n, ...rest } = options
  const entry = { name, fn, args: template ? [] : args, ...(template ? { template, n, with: args } : {}), ...rest }
  const actual = template ? templateArgs(entry) : args
  cases.push({ ...entry, expected: call(fn, actual) })
}

// The inputs built again by the test from their template.
const templateArgs = ({ template, n, with: fixed }) => {
  const built = TEMPLATES[template](n)
  return fixed.map((arg) => (arg === '$') ? built : arg)
}

const hexToBinary = (hex) => String.fromCharCode(...(hex.match(/../g) ?? []).map((byte) => parseInt(byte, 16)))
const hexToBase64 = (hex) => Buffer.from(hex, 'hex').toString('base64')

// Encode: every case as hex, the first few in the other formats too.
const successes = []
for (const [index, [name, schema, message, json]] of ENCODES.entries()) {
  add(`encode ${name} hex`, 'encode_protobuf', [schema, message, json, 'hex'])
  const last = cases[cases.length - 1].expected
  if (last.answer !== undefined && typeof last.answer === 'string' && JSON.parse(last.answer).success) {
    successes.push({ name, schema, message, hex: JSON.parse(last.answer).output })
  }
  if (index < 3 || name.includes('full') || name.includes('all')) {
    for (const format of ['base64', 'binary']) add(`encode ${name} ${format}`, 'encode_protobuf', [schema, message, json, format])
  }
}
for (const format of ['', 'HEX', 'Hex', 'bogus', 'utf8', ' hex']) {
  add(`encode format ${JSON.stringify(format)}`, 'encode_protobuf', [SCHEMAS.SCALARS, 'M', '{"s":"a","i32":5}', format])
}
for (const [name, schema] of BAD_SCHEMAS) {
  add(`encode bad schema ${name}`, 'encode_protobuf', [schema, 'M', '{}', 'hex'])
  add(`decode bad schema ${name}`, 'decode_protobuf', [schema, 'M', '0a00', 'hex'])
}
// A schema that is padded.
add('encode padded schema', 'encode_protobuf', [`\n\n  ${SCHEMAS.EMPTY}  \n`, 'E', '{}', 'hex'])
add('decode padded schema', 'decode_protobuf', [`\n\n  ${SCHEMAS.EMPTY}  \n`, 'E', '', 'hex'])

// JSON that nests deeper and deeper.
for (const depth of [1, 10, 64, 100, 127, 128, 129, 130, 200, 1000, 20000]) {
  add(`encode json depth ${depth}`, 'encode_protobuf', [SCHEMAS.SELF, 'A', '$', 'hex'], { template: 'jsonDepth', n: depth })
}
for (const depth of [10, 128, 129, 500]) {
  add(`encode json array depth ${depth}`, 'encode_protobuf', [SCHEMAS.SELF, 'A', '$', 'hex'], { template: 'jsonArrayDepth', n: depth })
}
for (const count of [10, 1000, 20000]) {
  add(`encode tags ${count}`, 'encode_protobuf', [SCHEMAS.PERSON, 'Person', '$', 'base64'], { template: 'wideJson', n: count })
}
// Schemas that are deep, or have a lot in them.
for (const depth of [10, 127, 128, 129, 1000]) {
  add(`encode schema depth ${depth}`, 'encode_protobuf', ['$', 'A', '{}', 'hex'], { template: 'schemaDepth', n: depth })
  add(`decode schema depth ${depth}`, 'decode_protobuf', ['$', 'A', '0801', 'hex'], { template: 'schemaDepth', n: depth })
}
for (const count of [100, 3000]) {
  add(`encode schema messages ${count}`, 'encode_protobuf', ['$', 'M0', '{"a":1}', 'hex'], { template: 'schemaMany', n: count })
  add(`encode schema fields ${count}`, 'encode_protobuf', ['$', 'M', '{"f0":1,"f99":2}', 'hex'], { template: 'schemaFields', n: count })
}

// Decode what the encoder wrote, in each format.
for (const { name, schema, message, hex } of successes) {
  add(`decode round trip ${name} hex`, 'decode_protobuf', [schema, message, hex, 'hex'])
}
for (const { name, schema, message, hex } of successes.filter((_, i) => i % 4 === 0)) {
  add(`decode round trip ${name} base64`, 'decode_protobuf', [schema, message, hexToBase64(hex), 'base64'])
  add(`decode round trip ${name} binary`, 'decode_protobuf', [schema, message, hexToBinary(hex), 'binary'])
}

// Wire bytes the encoder never writes.
for (const [name, hex] of WIRE) {
  for (const [short, schema, message] of MESSAGE_FOR_WIRE.slice(0, 4)) {
    add(`decode wire ${name} as ${short}`, 'decode_protobuf', [schema, message, hex, 'hex'])
  }
}
// What a text field is given, in each format.
for (const [name, text] of RAW_INPUTS) {
  for (const format of FORMATS) add(`decode input ${name} ${format}`, 'decode_protobuf', [SCHEMAS.SCALARS, 'M', text, format])
  add(`detect ${name}`, 'detect_protobuf_format', [text])
}
for (const [name, hex] of WIRE.slice(0, 30)) {
  add(`detect wire ${name}`, 'detect_protobuf_format', [hex])
  add(`detect bytes ${name}`, 'detect_protobuf_format', [hexToBinary(hex.replace(/[^0-9a-f]/gi, '').slice(0, hex.replace(/[^0-9a-f]/gi, '').length & ~1))])
}
for (const text of ['0a', '0A', 'abcdef', 'ABCDEF', 'abc', 'abcd', 'AbCd', 'xyz', 'deadbeef', 'DEADBEEF', ' 0a0b', '0a0b ', '0a 0b', 'aa', 'zz', 'a', '', '0', '00', 'Zg==', 'Zm9v', 'Zm9vYg==', 'Zm9vYg', 'abcdefg', '\n', '\t0a', 'ef', 'efbb', 'ABC', '1234', '12345678', 'cafe', 'face', 'CAFE', 'beef', 'FEED']) {
  add(`detect text ${JSON.stringify(text)}`, 'detect_protobuf_format', [text])
}
for (const length of [1, 2, 3, 7, 8, 9, 16, 64, 100, 1001]) {
  add(`detect hex-like ${length}`, 'detect_protobuf_format', ['ab'.repeat(length).slice(0, length)])
  add(`detect base64-like ${length}`, 'detect_protobuf_format', ['Qm'.repeat(length).slice(0, length)])
}

// The other schemas: each message of each, one wire.
for (const [short, schema, message] of DECODE_SCHEMAS) {
  for (const hex of ['', '0a0141', '0801', '1203616263', '5a00', '2a00', '08ff01']) {
    add(`decode ${short} ${hex || 'nothing'}`, 'decode_protobuf', [schema, message, hex, 'hex'])
  }
}
// A message that is not there, by each spelling.
for (const name of ['', 'M', 'm', 'Person', 'demo.v1.Person', '.Person', 'Phone', 'Person.Phone', ' Person', 'Status', 'Kind', 'C', 'B', 'Y', 'X']) {
  for (const schema of [SCHEMAS.PERSON, SCHEMAS.NESTED, SCHEMAS.DUP]) {
    add(`decode message ${JSON.stringify(name)} in ${schema.length}`, 'decode_protobuf', [schema, name, '0a0141', 'hex'])
  }
}

// Every prefix of some real encodings, and seeded changes to them.
const pick = successes.filter((s) => ['scalars full', 'person full', 'packed all', 'nested deep', 'maps all', 'self nested', 'proto2 all'].includes(s.name))
for (const { name, schema, message, hex } of pick) {
  const stride = 2 * Math.max(1, Math.floor(hex.length / 2 / 40))
  for (let at = 1; at < hex.length; at += stride) add(`decode cut ${name} ${at}`, 'decode_protobuf', [schema, message, hex.slice(0, at + 1), 'hex'], { })
}
for (const { name, schema, message, hex } of pick) {
  for (let index = 0; index < 25; index += 1) {
    const bytes = hex.match(/../g) ?? []
    const at = next(bytes.length)
    const how = next(4)
    if (how === 0) bytes[at] = next(256).toString(16).padStart(2, '0')
    else if (how === 1) bytes.splice(at, 1)
    else if (how === 2) bytes.splice(at, 0, next(256).toString(16).padStart(2, '0'))
    else bytes[at] = (parseInt(bytes[at], 16) ^ (1 << next(8))).toString(16).padStart(2, '0')
    add(`decode mutation ${name} ${index}`, 'decode_protobuf', [schema, message, bytes.join(''), 'hex'])
  }
}
// Random bytes.
for (let index = 0; index < 60; index += 1) {
  const length = 1 + next(40)
  const hex = Array.from({ length }, () => next(256).toString(16).padStart(2, '0')).join('')
  const [short, schema, message] = MESSAGE_FOR_WIRE[next(MESSAGE_FOR_WIRE.length)]
  add(`decode random ${index} as ${short}`, 'decode_protobuf', [schema, message, hex, 'hex'])
}

// Wire data that nests deeper and deeper, and is large.
for (const depth of [1, 10, 64, 100, 127, 128, 129, 130, 200, 1000, 5000]) {
  add(`decode wire depth ${depth}`, 'decode_protobuf', [SCHEMAS.SELF, 'A', '$', 'hex'], { template: 'selfDepthHex', n: depth })
}
for (const size of [100, 70000, 1000000]) {
  add(`decode big string ${size}`, 'decode_protobuf', [SCHEMAS.SCALARS, 'M', '$', 'hex'], { template: 'bigHex', n: size })
}
for (const count of [100, 20000]) {
  add(`decode many fields ${count}`, 'decode_protobuf', [SCHEMAS.SCALARS, 'M', '$', 'hex'], { template: 'manyFields', n: count })
  add(`decode many unknown ${count}`, 'decode_protobuf', [SCHEMAS.SCALARS, 'M', '$', 'hex'], { template: 'manyUnknown', n: count })
}

const seen = new Set()
const unique = cases.filter((entry) => {
  const key = JSON.stringify([entry.fn, entry.args, entry.template, entry.n, entry.with])
  if (seen.has(key)) return false
  seen.add(key)
  return true
})
// A schema that a case uses as it is written here is kept once, by its name.
const byText = new Map(Object.entries(SCHEMAS).map(([name, text]) => [text, name]))
const named = (entry) => ({ ...entry, args: entry.args.map((arg) => (byText.has(arg) ? { schema: byText.get(arg) } : arg)), with: entry.with?.map((arg) => (byText.has(arg) ? { schema: byText.get(arg) } : arg)) })
const out = { cases: unique.map(named), schemas: SCHEMAS }
process.stdout.write(`{\n"schemas": ${JSON.stringify(SCHEMAS)},\n"cases": [\n${out.cases.map((entry) => JSON.stringify(entry)).join(',\n')}\n]}\n`)
