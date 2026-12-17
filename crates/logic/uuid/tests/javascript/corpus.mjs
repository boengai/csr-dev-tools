// The answers logic-uuid is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/uuid/tests/javascript/corpus.mjs > crates/logic/uuid/tests/javascript/corpus.json
//
// Counts: `main`'s `src/wasm/uuid.ts` holds a count with one expression. It is
// read out of that file and run here, so the corpus is what `main` answers.
// Bytes: `main` hands them to `logic-uuid` itself (the `wasm/` crate), so there
// is no JavaScript of `main`'s to ask. `reference` below is RFC 9562 §5.4 written
// the other way round, with bit operations and `toString(16)`, to hold the
// formatting to something that shares no code with it.
import { readFileSync } from 'node:fs'

const source = readFileSync(new URL('../../../../../src/wasm/uuid.ts', import.meta.url), 'utf8')
const clamp = source.match(/Math\.max\(1, Math\.min\(100, Math\.floor\(count\) \|\| 1\)\)/)
if (!clamp) throw new Error('src/wasm/uuid.ts no longer clamps the count that way: update the corpus')
const held = new Function('count', `return ${clamp[0]}`)

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

// A count is written as text: JSON has no Infinity or NaN, and `String` is the
// shortest text that reads back as the same number.
const COUNTS = [
  'NaN', 'Infinity', '-Infinity', '0', '-0', '1', '2', '3', '5.7', '10', '50', '99', '100', '101', '150', '1000', '-1', '-100',
  '0.5', '0.9999999999999999', '1.0000000000000002', '1.9999999999999998', '99.99999999999999', '100.00000000000001',
  '100.99999999999999', '1e21', '1e300', '1.7976931348623157e308', '-1e300', '5e-324', '-5e-324', '2147483647', '2147483648',
  '4294967296', '9007199254740993', '-2147483648', '-2147483649',
]
for (let n = -5; n <= 105; n += 1) COUNTS.push(String(n), String(n + 0.5), String(n + 0.999))
for (let i = 0; i < 300; i += 1) COUNTS.push(String((next(40000) - 10000) / 100))
const counts = [...new Set(COUNTS)].map((input) => ({ input, count: held(Number(input)) }))

const reference = (bytes) => {
  const b = [...bytes]
  b[6] = (b[6] & 0x0f) | 0x40
  b[8] = (b[8] & 0x3f) | 0x80
  const hex = b.map((byte) => byte.toString(16).padStart(2, '0')).join('')
  return [hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join('-')
}
const FIXED = [
  Array(16).fill(0), Array(16).fill(255), Array(16).fill(15), Array(16).fill(240), Array(16).fill(63), Array(16).fill(192),
  Array.from({ length: 16 }, (_, i) => i), Array.from({ length: 16 }, (_, i) => 255 - i),
  Array.from({ length: 16 }, (_, i) => 1 << (i % 8)),
]
const draws = [...FIXED]
for (let i = 0; i < 500; i += 1) draws.push(Array.from({ length: 16 }, () => next(256)))
const uuids = draws.map((bytes) => ({ bytes, uuid: reference(bytes) }))

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"counts":[\n${lines(counts)}\n],\n"uuids":[\n${lines(uuids)}\n]}`)
