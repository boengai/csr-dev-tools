// The answers of `main`'s `src/utils/text-sort.ts` that logic-text-sort is held
// to (tests/javascript.rs). Regenerate the corpus with Node:
//   LC_ALL=en_US.UTF-8 node crates/logic/text-sort/tests/javascript/corpus.mjs > crates/logic/text-sort/tests/javascript/corpus.json
//
// `localeCompare` is the browser's, so the corpus records what it answered: a
// rank for every line a case can sort (equal ranks are lines it calls equal),
// which the Rust test hands the logic as its comparison. The ranks are those of
// the runtime's default locale, so it is written in an English one (the test
// holds a few pairs of English order): the script stops in any other.
import { sortAndProcessText } from '../../../../../src/utils/text-sort.ts'

const locale = new Intl.Collator().resolvedOptions().locale
if (!locale.startsWith('en')) {
  throw new Error(`the corpus is written in an English locale, not ${locale}: run with LC_ALL=en_US.UTF-8`)
}

const MODES = ['az', 'za', 'length-asc', 'length-desc', 'numeric']
// Bit 0 dedupe, bit 1 no empty, bit 2 trim; the sort mode is flags >> 3.
const options = (flags) => ({
  removeDuplicates: (flags & 1) !== 0,
  removeEmpty: (flags & 2) !== 0,
  sortMode: MODES[flags >> 3],
  trimLines: (flags & 4) !== 0,
})

// Hand-picked: the spec's inputs, then where JavaScript and Rust could differ.
const INPUTS = [
  '',
  '\n',
  'a',
  'cherry\napple\nbanana',
  'cherry\napple\nbanana\napple',
  'bb\naaa\nc',
  '10\n2\n1\n20',
  'a\nb\na\nc\nb',
  'a\n\nb\n\nc',
  '  a  \n  b  ',
  'a\nb\na\n\nc',
  '10\nhello\n2\nworld',
  // Case and accents: the collator, not the code points, orders these.
  'b\nB\na\nA\nbb\nBb\nbB\nBB',
  'zebra\nÄpfel\napple\nÉcole\necole\nécole\nEcole\nzoo\nÖl\nol\nOl',
  'á\nb\ná\nÁ\nB',
  'résumé\nresume\nresumé\nrésume\nRésumé',
  'straße\nstrasse\nStraße\nSTRASSE',
  'İstanbul\nistanbul\nIstanbul\nıstanbul',
  'ǆungla\nǅungla\nǄungla\ndzungla',
  // The collator ignores some characters, so unequal lines compare equal.
  'a­\na\nb\nb­\nab',
  'a​\na\n​a',
  'a\u0000\na\n\u0000a',
  // Digits, punctuation, symbols.
  'a1\na10\na2\na01\nA1\n1a\n10a\n2a',
  '_a\n-a\n.a\n a\n~a\n!a\n#a\n$a\n@a\n(a\n[a\n{a\n"a\n\'a',
  '1\n-1\n+1\n1.0\n01\n1e0\n1E0\n10e-1',
  '€5\n$5\n£5\n¥5\n5€',
  // CJK, emoji, combining marks, scripts.
  '日本語\n中文\n한국어\nひらがな\nカタカナ\nカタカナ\n漢字',
  '😀\n😀😀\na😀\n😀a\n😃\n𐐨\n𐐀\n𝒜\nz',
  'é\ne\né\nf',
  'Ωmega\nomega\nΩ\nω\nα\nβ\nБ\nб\nа',
  'שלום\nمرحبا\nहिन्दी\nไทย',
  // Lengths in UTF-16 code units, and ties for the stable sorts.
  'é\n😀\nab\ncd\n😀a\nabc\nx',
  'bb\naa\nc\ndd\nee\nf\nggg\nhhh',
  'ab\nba\nab\nba\nab',
  // Whitespace: what trim and the empty check take, and what they leave.
  ' a\na \n a \na\n\ta\n a\n　a\n﻿a\n a',
  '﻿\n\u0085\n \n\t\n \n \n　\n᠎\n​',
  'a\u0085\n\u0085a\n\u0085\na',
  '  \n \n\n \t \na\n  a',
  'a\r\nb\r\nc',
  'b\r\na\n\r\nb\n\r\n',
  'a\rb\nc\r',
  'a\r\r\nb',
  '\r\n\r\n',
  '\n\n\n',
  'a\n',
  '\na',
  // Numbers as parseFloat reads them.
  '5 apples\n-3\n+2.5x\n.5\n1e2\n0x10\n3.\nabc\n-.5\n.\n+',
  '1e3\n1e\n1e+\n1e-x\n1.5e2\n1.e3\n.5e1\n1E-2\n1_000\n1,5',
  'Infinity\n-Infinity\n+Infinity\ninfinity\nInfinityx\nInf\nNaN\nnan',
  '1e999\n-1e999\n1e-999\n5e-324\n9007199254740993\n9007199254740992\n0.1\n0.10',
  '-0\n0\n+0\n0.0\n-0.0',
  ' 2\n\t1\n﻿ 0\n\u00853\n 4',
  '٣\n٢\n1\n٠',
  '10\n9\n100\n1\n1a\n1b\n01\n001\n1.0\n1.00',
  '3\n3\n3\nx\nx\ny\n3',
  'apple 10\napple 9\napple 100\nbanana 1',
  '1.5\n1,5\n1.50\n1.05',
]

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const PIECES = [
  'a', 'b', 'B', 'z', 'Z', 'é', 'É', 'ß', 'ǆ', 'İ', '日', '😀', '𐐨', ' ', ' ', '\t', ' ', '﻿',
  '\u0085', ' ', '­', '​', '́', '1', '2', '10', '-', '+', '.', 'e', 'E', 'x', '0',
  'Infinity', '_', '!', '5', '٣', '\r',
]
for (let i = 0; i < 400; i += 1) {
  const lines = []
  for (let n = 1 + next(8); n > 0; n -= 1) {
    let line = ''
    for (let j = next(5); j > 0; j -= 1) line += PIECES[next(PIECES.length)]
    lines.push(line)
  }
  INPUTS.push(lines.join(next(6) === 0 ? '\r\n' : '\n'))
}

const SPLIT = (text) => text.replace(/\r\n/g, '\n').split('\n')
const strings = new Set()
for (const input of INPUTS) {
  for (const line of SPLIT(input)) {
    strings.add(line)
    strings.add(line.trim())
  }
}

// A rank per line: equal for lines `localeCompare` calls equal. The order must
// be a total preorder, or the ranks would not stand for it.
const ordered = [...strings].sort((a, b) => a.localeCompare(b))
const ranks = new Map()
ordered.forEach((line, index) => {
  const before = ordered[index - 1]
  const rank = index === 0 ? 0 : ranks.get(before) + (before.localeCompare(line) === 0 ? 0 : 1)
  ranks.set(line, rank)
})
for (const a of ordered) {
  for (const b of ordered) {
    if (Math.sign(a.localeCompare(b)) !== Math.sign(ranks.get(a) - ranks.get(b))) {
      throw new Error(`localeCompare is no total preorder over ${JSON.stringify([a, b])}`)
    }
  }
}

const cases = []
const answer = (input, flags) => {
  const { lineCountAfter, lineCountBefore, output } = sortAndProcessText(input, options(flags))
  cases.push([input, flags, output, lineCountBefore, lineCountAfter])
}
// The first fifty-odd inputs are the hand-picked ones: each under every set of
// options. The seeded ones are each under one.
const HAND = INPUTS.length - 400
INPUTS.forEach((input, index) => {
  if (index < HAND) {
    for (let flags = 0; flags < MODES.length * 8; flags += 1) answer(input, flags)
  } else {
    answer(input, next(MODES.length * 8))
  }
})

const rows = (items) => items.map((item) => JSON.stringify(item)).join(',\n')
console.log(`{"ranks":[\n${rows([...ranks])}\n],"cases":[\n${rows(cases)}\n]}`)
