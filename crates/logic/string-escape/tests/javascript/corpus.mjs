// The answers of `main`'s `src/utils/string-escape.ts` that logic-string-escape is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/string-escape/tests/javascript/corpus.mjs > crates/logic/string-escape/tests/javascript/corpus.json
import { escapeString, unescapeString } from '../../../../../src/utils/string-escape.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

const FORMATS = ['html', 'javascript', 'json', 'url', 'xml']

// What a character of a text can be: markup, each control character `main` names, a backslash,
// non-ASCII at each UTF-8 length, emoji, the edges of UTF-16, and a surrogate on its own.
const CONTROLS = Array.from({ length: 32 }, (_, code) => String.fromCharCode(code))
const PIECES = [
  '&', '<', '>', '"', "'", '\\', '/', '%', '+', ' ', '=', '?', '#', '`', '~', '*', '(', ')', '!', '-', '_', '.', ':', ';', ',', '@', '$',
  'a', 'Z', '0', '9', '\n', '\r\n', '\t', '\u{7f}', '\u{80}', 'é', 'ß', 'こ', '漢', '€', '😀', '🚀', '\u{7ff}', '\u{800}', '\u{ffff}', '\u{feff}', '\u{2028}', '\u{2029}', 'e\u{301}', '\u{10000}', '\u{10ffff}',
  '&amp;', '&lt;', '&#39;', '&#x27;', '&apos;', '\\n', '\\u0041', '%41', '%E0%A4', '\\"',
  ...CONTROLS,
  '\ud800', '\udbff', '\udc00', '\udfff', '\ud83d', '\ude00', '\ude00\ud83d',
]
const texts = [
  '', ' ', ...PIECES,
  '<a href="x">Tom & "Jerry"</a>', '&lt;a href=&quot;x&quot;&gt;Tom &amp; &quot;Jerry&quot;&lt;/a&gt;',
  '<div class="test">&</div>', 'hello\nworld\t"test"', 'hello\n"world"', 'hello world&foo=bar', '<tag attr="val">&</tag>',
  '<div class="test">&\'hello\nworld\t</div>', "it's", 'C:\\path\\to\\file', 'a\\nb', 'a/b?c=d&e=f#g',
  '\ud83d\ude00', 'x\ud83dy', 'x\ude00y', '\ud83d\ud83d\ude00', '\ud83d\ude00\ude00',
  'a'.repeat(3000), '<'.repeat(500), '\\'.repeat(301), '😀'.repeat(200), '\n'.repeat(100),
]
const FIXED = texts.length
for (let i = 0; i < 500; i += 1) {
  let text = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) text += pick(PIECES)
  texts.push(text)
}

// Text to unescape: the sequences of each format, and what is not one.
const html = [
  '&amp;', '&lt;', '&gt;', '&quot;', '&#39;', '&#x27;', '&apos;', '&AMP;', '&Lt;', '&#X27;', '&#39', '&#039;', '&#x027;', '&#x27', '&apos', '&copy;', '&#65;', '&nbsp;',
  '&amp;lt;', '&amp;amp;', '&amp;#39;', '&amp;apos;', '&&lt;', '&&amp;;', '&;', '& amp;', '&amp ;', 'amp;', '&', '&&', '&amp', 'a&b', '&lt;&gt;&lt;&gt;', '&lt', '&lt;/&gt;', 'x&#39;y&#x27;z&apos;w',
  '&lt;div&gt;&amp;&lt;/div&gt;', 'Tom &amp; Jerry &lt;3', '&#38;', '&#x26;', '&#60;',
]
const javascript = [
  '\\n', '\\r', '\\t', '\\b', '\\f', '\\v', '\\0', '\\\\', '\\"', "\\'", '\\/', '\\a', '\\x41', '\\u0041', '\\u{1F600}', '\\u00e9', '\\1', '\\08', '\\ ', '\\\n',
  '\\', 'abc\\', '\\\\\\', '\\\\\\\\', '\\\\n', '\\\\\\n', '\\n\\n', '\\é', '\\😀', '\\\ud83d', '\\\ude00', '\\\ud83d\ude00', 'a\\\ud83db', '\\\ud800\\\udc00',
  'hello\\nworld\\t\\"test\\"', '\\u', '\\x', '\\0\\0', '\\u0000',
]
const json = [
  '\\n', '\\r', '\\t', '\\b', '\\f', '\\\\', '\\"', '\\/', '\\u0041', '\\u00e9', '\\u00E9', '\\u00Ff', '\\u0000', '\\u001f', '\\u2028', '\\uffff', '\\uFEFF',
  '\\ud83d\\ude00', '\\uD83D\\uDE00', '\\ud83d', '\\ude00', '\\ud83d\\ud83d\\ude00', '\\ud83d\\u0041', '\\ude00\\ud83d', '\\ud83dx', '\\ud83d\\n', '\\ud83d\\ude', '\\ud83d\\ude0', '\\ud83d\\uzzzz', '\\ud83d\\', '\\ud800\\udbff', '\\udbff\\udc00', '\\udbff\\udfff', '\\ud7ff\\ude00', '\\ud83d\\udbff\\ude00',
  '\\x41', '\\a', "\\'", '\\0', '\\v', '\\u', '\\u1', '\\u12', '\\u123', '\\u12345', '\\u123g', '\\u+123', '\\u-123', '\\u 123', '\\u0x12', '\\U0041', '\\uÿ00', '\\u00é1', '\\ ', '\\\n', '\\é', '\\😀',
  '"', 'a"b', '\\"\"', '"\\"', '\\\\"', '\\\\\\"', '\\', 'abc\\', '\\\\\\',
  '\n', '\r', '\t', 'a\nb', 'a\tb', '\u{0}', '\u{1}', '\u{1f}', '\u{20}', '\u{7f}', '\u{2028}', '\u{2029}', 'é', '😀', '\ud83d', '\ude00', 'x\ud83dy',
  '/', "'", '`', '\\\\n', 'hello\\n\\"world\\"', '{"a":1}', '\\{', '\\[',
]
CONTROLS.forEach((control) => json.push(control, `a${control}b`))
const url = [
  '%20', '%41', '%7e', '%7E', '%2f', '%2F', '%25', '%2525', '%26', '%3D', '+', '%2b', '%e2%82%ac', '%E2%82%AC', '%f0%9f%98%80', '%F0%9F%98%80', '%c3%a9', '%C3%A9', '%00', '%0a', '%7f',
  '%', '%%', '%2', '%2%20', '%zz', '%g0', '%0g', '%+1', '%-1', '% 1', '%\n1', '%E0%A4%A', '%E0%A4', '%E0', '%C3', '%C3%', '%C3%2', '%C3%A', '%C3%28', '%C3A9', '%C3 %A9', '%80', '%BF', '%C0%80', '%C0%AF', '%C1%BF', '%E0%80%80', '%E0%9F%BF', '%E0%A0%80',
  '%ED%9F%BF', '%ED%A0%80', '%ED%BF%BF', '%EE%80%80', '%F0%80%80%80', '%F0%8F%BF%BF', '%F0%90%80%80', '%F4%8F%BF%BF', '%F4%90%80%80', '%F5%80%80%80', '%F7%BF%BF%BF', '%F8%88%80%80%80', '%FB%BF%BF%BF%BF', '%FC', '%FE', '%FF', '%f0%9f%98', '%f0%9f%98%8', '%f0%9f%98%80%f0%9f%98%80', '%ED%A0%80%ED%B0%80',
  'hello%20world', 'a%26b%3Dc', '100%', '100%25', '50% off', 'é%20😀', '%e9', '%C3%A9%e9', '😀%', '\u{10ffff}%41',
]
const unescapes = []
for (const [format, inputs] of [['html', html], ['xml', html], ['javascript', javascript], ['json', json], ['url', url]]) {
  for (const input of inputs) unescapes.push({ format, input })
}
// Every format reads every text, and every escaped text (the random ones for a few).
for (const text of texts.slice(0, FIXED + 100)) {
  for (const format of FORMATS) {
    unescapes.push({ format, input: text })
    unescapes.push({ format, input: escapeStringOrNull(text, format) })
  }
}
// What every format escapes by another's rules: a format reads a text escaped for any of them.
for (let i = 0; i < 300; i += 1) {
  const text = pick(texts)
  unescapes.push({ format: pick(FORMATS), input: escapeStringOrNull(text, pick(FORMATS)) })
}
// Random strings of what a sequence is made of.
const SYMBOLS = ['&', ';', 'amp', 'lt', '#', '39', 'x27', 'apos', '\\', 'n', 'u', '0', 'd83d', 'de00', '00e9', '"', '%', 'E0', 'A4', '80', 'F0', '9F', '98', 'C3', 'zz', ' ', '\n', 'é', '😀', '/', "'"]
for (let i = 0; i < 1800; i += 1) {
  let input = ''
  for (let j = 0, length = 1 + next(10); j < length; j += 1) input += pick(SYMBOLS)
  unescapes.push({ format: pick(FORMATS), input })
}

function escapeStringOrNull(text, format) {
  try {
    return escapeString(text, format)
  } catch {
    return ''
  }
}

// What `main` answers, with a lone surrogate as the page shows it, U+FFFD; null when it throws.
const answer = (run, input, format) => {
  try {
    return run(input, format).toWellFormed()
  } catch {
    return null
  }
}

// The Tool is handed a text whose lone surrogates are already U+FFFD, so `input` is that text and
// `expected` is what `main` answers it. `raw` is what `main` answers the text as it was (`rawThrows` where it throws), where that
// differs: only `encodeURIComponent` throws on a lone surrogate, and the Tool never has one.
const cases = (direction, run, rows) =>
  rows.map(({ format, input }) => {
    const wellFormed = input.toWellFormed()
    const row = { direction, format, input: wellFormed, expected: answer(run, wellFormed, format) }
    if (wellFormed !== input) {
      const raw = answer(run, input, format)
      if (raw === null) row.rawThrows = true
      else row.raw = raw
    }
    return row
  })
const corpus = [
  ...cases('escape', escapeString, texts.flatMap((input) => FORMATS.map((format) => ({ format, input })))),
  ...cases('unescape', unescapeString, unescapes),
]
console.log(`{"cases":[\n${corpus.map((row) => JSON.stringify(row)).join(',\n')}\n]}`)
