// The answers of `main`'s `src/utils/box-shadow.ts` that logic-box-shadow is held
// to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/box-shadow/tests/javascript/corpus.mjs > crates/logic/box-shadow/tests/javascript/corpus.json
//
// `hexToRgba` and `generateBoxShadowCSS` are `main`'s own, imported. The handler
// of a box (`handleNumberChange` in `BoxShadowGenerator.tsx`) sits inside the
// component and cannot be imported, so its two lines are copied here.
import { generateBoxShadowCSS, hexToRgba } from '../../../../../src/utils/box-shadow.ts'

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

const hexes = [
  '#000000', '#ffffff', '#FFFFFF', '#ff5733', '#3b82f6', '#fff', '#FFF', '#abc', '#f0f', 'ff0000', 'fff', '#808080',
  '#7f7f7f', '#c08081', '#12', '#1', '#', '', '##ff00', '#zzzzzz', 'zzz', '#1g2g3g', '#0x0x0x', '#-f-f-f',
  '#+f+f+f', '#-0-0-0', '# f f f ', ' fff', '#ff00ff00', '#ffff', '#fffff', '#ff', '#abcdefabcdef', '#😀', 'é',
  '#a😀', '#😀😀😀', '#ＦＦＦ', '#ff ff ', '#\tf\tf\tf', '#0f0f0f', '#0X0X0X', '#1e1e1e', '#a#b#c', 'a#b',
]
for (let i = 0; i < 200; i++) hexes.push('#' + next(0x1000000).toString(16).padStart(6, '0'))
for (let i = 0; i < 40; i++) hexes.push('#' + next(0x1000).toString(16).padStart(3, '0'))
const alphas = [
  0, 1, 2, 3, 5, 10, 12.5, 25, 33, 37, 50, 66, 67, 75, 80, 99, 100, 101, 150, 250, 1000, -1, -5, -12.5, -25, -100,
  -0, 0.5, 0.25, 0.1, 0.4, 0.45, 0.49, 0.5, 0.51, 1.5, 2.5, 99.5, 99.9, 100.5, 0.005, 0.015, 0.025, 1.005, 1e-7,
  1e21, 1e300, Infinity, -Infinity, NaN, 33.333333, 66.666667, 7.35, 8.45, 0.07,
]
for (let i = 0; i < 100; i++) alphas.push(next(101))
for (let i = 0; i < 100; i++) alphas.push(next(10001) / 100)

const hex = []
for (const h of hexes) for (const a of [pick(alphas), pick(alphas), 25, 100, 0]) hex.push({ hex: h, alpha: text(a), value: hexToRgba(h, a) })
for (const a of alphas) hex.push({ hex: '#ff5733', alpha: text(a), value: hexToRgba('#ff5733', a) })

const numbers = [
  0, -0, 1, -1, 4, 8, 10, 25, 50, 99, 100, 200, -100, -37, 0.5, -0.5, 1.5, 2.25, 0.1, 1e21, 1e-7, 1.5e-7, 123456789,
  1e100, 12345678901234567890, 0.000001, 0.0000001, 1 / 3, -1e21, 5e-324,
]
const shadows = []
const add = (config) => shadows.push({
  alpha: text(config.alpha), blur: text(config.blur), color: config.color, hOffset: text(config.hOffset),
  inset: config.inset, spread: text(config.spread), vOffset: text(config.vOffset), value: generateBoxShadowCSS(config),
})
add({ alpha: 25, blur: 8, color: '#000000', hOffset: 4, inset: false, spread: 0, vOffset: 4 })
for (let i = 0; i < 1500; i++) {
  add({
    alpha: pick(alphas), blur: pick(numbers), color: pick(hexes), hOffset: pick(numbers), inset: next(2) === 1,
    spread: pick(numbers), vOffset: pick(numbers),
  })
}
for (let i = 0; i < 500; i++) {
  add({
    alpha: next(101), blur: next(201), color: '#' + next(0x1000000).toString(16).padStart(6, '0'),
    hOffset: next(201) - 100, inset: next(2) === 1, spread: next(201) - 100, vOffset: next(201) - 100,
  })
}

// What a box does with its text: `Number(value)`, nothing when that is NaN, and the box then shows `String` of it.
const typed = [
  '', '-', '+', '0', '-0', '5', '-5', '12', ' 12 ', '\t7\n', '1.5', '-1.5', '1e2', '1E2', '1e-2', '.5', '5.', '-.5',
  '0x10', '0X1f', '0o17', '0b101', '-0x10', '+5', '++5', '--5', '1_000', '1,5', 'abc', '12abc', 'Infinity',
  '-Infinity', 'infinity', 'NaN', '  ', ' 5 ', '１２', '１', '9007199254740993', '1e21', '1e400', '-1e400',
  '0.1', '0.0000001', '100', '-100', '200', '250', '101', '-101',
]
for (let i = 0; i < 300; i++) typed.push(String(next(2001) - 1000))
for (let i = 0; i < 100; i++) typed.push(String((next(2001) - 1000) / (1 + next(20))))
const boxes = typed.map((input) => {
  const parsed = Number(input)
  return { input, value: Number.isNaN(parsed) ? null : String(parsed) }
})

console.log(JSON.stringify({ boxes, hex, shadows }))
