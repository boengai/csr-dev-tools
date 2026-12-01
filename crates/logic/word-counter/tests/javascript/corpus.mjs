// The answers of `main`'s `src/utils/word-counter.ts` that logic-word-counter is
// held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/word-counter/tests/javascript/corpus.mjs > crates/logic/word-counter/tests/javascript/corpus.json
import { countTextStats } from '../../../../../src/utils/word-counter.ts'

// Hand-picked: the spec's inputs, then where JavaScript and Rust could differ.
const INPUTS = [
  '',
  ' ',
  '   ',
  'hello world',
  'hello world test',
  'Hello world. This is a test. Great!',
  'First paragraph.\n\nSecond paragraph.\n\nThird paragraph.',
  'line 1\nline 2\nline 3',
  Array.from({ length: 400 }, () => 'word').join(' '),
  Array.from({ length: 199 }, () => 'w').join(' '),
  Array.from({ length: 200 }, () => 'w').join(' '),
  Array.from({ length: 201 }, () => 'w').join(' '),
  Array.from({ length: 129 }, () => 'w').join(' '),
  Array.from({ length: 130 }, () => 'w').join(' '),
  Array.from({ length: 131 }, () => 'w').join(' '),
  Array.from({ length: 1301 }, () => 'w').join('\n'),
  'Wait... What?! Yes.',
  '...',
  '. . . ?',
  'no end',
  '.a',
  'a.',
  'a!?b',
  'a\n  \nb',
  'a\n\n\n\nb',
  'a\r\n\r\nb',
  'a\nb',
  'a \n b',
  '\n\na\n\n',
  '\n\n\n',
  '\n',
  'a\n',
  'a\r\nb',
  'a\n\u{a0}\nb',
  'a\n\u{2028}\nb',
  'a\u{2028}\u{2029}b',
  'a\n\u{85}\nb',
  'a\n\u{feff}\nb',
  'a\u{feff}b',
  'a\u{85}b',
  'a\u{a0}b\u{2003}c\u{3000}d\u{2028}e\u{2029}f\u{1680}g\u{202f}h\u{205f}i',
  'a\u{200b}b\u{180e}c',
  'a\u{b}b\u{c}c',
  '\u{85}',
  '\u{feff}',
  '\t\t',
  '😀 smile 😀',
  '𐐨𐐨 𐐀𐐀',
  '日本語 テスト。これは文です。',
  'straße ǆungla İstanbul',
  "it's a dog's life, isn't it?",
  'one. two! three? four... five',
  'a\n\n\n\n\nb\n\nc',
  '  leading and trailing  ',
]

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const ALPHABET = [
  'a', 'b', 'Z', '7', ' ', ' ', '\n', '\n', '\n', '\r', '\t', '.', '!', '?', '.',
  '\u{feff}', '\u{85}', '\u{a0}', '\u{2028}', '\u{3000}', '\u{b}', '\u{200b}', '😀', '𐐨', 'é', '日',
]
for (let i = 0; i < 500; i += 1) {
  const length = 1 + next(24)
  let input = ''
  for (let j = 0; j < length; j += 1) input += ALPHABET[next(ALPHABET.length)]
  INPUTS.push(input)
}

const corpus = INPUTS.map((input) => ({ input, ...countTextStats(input) }))
console.log(`{"texts":[\n${corpus.map((answer) => JSON.stringify(answer)).join(',\n')}\n]}`)
