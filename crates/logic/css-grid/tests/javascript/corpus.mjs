// The answers of `main`'s `src/utils/css-grid.ts` that logic-css-grid is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/css-grid/tests/javascript/corpus.mjs > crates/logic/css-grid/tests/javascript/corpus.json
//
// `generateGridCss` and `DEFAULT_GRID_CONTAINER` are `main`'s own, imported. The
// handlers of the sliders (`Number(val)`) and the item list
// (`Array.from({ length: itemCount })`) sit inside the component and cannot be
// imported, so what they do is copied here.
import { DEFAULT_GRID_CONTAINER, generateGridCss } from '../../../../../src/utils/css-grid.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const aligns = ['start', 'center', 'end', 'stretch']
const templateWords = [
  '1fr', '2fr', 'auto', '100px', '200px', 'repeat(3, 1fr)', 'repeat(auto-fill, minmax(100px, 1fr))', 'minmax(0, 1fr)',
  'min-content', 'max-content', 'fit-content(50%)', '[a] 1fr [b]', 'calc(100% - 10px)', '10%', 'subgrid', 'none',
  'masonry', '1fr;', '}', '{', 'x: <b>', '\\', '<script>', ';;', 'url(x)', '"a b"', 'é', '😀', '\n', '\t', '',
]
// Seeds that are templates in themselves, with the six characters the sanitizer cuts in the middle.
const templates = [
  '', ' ', '1fr 1fr 1fr', 'auto auto', '200px 1fr', '100px auto', '1fr; } body { x: <b>\\', 'a;{}\\<>b', '1fr\n2fr',
  ';', '{', '}', '\\', '<', '>', ';{}\\<>', ' ', 'repeat(2, 1fr) / auto-flow', '1FR', ' 1fr  2fr ',
]
for (let i = 0; i < 400; i++) {
  const words = []
  const count = next(5)
  for (let j = 0; j < count; j++) words.push(pick(templateWords))
  templates.push(words.join(pick([' ', '  ', ''])))
}

const gapTexts = [
  '', '-', '0', '-0', '8', '16', '48', '-5', '500', '1.5', '0.1', '1e21', '1e-7', '1e400', '-1e400', 'Infinity', 'NaN',
  'abc', ' 12 ', '0x10', '+5', '.5', '5.',
]
for (let i = 0; i < 60; i++) gapTexts.push(String(next(100)))

const containers = []
const add = (columns, rows, gapText, justifyItems, alignItems) => {
  const container = { alignItems, columns, gap: Number(gapText), justifyItems, rows }
  containers.push({ alignItems, columns, gap: gapText, justifyItems, rows, value: generateGridCss(container) })
}
add(DEFAULT_GRID_CONTAINER.columns, DEFAULT_GRID_CONTAINER.rows, String(DEFAULT_GRID_CONTAINER.gap), 'stretch', 'stretch')
for (const justify of aligns) for (const align of aligns) add('1fr 1fr 1fr', 'auto auto', '8', justify, align)
for (const gapText of gapTexts) add('1fr', 'auto', gapText, 'start', 'end')
for (const template of templates) {
  add(template, pick(templates), pick(gapTexts), pick(aligns), pick(aligns))
  add(pick(templates), template, pick(gapTexts), pick(aligns), pick(aligns))
}

// What a slider does with its text: `Number(val)`, kept whatever it is, NaN included.
const typed = [
  '', '-', '+', '0', '-0', '1', '5', '6', '12', '13', '48', '49', '-5', ' 12 ', '\t7\n', '1.5', '2.9', '0.5', '-1.5',
  '1e2', '1E2', '1e-2', '.5', '5.', '-.5', '0x10', '0o17', '0b101', '-0x10', '++5', '--5', '1_000', '1,5', 'abc',
  '12abc', 'Infinity', '-Infinity', 'NaN', '  ', '１２', '9007199254740993', '1e21', '1e400', '-1e400', '999', '1000',
  '1001', '5000', '100000', '4294967295', '4294967296',
]
for (let i = 0; i < 300; i++) typed.push(String(next(2001) - 1000))
for (let i = 0; i < 100; i++) typed.push(String((next(2001) - 1000) / (1 + next(20))))
// `Array.from({ length })` is run only where it is a few items; past that React freezes (or throws a RangeError
// from 2^32) and the port draws a thousand, which `tests/javascript.rs` holds it to.
const boxes = typed.map((input) => {
  const n = Number(input)
  const length = !(n >= 5000) ? Array.from({ length: n }).length : null
  return { gapLabel: `Gap: ${n}px`, input, itemsLabel: `Items: ${n}`, length, text: String(n) }
})

console.log(JSON.stringify({ boxes, containers }))
