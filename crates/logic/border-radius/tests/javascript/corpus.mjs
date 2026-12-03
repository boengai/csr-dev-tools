// The answers of `main`'s `src/utils/border-radius.ts` that logic-border-radius is
// held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/border-radius/tests/javascript/corpus.mjs > crates/logic/border-radius/tests/javascript/corpus.json
//
// `generateBorderRadiusCss` is `main`'s own, imported. The handler of a slider
// (`update` in `BorderRadiusGenerator.tsx`) sits inside the component and cannot
// be imported, so its one line, `Number(value)`, is copied here.
import { generateBorderRadiusCss } from '../../../../../src/utils/border-radius.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// A number is written as text, as `String` writes it, with `-0` kept: JSON has
// no NaN, no Infinity and no negative zero.
const text = (n) => (Object.is(n, -0) ? '-0' : String(n))

const numbers = [
  0, -0, 1, 2, 3, 5, 8, 10, 20, 30, 40, 50, 100, 101, 250, -1, -10, 0.5, 1.5, 2.25, 0.1, 0.2, 1e21, 1e-7, 1.5e-7,
  1e100, 12345678901234567890, 0.000001, 1 / 3, -1e21, 5e-324, Infinity, -Infinity, NaN,
]
// A few distinct values make equal radii common, which is what the shorthands turn on.
const small = [8, 8, 8, 10, 10, 20, 0, -0, 5, NaN]

const radii = []
const add = (config) => radii.push({
  asymmetric: config.asymmetric,
  h: [config.topLeft, config.topRight, config.bottomRight, config.bottomLeft].map(text),
  v: [config.topLeftV, config.topRightV, config.bottomRightV, config.bottomLeftV].map(text),
  value: generateBorderRadiusCss(config),
})
const config = (asymmetric, h, v) => ({
  asymmetric, topLeft: h[0], topRight: h[1], bottomRight: h[2], bottomLeft: h[3],
  topLeftV: v[0], topRightV: v[1], bottomRightV: v[2], bottomLeftV: v[3],
})
add(config(false, [8, 8, 8, 8], [8, 8, 8, 8]))
// Every pattern of equal and different radii among four, both ways.
for (let mask = 0; mask < 256; mask++) {
  const h = [0, 1, 2, 3].map((i) => (mask >> (2 * i)) & 3)
  add(config(false, h.map((n) => n * 10), [8, 8, 8, 8]))
  add(config(true, h.map((n) => n * 10), h.map((n) => (n + (mask & 1)) * 10)))
  add(config(true, h.map((n) => n * 10), [8, 8, 8, 8]))
}
for (let i = 0; i < 1500; i++) {
  add(config(next(2) === 1, [0, 0, 0, 0].map(() => pick(small)), [0, 0, 0, 0].map(() => pick(small))))
}
for (let i = 0; i < 1000; i++) {
  add(config(next(2) === 1, [0, 0, 0, 0].map(() => pick(numbers)), [0, 0, 0, 0].map(() => pick(numbers))))
}
for (let i = 0; i < 500; i++) {
  const h = [0, 0, 0, 0].map(() => next(101))
  add(config(next(2) === 1, h, next(2) === 1 ? h : [0, 0, 0, 0].map(() => next(101))))
}

// What a slider does with its text: `update(key, Number(value))`, kept whatever it is, NaN included.
const typed = [
  '', '-', '+', '0', '-0', '5', '-5', '12', ' 12 ', '\t7\n', '1.5', '-1.5', '1e2', '1E2', '1e-2', '.5', '5.', '-.5',
  '0x10', '0X1f', '0o17', '0b101', '-0x10', '+5', '++5', '--5', '1_000', '1,5', 'abc', '12abc', 'Infinity',
  '-Infinity', 'infinity', 'NaN', '  ', '１２', '9007199254740993', '1e21', '1e400', '-1e400', '0.1', '0.0000001',
  '100', '-100', '200', '250', '101',
]
for (let i = 0; i < 300; i++) typed.push(String(next(2001) - 1000))
for (let i = 0; i < 100; i++) typed.push(String((next(2001) - 1000) / (1 + next(20))))
const boxes = typed.map((input) => ({ input, value: String(Number(input)) }))

console.log(JSON.stringify({ boxes, radii }))
