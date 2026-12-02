// The answers of `main`'s `src/utils/unit.ts` that logic-px-to-rem is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/px-to-rem/tests/javascript/corpus.mjs > crates/logic/px-to-rem/tests/javascript/corpus.json
import { pxToRem, remToPx, solvePxRem } from '../../../../../src/utils/unit.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Numbers are written as text: JSON has no Infinity or NaN, and `String` is the
// shortest text that reads back as the same number.
const show = (value) => String(value)
const attempt = (run) => {
  try {
    return { value: run() }
  } catch (error) {
    return { error: error.message }
  }
}

// What a visitor types, and where `toFixed(6)` and Rust's `{:.6}` differ: a
// half at the 6th place is exact for an odd number of 128ths.
const VALUES = [
  '16', '32', '8', '12.5', '1', '2', '3', '0.5', '0.75', '1.5', '100', '1000', '0', '-0', '-16', '-1', '0.1', '0.2', '0.3',
  '0.0625', '0.78125', '1e3', '1E3', '1e-7', '1e-6', '5e-7', '4e-7', '1e21', '1e22', '123456789012345680000', '1e300', '1e400',
  '.5', '5.', '+7', '0x10', '0b11', '0o17', 'Infinity', '-Infinity', 'NaN', 'abc', '16px', '1,5', '', ' ', ' 16 ', '\t8\n',
  '\u{feff}8', '\u0085 8', '1e', '.', '-',
]
const HALVES = []
for (let k = 1; k < 160; k += 2) HALVES.push(show(k / 128), show(-k / 128), show(1 + k / 128), show(1e6 + k / 128))
const BASES = ['16', '10', '20', '1', '2', '4', '0.5', '3', '7', '8', '12', '64', '128', '0', '-16', '1e-7', '1e21', 'Infinity', 'foo', '', ' ', ' 16 ', '16px', '0x10']

const conversions = []
const convert = (value, base) => {
  const [v, b] = [Number(value), Number(base)]
  const [rem, px] = [pxToRem(v, b), remToPx(v, b)]
  // `show` writes -0 as 0, so the sign is kept apart.
  conversions.push({ value, base, rem: show(rem), px: show(px), remNegative: Object.is(rem, -0), pxNegative: Object.is(px, -0) })
}
for (const value of VALUES) for (const base of BASES) convert(value, base)
for (const value of HALVES) for (const base of ['1', '2', '0.5']) convert(value, base)
// Past 2^33 the spacing of floats is more than 1e-6, so the rounded text can have two shortest forms, and JavaScript
// writes the one with the even last digit where the number is halfway between them.
for (const power of [31, 33, 36, 40, 44]) {
  for (const k of [1, 3, 5, 7, 9, 25, 63, 127]) {
    convert(show(2 ** power + k / 128), '1')
    convert(show(-(2 ** power) - k / 128), '1')
    convert(show(2 ** (power + 1) + k / 64), '2')
  }
}
// A half after the division or the product: a number of 128ths, scaled by the base.
for (let i = 0; i < 300; i += 1) {
  const base = pick([1, 2, 4, 8, 16, 32, 64, 0.5, 0.25])
  convert(show((1 + 2 * next(2000)) * base / 128), show(base))
  convert(show((1 + 2 * next(2000)) / 128 / base), show(base))
}
for (let i = 0; i < 700; i += 1) {
  const digits = (n) => Array.from({ length: n }, () => next(10)).join('')
  convert(`${next(3) === 0 ? '-' : ''}${digits(1 + next(4))}.${digits(1 + next(9))}`, pick([...BASES, `${digits(1 + next(2))}.${digits(next(4))}`]))
}

const solves = []
const solve = (input) => solves.push({ ...input, ...attempt(() => solvePxRem(input)) })
const nothing = { base: '16', lastEdited: 'px', px: '', rem: '' }
for (const source of ['px', 'rem', 'base']) {
  for (const lastEdited of ['px', 'rem']) {
    for (const value of VALUES) {
      solve({ ...nothing, source, lastEdited, px: value })
      solve({ ...nothing, source, lastEdited, rem: value })
      solve({ ...nothing, source, lastEdited, base: value, px: '32', rem: '2' })
      solve({ ...nothing, source, lastEdited, base: value, px: '', rem: '' })
    }
  }
}
for (let i = 0; i < 1200; i += 1) {
  solve({
    base: pick(BASES),
    lastEdited: pick(['px', 'rem']),
    px: pick(next(2) === 0 ? VALUES : HALVES),
    rem: pick(next(2) === 0 ? VALUES : HALVES),
    source: pick(['px', 'rem', 'base']),
  })
}

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"conversions":[\n${lines(conversions)}\n],\n"solves":[\n${lines(solves)}\n]}`)
