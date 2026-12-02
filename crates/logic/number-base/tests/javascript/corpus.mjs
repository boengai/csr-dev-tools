// The answers of `main`'s number base functions that logic-number-base is held to
// (tests/javascript.rs): `convertBase` and `isValidForBase` of `src/utils/number-base.ts`, which are
// the `wasm/pkg/number-base` package (build it with `wasm/scripts/build.sh --dev number-base`), and
// what `NumberBaseConverter.tsx` does with them when a box is typed in. Regenerate the corpus with
// Node:
//   node crates/logic/number-base/tests/javascript/corpus.mjs > crates/logic/number-base/tests/javascript/corpus.json
import { readFile } from 'node:fs/promises'

import init, { convert_base, is_valid_for_base } from '../../../../../wasm/pkg/number-base/number-base.js'

const wasm = new URL('../../../../../wasm/pkg/number-base/number-base_bg.wasm', import.meta.url)
await init({ module_or_path: await readFile(wasm) })

// `src/wasm/number-base.ts`, without the lazy load.
const convertBase = (value, fromBase, toBase) => convert_base(value, fromBase, toBase)
const isValidForBase = (value, base) => is_valid_for_base(value, base)

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const U128_MAX = (1n << 128n) - 1n
const big = (value, radix) => value.toString(radix)

// What a visitor types: numbers in each base, at every size, and what is no number.
const VALUES = [
  '', ' ', '  ', '\t', '\n', '\r\n', '\u{feff}', '\u{85}', '\u{a0}', '\u{3000}', '\u{2028}', '\u{200b}', '\u{1680}',
  '0', '00', '000', '1', '01', '10', '11', '101010', '0101', '2', '7', '8', '9', '52', '42', '255', '256', '2a', '2A', 'ff', 'FF', 'fF', 'g', 'G', 'z', 'Z',
  '1111111111111111', '777', '1000', '4096', '65535', '65536', 'ffff', 'deadbeef', 'DEADBEEF', 'cafe', 'zz', 'zzzz',
  '9007199254740991', '9007199254740992', '9007199254740993', '20000000000001', '1fffffffffffff', '4294967295', '4294967296', 'ffffffff',
  '18446744073709551615', '18446744073709551616', 'ffffffffffffffff', '10000000000000000',
  big(U128_MAX, 10), big(U128_MAX + 1n, 10), big(U128_MAX - 1n, 10), big(U128_MAX, 16), big(U128_MAX + 1n, 16), big(U128_MAX, 2), big(U128_MAX + 1n, 2),
  big(U128_MAX, 8), big(U128_MAX + 1n, 8), big(U128_MAX, 36), big(U128_MAX + 1n, 36), '1'.repeat(128), '1'.repeat(129), '1'.repeat(200), '9'.repeat(39), '9'.repeat(40), '9'.repeat(100),
  '0'.repeat(300), `${'0'.repeat(300)}1`, `${'0'.repeat(200)}ff`, `${'0'.repeat(129)}${'1'.repeat(128)}`, `1${'0'.repeat(127)}`, `1${'0'.repeat(128)}`,
  ' 42 ', '\t42\n', '\u{a0}42\u{3000}', '\u{feff}42', '42\u{feff}', '\u{85}42', '42\u{85}', '4 2', '4\t2', '4\n2',
  '-1', '-0', '+1', '+0', '--1', '1-', '0x2a', '0X2A', '0b101', '0o52', '0x', '#ff', '$ff', 'ff h', 'ffh', '1e3', '1E3', '1.5', '.5', '5.', '1,000', '1_000', '1 000', '1/2', '1:2', '/', ':', '@', '[', '`', '{', '~',
  '١٢', '１２', '٣', 'é', 'É', 'ß', '😀', '1😀', '漢', 'ǅ', 'İ', 'ı', 'K', 'ſ', '\u0000', '\u{7f}', '4\u00002',
  'Infinity', 'NaN', 'null', 'undefined', 'true', '0.0', '00.0',
]
for (let i = 0; i < 400; i += 1) {
  const radix = pick([2, 8, 10, 16, 36])
  const digits = '0123456789abcdefghijklmnopqrstuvwxyz'.slice(0, radix)
  let text = ''
  for (let j = 0, length = 1 + next(45); j < length; j += 1) text += pick([...digits, ...digits, ...digits.toUpperCase(), ' ', '-', 'g', '.'])
  VALUES.push(text)
}

// Numbers of each box's base, up to past `u128::MAX` in every one of them, in either case.
for (const radix of [2, 8, 10, 16]) {
  const digits = '0123456789abcdef'.slice(0, radix)
  for (let i = 0; i < 80; i += 1) {
    let text = ''
    for (let j = 0, length = 1 + next(radix === 2 ? 135 : radix === 8 ? 46 : radix === 10 ? 41 : 34); j < length; j += 1) text += pick(digits)
    VALUES.push(radix === 16 && next(2) === 0 ? text.toUpperCase() : text)
  }
}

const BASES = [2, 8, 10, 16]
const OTHER_BASES = [0, 1, 3, 7, 9, 11, 12, 20, 32, 35, 36, 37, 100, 4294967295]
const attempt = (run) => {
  try {
    return { out: run() }
  } catch (error) {
    return { error: error.message }
  }
}

// `convertBase` between the four bases and the rest, and `isValidForBase` for every base.
const converts = []
for (const value of VALUES) {
  for (const from of BASES) {
    for (const to of BASES) converts.push({ value, from, to, ...attempt(() => convertBase(value, from, to)) })
  }
  for (let i = 0; i < 4; i += 1) {
    const from = pick([...OTHER_BASES, ...OTHER_BASES, 2, 36, 16, 10])
    const to = pick([...OTHER_BASES, ...OTHER_BASES, 2, 36, 16, 10])
    converts.push({ value, from, to, ...attempt(() => convertBase(value, from, to)) })
  }
}
const valids = []
for (const value of VALUES) {
  for (const base of [...BASES, 3, 11, 35, 36, 37, 0, 1]) valids.push({ value, base, valid: isValidForBase(value, base) })
}

// `NumberBaseConverter.tsx`: `BASE_FIELDS`, `handleChange` and the computation, as written there
// (they sit inside the component and cannot be imported), run against the functions above. Each step
// is a box typed in, and its answer is the four boxes and the status line once the pause is over.
const BASE_FIELDS = [
  { base: 2, name: 'binary' },
  { base: 8, name: 'octal' },
  { base: 10, name: 'decimal' },
  { base: 16, name: 'hex' },
]
const EMPTY_VALUES = { binary: '', decimal: '', hex: '', octal: '' }
const compute = ({ val, fromBase, fromName }) => {
  if (!isValidForBase(val, fromBase)) {
    throw new Error(`Invalid character for base ${fromBase.toString()}`)
  }
  const newValues = {}
  try {
    for (const field of BASE_FIELDS) {
      if (field.name === fromName) {
        newValues[field.name] = val
      } else {
        newValues[field.name] = convertBase(val, fromBase, field.base)
      }
    }
  } catch {
    throw new Error('Conversion failed — please check your input')
  }
  return { values: newValues }
}
const session = (steps) => {
  let values = EMPTY_VALUES
  let error = null
  const answers = []
  for (const [index, val] of steps) {
    const field = BASE_FIELDS[index]
    if (val.trim().length === 0) {
      values = EMPTY_VALUES
    } else {
      values = { ...values, [field.name]: val }
    }
    const input = { val, fromBase: field.base, fromName: field.name }
    if (input.val.trim().length === 0) {
      error = null
    } else {
      try {
        values = compute(input).values
        error = null
      } catch (err) {
        error = err.message
        const prev = values
        values = { ...EMPTY_VALUES, [input.fromName]: prev[input.fromName] ?? '' }
      }
    }
    answers.push({ index, value: val, boxes: BASE_FIELDS.map((f) => values[f.name]), error })
  }
  return answers
}

const sessions = []
for (const value of VALUES) {
  for (let index = 0; index < 4; index += 1) sessions.push(session([[index, value]]))
}
for (let i = 0; i < 1500; i += 1) {
  const steps = []
  for (let j = 0, length = 2 + next(3); j < length; j += 1) steps.push([next(4), pick(VALUES)])
  sessions.push(session(steps))
}

process.stdout.write(`${JSON.stringify({ converts, sessions, valids })}\n`)
