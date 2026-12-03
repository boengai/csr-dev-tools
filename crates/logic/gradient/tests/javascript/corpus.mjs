// The answers of `main`'s `src/utils/gradient.ts` that logic-gradient is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/gradient/tests/javascript/corpus.mjs > crates/logic/gradient/tests/javascript/corpus.json
//
// `generateGradientCss` and `DEFAULT_GRADIENT` are `main`'s own, imported. The
// handlers sit inside `GradientGenerator.tsx` and cannot be imported, so what
// they do is copied: `Number(value)` dropped when it is NaN, and a new stop's
// colour is read from the component's own source (`ITEM_COLORS`).
import { readFileSync } from 'node:fs'

import { DEFAULT_GRADIENT, generateGradientCss } from '../../../../../src/utils/gradient.ts'

const component = readFileSync(
  new URL('../../../../../src/components/feature/css/GradientGenerator.tsx', import.meta.url),
  'utf8',
)
const palette = [...component.match(/ITEM_COLORS = \[([^\]]*)\]/)[1].matchAll(/'(#[0-9a-f]{6})'/g)].map((m) => m[1])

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
  0, -0, 1, 5, 10, 25, 33, 50, 66.6, 75, 99, 100, 101, 150, 200, 359, 360, 361, 500, -1, -45, -100, 0.5, 12.5, 0.1,
  0.2, 1e21, 1e-7, 1.5e-7, 1e100, 0.000001, 1 / 3, 0.1 + 0.2, -1e21, 5e-324, Infinity, -Infinity, NaN,
]
const sorted = [0, 10, 50, 100]
const colors = ['#667eea', '#764ba2', '#ff0000', '#00ff00', '#0000ff', '#000', '#fff', '#12ab9f', '#fa709a', '#f093fb']

const cases = []
const add = (type, angle, stops) =>
  cases.push({
    type,
    angle: text(angle),
    stops: stops.map((s) => ({ color: s.color, position: text(s.position) })),
    value: generateGradientCss(type, angle, stops),
  })
const randomStops = (count, positions) =>
  Array.from({ length: count }, () => ({ color: pick(colors), position: pick(positions) }))

add(DEFAULT_GRADIENT.type, DEFAULT_GRADIENT.angle, DEFAULT_GRADIENT.stops)
for (const type of ['linear', 'radial']) {
  for (const angle of numbers) {
    add(type, angle, [])
    add(type, angle, DEFAULT_GRADIENT.stops)
  }
}
// Every stop count, with few distinct positions so that ties are common.
for (let i = 0; i < 1500; i++) {
  add(pick(['linear', 'radial']), pick([0, 45, 90, 135, 180, 270, 360]), randomStops(next(8), sorted))
}
// Whatever a box could hold, but a NaN, which `main`'s handlers never keep and
// which has no order for a sort to follow.
const real = numbers.filter((n) => !Number.isNaN(n))
for (let i = 0; i < 1500; i++) {
  add(pick(['linear', 'radial']), pick(numbers), randomStops(next(7), real))
}
// A NaN position in a list of one has nothing to be ordered against.
for (const angle of [0, 90, NaN]) add('linear', angle, [{ color: '#000', position: NaN }])
for (let i = 0; i < 500; i++) {
  const count = 2 + next(6)
  add('linear', next(361), Array.from({ length: count }, () => ({ color: pick(colors), position: next(101) })))
}

// What a box does with its text: `Number(value)`, dropped when it is NaN. The
// angle starts at 135, and a position at the stop's own (0 and 100).
const typed = [
  '', '-', '+', '0', '-0', '5', '-5', '12', ' 12 ', '\t7\n', '1.5', '-1.5', '1e2', '1E2', '1e-2', '.5', '5.', '-.5',
  '0x10', '0X1f', '0o17', '0b101', '-0x10', '+5', '++5', '--5', '1_000', '1,5', 'abc', '12abc', 'Infinity',
  '-Infinity', 'infinity', 'NaN', '  ', '１２', '9007199254740993', '1e21', '1e400', '-1e400', '0.1', '0.0000001',
  '100', '-100', '360', '361', '500', '250', '101',
]
for (let i = 0; i < 300; i++) typed.push(String(next(2001) - 1000))
for (let i = 0; i < 100; i++) typed.push(String((next(2001) - 1000) / (1 + next(20))))
const handled = (start, input) => {
  const parsed = Number(input)
  return String(Number.isNaN(parsed) ? start : parsed)
}
const boxes = typed.map((input) => ({
  input,
  angle: handled(DEFAULT_GRADIENT.angle, input),
  first: handled(DEFAULT_GRADIENT.stops[0].position, input),
  second: handled(DEFAULT_GRADIENT.stops[1].position, input),
}))

console.log(JSON.stringify({ boxes, cases, palette }))
