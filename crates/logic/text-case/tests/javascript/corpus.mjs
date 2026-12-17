// The answers of `main`'s `src/utils/text-case.ts` that logic-text-case is held
// to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/text-case/tests/javascript/corpus.mjs > crates/logic/text-case/tests/javascript/corpus.json
import * as cases from '../../../../../src/utils/text-case.ts'

const NAMES = {
  camel: cases.toCamelCase,
  constant: cases.toConstantCase,
  dot: cases.toDotCase,
  kebab: cases.toKebabCase,
  lower: cases.toLowerCase,
  pascal: cases.toPascalCase,
  path: cases.toPathCase,
  sentence: cases.toSentenceCase,
  snake: cases.toSnakeCase,
  title: cases.toTitleCase,
  upper: cases.toUpperCase,
}

// Hand-picked: the spec's inputs, then where JavaScript and Rust could differ.
const INPUTS = [
  'hello world test',
  'hello_world_test',
  'hello-world-test',
  'HelloWorldTest',
  'helloWorldTest',
  'hello2World',
  'test123value',
  '2fast2furious',
  'v2release',
  'hello.world.test',
  '',
  ' ',
  '\n\t',
  '___',
  'HTMLParser',
  'parseHTTPResponse2XML',
  'ABC',
  'ABc',
  'aBC',
  'aBcD',
  'XMLHttpRequest',
  'one\r\ntwo\nthree',
  'a/b\\c',
  // `\s` in JavaScript holds U+FEFF and not U+0085; Rust's `is_whitespace` is the reverse.
  'a\u{feff}b',
  'a\u{85}b',
  'a\u{a0}b\u{2003}c\u{3000}d\u{2028}e\u{2029}f\u{1680}g\u{202f}h\u{205f}i',
  'a\u{200b}b\u{180e}c',
  'a\u{b}b\u{c}c',
  // Case mapping: the German sharp s, a ligature, a dotted capital I, final sigma.
  'straße',
  'ßeta ßeta',
  'ﬁne ﬁne',
  'İstanbul İstanbul',
  'ΟΔΟΣ ΟΔΟΣ',
  'οδος Οδος',
  'ǆungla ǅungla',
  'éCOLE élève',
  'ÀÉÎÕÜ',
  // Outside the BMP, `charAt(0)` is half a character.
  '𐐨𐐨 𐐀𐐀',
  'x 𐐨pple 𐐀PPLE',
  '😀 smile 😀',
  '日本語 テスト',
  '١٢٣ abc',
  'abc١٢٣',
  'a1b2c3',
  '1a2b3c',
  'A1B2',
  "it's a dog's life",
]

// Seeded, so the corpus is the same on every run.
let seed = 20261201
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const ALPHABET = ['a', 'b', 'Z', 'Q', 'x', 'Y', '0', '7', ' ', '_', '-', '.', '/', '\n', '\u{feff}', '\u{85}', 'ß', 'Σ', 'σ', 'ς', 'İ', '𐐨', '𐐀', 'é', 'É', 'ǆ', '日']
for (let i = 0; i < 400; i += 1) {
  const length = 1 + next(12)
  let input = ''
  for (let j = 0; j < length; j += 1) input += ALPHABET[next(ALPHABET.length)]
  INPUTS.push(input)
}

const corpus = INPUTS.map((input) => ({
  input,
  ...Object.fromEntries(Object.entries(NAMES).map(([name, fn]) => [name, fn(input)])),
}))
console.log(`{"cases":[\n${corpus.map((answer) => JSON.stringify(answer)).join(',\n')}\n]}`)
