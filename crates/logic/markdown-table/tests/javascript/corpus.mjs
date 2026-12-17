// The answers logic-markdown-table is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/markdown-table/tests/javascript/corpus.mjs > crates/logic/markdown-table/tests/javascript/corpus.json
//
// The table: `main`'s `generateMarkdownTable` (src/utils/markdown-table.ts) is
// run as it is, over grids that stress what it does with a cell: pipes and
// backslashes, the whitespace `trim` takes and leaves, UTF-16 widths (an emoji
// is two, a combining mark one), empty and ragged rows, and alignments missing
// or beyond the columns.
// The editor: `MarkdownTableGenerator.tsx`'s `NEXT_ALIGN`, `createGrid`,
// `createInitialState`, `reducer` and `isTableState` are read out of the file,
// their types taken out with Node's own stripper, and run. A count is typed in
// a number box and `Number` reads it. A fraction is left out: `main` keeps one
// as the number of rows, which then is no grid, and the port holds the number
// to a whole one instead (Known limits of the port's PR).
import { readFileSync } from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'

import { generateMarkdownTable } from '../../../../../src/utils/markdown-table.ts'

const read = (path) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

// --- The table ---
const cells = (...rows) => rows
const SPACES = ['\t', '\n', '\u000b', '\u000c', '\r', ' ', ' ', ' ', ' ', ' ', ' ', ' ', ' ', ' ', '　', '﻿']
const NOT_SPACES = ['\u0085', '᠎', '​', '⁠']
const TEXTS = [
  '', ' ', 'a', 'A', 'abc', 'Header 1', 'a|b', '|', '||', '\\', '\\|', 'a\\b', '\\\\|', ' padded ', '  two  ',
  'é', 'é', 'ü', '日本語', '😀', 'a😀b', '👨‍👩‍👧', '🇯🇵', '\u{10000}', 'ﬁ', 'İ', 'ß', 'x'.repeat(40), '|'.repeat(5),
  'line\nbreak', 'tab\there', '\u0000',
  ...SPACES.map((s) => `${s}x${s}`), ...NOT_SPACES.map((s) => `${s}x${s}`), ...SPACES, ...NOT_SPACES,
]
const ALIGNS = ['left', 'center', 'right']
const grids = [
  cells(['A', 'B', 'C'], ['1', '2', '3'], ['4', '5', '6']),
  cells(['H1'], ['D1']),
  cells(['L', 'C', 'R'], ['1', '2', '3']),
  cells(['H1', 'H2'], ['', 'data']),
  cells(['Header'], ['a|b']),
  cells(['Short', 'LongerHeader'], ['A', 'B']),
  cells(['H1', 'H2']),
  cells(),
  cells([]),
  cells([], ['x']),
  // Ragged: a row shorter than the header, and longer.
  cells(['A', 'B', 'C'], ['1'], ['1', '2'], ['1', '2', '3', '4'], []),
  cells(['A'], ['1', 'two', 'three'], ['x'.repeat(10), 'y']),
  cells(['A', 'B'], ['', ''], ['', '']),
  cells(['', ''], ['', '']),
  cells(['a', 'bb', 'ccc', 'dddd'], ['1', '22', '333', '4444'], ['😀', '😀😀', 'é', 'é']),
]
for (const text of TEXTS) {
  grids.push(cells([text, 'b'], ['1', text]), cells(['h'], [text]), cells([text], ['1']))
}
// Every header against every body cell over a few texts, in a 2x2.
const FEW = ['', 'a', 'ab|c', '😀', '日本', '  x  ', '\\|']
for (const a of FEW) for (const b of FEW) grids.push(cells([a, b], [b, a]))

// Alignments: none, fewer than the columns, one for each, and more.
const alignmentsFor = (wide) => [
  [], ['center'], Array.from({ length: wide }, (_, i) => ALIGNS[i % 3]),
  Array.from({ length: wide }, (_, i) => ALIGNS[(i + 1) % 3]), Array(wide + 2).fill('right'),
]
const tables = []
for (const data of grids) {
  const wide = Math.max(0, ...data.map((row) => row.length))
  for (const alignments of alignmentsFor(wide)) {
    tables.push({ alignments, data, markdown: generateMarkdownTable(data, alignments) })
  }
}

// --- The editor ---
const source = read('src/components/feature/code/MarkdownTableGenerator.tsx')
const from = source.indexOf('const NEXT_ALIGN')
const to = source.indexOf('// Deterministic')
if (from < 0 || to < from) throw new Error('MarkdownTableGenerator.tsx no longer has the reducer where the corpus reads it: update the corpus')
const { reducer, isTableState, createInitialState } = new Function(
  `${stripTypeScriptTypes(source.slice(from, to))}\nreturn { reducer, isTableState, createInitialState }`,
)()

const grid = (rows, cols, alignments, data) => ({ alignments, cols, data, rows })
const initial = createInitialState()
const typed = grid(3, 3, ['left', 'center', 'right'], [['Name', 'Age', 'City'], ['Ada', '36', 'London'], ['', 'x|y', '日本']])
const big = grid(6, 4, Array(4).fill('right'), Array.from({ length: 6 }, (_, r) => Array.from({ length: 4 }, (_, c) => `r${r}c${c}`)))
const small = grid(2, 2, ['left', 'left'], [['a', 'b'], ['c', 'd']])
const STARTS = [initial, typed, big, small]
// Only what a number box hands over: an empty box, or a valid floating-point number.
const COUNTS = ['', '0', '1', '2', '3', '4', '9', '10', '11', '19', '20', '21', '100', '-1', '1e1', '2.0', '00012', '.5e1', '-0']
const actions = []
for (const text of COUNTS) {
  actions.push({ type: 'CHANGE_ROWS', text }, { type: 'CHANGE_COLS', text })
}
for (const c of [0, 1, 2, 9, 12]) actions.push({ type: 'TOGGLE_ALIGN', index: c })
for (const [r, c] of [[0, 0], [1, 1], [2, 2], [5, 3], [25, 0]]) {
  for (const val of ['', 'x', ' a|b ', '日本']) actions.push({ type: 'UPDATE_CELL', r, c, val })
}
const reduce = (state, action) => {
  const payload = {
    CHANGE_ROWS: () => Number(action.text),
    CHANGE_COLS: () => Number(action.text),
    TOGGLE_ALIGN: () => action.index,
    UPDATE_CELL: () => ({ c: action.c, r: action.r, val: action.val }),
  }[action.type]()
  return reducer(state, { payload, type: action.type })
}
const edits = []
for (const start of STARTS) for (const action of actions) edits.push({ action, result: reduce(start, action), start })

// `isTableState` over states that are, and are not, grids. `value` is as it
// would be saved. A state the port cannot read at all (an alignment that is no
// alignment) is one it calls damaged, as `main` does.
const row = (n, text = '') => Array(n).fill(text)
const states = [
  initial, typed, big, small,
  { ...initial, rows: 2 }, { ...initial, cols: 2 }, { ...initial, rows: 4 },
  { ...initial, data: [row(3), row(3)] }, { ...initial, data: [row(3), row(3), row(2)] }, { ...initial, data: [row(3), row(3), row(4)] },
  { ...initial, alignments: ['left'] }, { ...initial, alignments: ['left', 'left', 'left', 'left'] }, { ...initial, alignments: [] },
  { ...initial, alignments: ['left', 'justify', 'left'] }, { ...initial, alignments: ['__proto__', 'left', 'left'] },
  { ...initial, alignments: ['toString', 'left', 'left'] }, { ...initial, alignments: ['constructor', 'left', 'left'] },
  { ...initial, alignments: [null, 'left', 'left'] }, { ...initial, alignments: ['Left', 'left', 'left'] },
  { ...initial, rows: 3.5 }, { ...initial, cols: 3.5 }, { ...initial, rows: '3' }, { ...initial, cols: null }, { ...initial, rows: -3 },
  { ...initial, data: 'not a grid' }, { ...initial, data: [['a', 1, 'c'], row(3), row(3)] }, { ...initial, data: [null, row(3), row(3)] },
  { ...initial, data: [['a', null, 'c'], row(3), row(3)] }, { ...initial, data: [['a', ['b'], 'c'], row(3), row(3)] },
  { cols: 3, data: [['x']], rows: 3 }, { alignments: ['left'], cols: 3, data: 'not a grid', rows: 3 },
  {}, [], 'text', 7, true, { ...initial, extra: 1 },
]
const validity = states.map((state) => ({ valid: isTableState(state), value: JSON.stringify(state) }))

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"tables":[\n${lines(tables)}\n],\n"edits":[\n${lines(edits)}\n],\n"validity":[\n${lines(validity)}\n]}`)
