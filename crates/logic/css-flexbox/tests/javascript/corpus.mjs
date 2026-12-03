// The answers of `main`'s `src/utils/flexbox.ts` and the handlers of `FlexboxPlayground.tsx` that
// logic-css-flexbox is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/css-flexbox/tests/javascript/corpus.mjs > crates/logic/css-flexbox/tests/javascript/corpus.json
//
// `generateFlexboxCss`, `DEFAULT_CONTAINER` and `DEFAULT_ITEM` are `main`'s own, imported. The handlers
// (`Number(val)` kept unless NaN; the + and − buttons; the click on an item; `updateItem`) and the
// `fullCss` expression sit inside the component and cannot be imported, so what they do is copied here.
import { DEFAULT_CONTAINER, DEFAULT_ITEM, generateFlexboxCss } from '../../../../../src/utils/flexbox.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261204
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const directions = ['row', 'column', 'row-reverse', 'column-reverse']
const justifies = ['flex-start', 'center', 'flex-end', 'space-between', 'space-around', 'space-evenly']
const aligns = ['flex-start', 'center', 'flex-end', 'stretch', 'baseline']
const wraps = ['nowrap', 'wrap', 'wrap-reverse']
const fields = ['flexGrow', 'flexShrink', 'order']

// What a slider hands over: the box's text, as typed. Numbers as `String` writes them.
const texts = [
  '', '-', '+', '0', '-0', '1', '2', '3', '8', '10', '11', '64', '65', '-1', '-5', '-10', '-11', ' 12 ', '\t7\n', '1.5',
  '2.9', '0.5', '-1.5', '1e2', '1E2', '1e-2', '.5', '5.', '-.5', '0x10', '0o17', '0b101', '-0x10', '++5', '--5', '1_000',
  '1,5', 'abc', '12abc', 'Infinity', '-Infinity', 'NaN', '  ', '１２', '9007199254740993', '1e21', '1e400', '-1e400',
  '1e-7', '999', '100000', '4294967295',
]
for (let i = 0; i < 40; i++) texts.push(String(next(201) - 100))
for (let i = 0; i < 30; i++) texts.push(String((next(201) - 100) / (1 + next(20))))

// A state, as the component holds it, and the handlers acting on it.
const fresh = () => ({
  container: { ...DEFAULT_CONTAINER },
  items: [{ ...DEFAULT_ITEM }, { ...DEFAULT_ITEM }, { ...DEFAULT_ITEM }],
  selected: null,
})
const apply = (state, op) => {
  const [kind, a, b, c] = op
  if (kind === 'direction') state.container.direction = a
  else if (kind === 'justify') state.container.justifyContent = a
  else if (kind === 'align') state.container.alignItems = a
  else if (kind === 'wrap') state.container.wrap = a
  else if (kind === 'gap') {
    const parsed = Number(a)
    if (!Number.isNaN(parsed)) state.container.gap = parsed
  } else if (kind === 'add') {
    if (state.items.length < 10) state.items.push({ ...DEFAULT_ITEM })
  } else if (kind === 'remove') {
    if (state.items.length <= 3) return
    const newLength = state.items.length - 1
    state.items = state.items.slice(0, -1)
    if (state.selected !== null && state.selected >= newLength) state.selected = null
  } else if (kind === 'toggle') {
    // A click on a button that exists: the component only draws one for each item.
    if (a < state.items.length) state.selected = state.selected === a ? null : a
  } else if (kind === 'item') {
    const parsed = Number(c)
    if (Number.isNaN(parsed)) return
    state.items = state.items.map((item, i) => (i === a ? { ...item, [b]: parsed } : item))
  }
}
const fullCss = (state) => {
  const { containerCss, itemsCss } = generateFlexboxCss(state.container, state.items)
  return `.container {\n${containerCss}\n}` + state.items.map((_, i) => `\n\n.item-${i + 1} {\n${itemsCss[i]}\n}`).join('')
}

const randomOp = () => {
  switch (next(10)) {
    case 0: return ['direction', pick(directions)]
    case 1: return ['justify', pick(justifies)]
    case 2: return ['align', pick(aligns)]
    case 3: return ['wrap', pick(wraps)]
    case 4:
    case 5: return ['gap', pick(texts)]
    case 6: return [pick(['add', 'remove'])]
    case 7: return ['toggle', next(11)]
    default: return ['item', next(11), pick(fields), pick(texts)]
  }
}

const cases = []
const record = (ops) => {
  const state = fresh()
  for (const op of ops) apply(state, op)
  cases.push({
    css: fullCss(state),
    gapCss: `${state.container.gap}px`,
    gapText: String(state.container.gap),
    items: state.items.map((item) => fields.map((field) => String(item[field]))),
    ops,
    selected: state.selected,
  })
}
record([])
// Every pair of the four selects, the other two held at their defaults, and each direction with each justify.
for (const d of directions) for (const j of justifies) record([['direction', d], ['justify', j]])
for (const a of aligns) for (const w of wraps) record([['align', a], ['wrap', w]])
for (const [i, text] of texts.entries()) {
  record([['gap', text]])
  record([['gap', '20'], ['gap', text]])
  for (const field of i < 40 ? fields : [fields[i % 3]]) record([['toggle', 1], ['item', 1, field, text]])
}
for (let i = 0; i < 300; i++) {
  const ops = []
  const count = 1 + next(24)
  for (let j = 0; j < count; j++) ops.push(randomOp())
  record(ops)
}

console.log(JSON.stringify({ cases }))
