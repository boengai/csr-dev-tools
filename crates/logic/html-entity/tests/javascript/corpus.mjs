// The answers of `main`'s `src/utils/html-entity.ts` that logic-html-entity is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/html-entity/tests/javascript/corpus.mjs > crates/logic/html-entity/tests/javascript/corpus.json
import { decodeHtmlEntities, encodeHtmlEntities } from '../../../../../src/utils/html-entity.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Text to encode: every character of the table, ASCII, and what is not, at each UTF-8 length.
const TABLE = ['&', '<', '>', '"', "'", '©', '®', '™', '€', '£', '¥', '¢', '§', '°', '±', '×', '÷', '…', '—', '–', ' ']
const PIECES = [...TABLE, 'a', 'Z', '0', ' ', '\t', '\n', '\r\n', '/', '=', '`', 'é', 'ß', 'こ', '漢', '🚀', '😀', '\u{feff}', '\u{0}', '\u{7f}', '\u{80}', '\u{7ff}', '\u{800}', '\u{ffff}', '\u{10000}', '\u{10ffff}', '\u{200b}', 'e\u{301}', '&amp;', '&#65;', '&lt;']
const texts = [
  ...TABLE, 'hello world', '<div class="hello">&copy; 2024</div>', '<div>', 'a & b', '"hello"', '\u{1F600}', 'a'.repeat(3000), '<'.repeat(500), '🚀'.repeat(150),
  '\u{80}', '\u{7f}', '\u{ffff}', '\u{10000}', '\u{10ffff}', '\u{0}', ' ', '\n', "it's", '€100 — 5° ± 2 × 3 ÷ 4…',
]
for (let i = 0; i < 700; i += 1) {
  let text = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) text += pick(PIECES)
  texts.push(text)
}

// Text to decode: each entity, the order the passes run in, numbers at each edge, and noise.
const NAMES = ['&amp;', '&lt;', '&gt;', '&quot;', '&#39;', '&copy;', '&reg;', '&trade;', '&euro;', '&pound;', '&yen;', '&cent;', '&sect;', '&deg;', '&plusmn;', '&times;', '&divide;', '&hellip;', '&mdash;', '&ndash;', '&nbsp;']
const inputs = [
  '', ' ', ...NAMES, ...NAMES.map((name) => `a${name}b${name}`),
  '&AMP;', '&Lt;', '&apos;', '&nbsp', 'nbsp;', '&;', '&&amp;;', '&amp', 'amp;',
  // The passes: names first (in order), then decimal, then hex, each on what the one before left.
  '&amp;lt;', '&amp;amp;lt;', '&amp;amp;amp;', '&amp;#65;', '&amp;#x41;', '&amp;&#35;65;', '&amp;#39;', '&#38;amp;', '&#38;#65;', '&#38;#x41;', '&#38;#38;#65;', '&#x26;#65;', '&#x26;#x41;', '&#x26;amp;', '&#x26;lt;', '&#60;', '&lt;&#x26;lt;', '&#38;#x26;#x41;',
  '&#65;', '&#x41;', '&#X41;', '&#x4a;', '&#x4A;', '&#65', '&#65;;', '&#;', '&#x;', '&#xx41;', '&# 65;', '&#6 5;', '&#65 ;', '&#-65;', '&#+65;', '&#6.5;', '&#65;&#66;&#67;', '&#65&#66;', '&#&#65;;', '&#x&#x41;;', '&#x41&#x42;',
  '&#0;', '&#00;', '&#000065;', '&#x0;', '&#x000041;', '&#9;', '&#10;', '&#13;', '&#32;', '&#127;', '&#128;', '&#169;', '&#255;', '&#256;', '&#8364;', '&#8212;', '&#12371;', '&#65535;', '&#65536;', '&#65537;', '&#65601;', '&#131071;', '&#131072;', '&#1114111;', '&#1114112;', '&#128512;', '&#4294967295;', '&#4294967296;', '&#4294967361;',
  '&#xFF;', '&#x100;', '&#xFFFF;', '&#x10000;', '&#x10041;', '&#x1F600;', '&#x10FFFF;', '&#x110000;', '&#xFFFFFFFF;', '&#x100000041;',
  // Surrogates: two make one character, one alone is U+FFFD.
  '&#55357;&#56832;', '&#xD83D;&#xDE00;', '&#xd83d;&#xde00;', '&#55357;', '&#56832;', '&#56832;&#55357;', '&#55357;&#55357;&#56832;', '&#55357;a&#56832;', '&#55357;&amp;#56832;', '&#xD800;', '&#xDFFF;', '&#55296;&#57343;', '😀&#55357;', '&#56832;😀', '&#55357;&#65;&#56832;',
  // Past what an integer holds, and the edges of a double.
  '&#9007199254740991;', '&#9007199254740992;', '&#9007199254740993;', '&#9007199254740995;', '&#9007199254740997;', '&#18014398509481985;', '&#18014398509481986;', '&#18014398509481988;',
  '&#x1FFFFFFFFFFFFF;', '&#x20000000000000;', '&#x20000000000001;', '&#x20000000000002;', '&#x20000000000003;', '&#x20000000000005;', '&#x20000000000007;', '&#x40000000000003;', '&#x40000000000005;', '&#x40000000000006;', '&#x40000000000007;', '&#x40000000000009;', '&#x4000000000000A;', '&#x4000000000000B;',
  '&#x3FFFFFFFFFFFFFF;', '&#x1FFFFFFFFFFFFFFFF;', '&#xFFFFFFFFFFFFFFFFFFFF;', '&#xFFFFFFFFFFFFFFFFFFFF0000;',
  `&#${'9'.repeat(25)};`, `&#${'9'.repeat(308)};`, `&#${'9'.repeat(309)};`, `&#1${'0'.repeat(308)};`, `&#${'0'.repeat(400)}65;`, `&#${'1'.repeat(400)};`,
  `&#x${'F'.repeat(255)};`, `&#x${'F'.repeat(256)};`, `&#x${'F'.repeat(257)};`, `&#x${'0'.repeat(300)}41;`, `&#x1${'0'.repeat(255)};`, `&#x1${'0'.repeat(256)};`, `&#x${'F'.repeat(253)}8${'0'.repeat(2)};`, `&#xFFFFFFFFFFFFF8${'0'.repeat(240)};`, `&#xFFFFFFFFFFFFFC${'0'.repeat(240)};`, `&#xFFFFFFFFFFFFF7${'F'.repeat(240)};`, `&#x${'F'.repeat(13)}8${'0'.repeat(242)};`, `&#x${'F'.repeat(13)}8${'0'.repeat(241)}1;`,
  'Tom &amp; Jerry &lt;3 &copy; 2024 &mdash; &#8364;5 &#x20AC;5', '&lt;div&gt;&amp;copy; 2024&lt;/div&gt;', '&lt;div&gt;', '&#60;div&#62;', '&#x3C;div&#x3E;', '&amp; &#60; &copy;', 'hello world',
]
for (const text of texts) {
  inputs.push(encodeHtmlEntities(text, 'named'), encodeHtmlEntities(text, 'numeric'))
}
// Random numbers, written both ways.
const DIGITS = '0123456789'
const HEXES = '0123456789abcdefABCDEF'
const run = (alphabet, length) => Array.from({ length }, () => alphabet[next(alphabet.length)]).join('')
for (let i = 0; i < 400; i += 1) {
  const number = BigInt(`0x${'1'}${run('0123456789abcdef', next(30))}`) + BigInt(next(8) - 4)
  inputs.push(`&#${number};`, `&#x${number.toString(16)};`)
}
for (let i = 0; i < 300; i += 1) {
  inputs.push(`&#${run(DIGITS, 1 + next(30))};`, `&#x${run(HEXES, 1 + next(30))};`)
}
// Random strings of what an entity is made of.
const SYMBOLS = ['&', '#', 'x', 'X', ';', '0', '1', '6', '5', '9', 'a', 'F', 'z', ' ', '&amp;', '&lt;', '&#65;', '&#x41;', '&#38;', '&#x26;', 'é', '😀']
for (let i = 0; i < 1500; i += 1) {
  let input = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) input += pick(SYMBOLS)
  inputs.push(input)
}

// decodeHtmlEntities, with a lone surrogate as the page shows it, U+FFFD; null when it throws.
const decoded = (input) => {
  try {
    return decodeHtmlEntities(input).toWellFormed()
  } catch {
    return null
  }
}
const encoded = (text, mode) => {
  try {
    return encodeHtmlEntities(text, mode)
  } catch {
    return null
  }
}

const corpus = {
  encodes: [''].concat(texts).flatMap((text) => ['named', 'numeric'].map((mode) => ({ text, mode, encoded: encoded(text, mode) }))),
  decodes: inputs.map((input) => ({ input, decoded: decoded(input) })),
}
const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"encodes":[\n${lines(corpus.encodes)}\n],\n"decodes":[\n${lines(corpus.decodes)}\n]}`)
