// The answers of `main`'s `src/utils/base64.ts` and `isValidBase64` that logic-base64-codec
// is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/base64-codec/tests/javascript/corpus.mjs > crates/logic/base64-codec/tests/javascript/corpus.json
import { decodeBase64, encodeBase64 } from '../../../../../src/utils/base64.ts'
import { isValidBase64 } from '../../../../../src/utils/validation.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Text to encode: ASCII, non-ASCII of each UTF-8 length, emoji, whitespace, line breaks.
const PIECES = ['a', 'Z', '0', ' ', '\t', '\n', '\r\n', '+', '/', '=', '<', '>', '&', '"', "'", 'é', 'ß', 'こ', 'ん', '漢', '🚀', '😀', '\u{feff}', '\u{0}', '\u{7f}', '\u{80}', '\u{7ff}', '\u{800}', '\u{ffff}', '\u{10000}', '\u{10ffff}', '\u{200b}', 'e\u{301}']
const texts = [
  '', ' ', '   ', '\n', 'f', 'fo', 'foo', 'foob', 'fooba', 'foobar', 'Hello, World!', 'こんにちは', '🚀', '🚀🎉',
  '<>&"\'\n\t', '>>>', '???', '~~~', '\u{feff}', '\u{feff}Hi', 'Hi\u{feff}', 'a'.repeat(3000), 'é'.repeat(300), '🚀'.repeat(150),
]
for (let i = 0; i < 600; i += 1) {
  let text = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) text += pick(PIECES)
  texts.push(text)
}

// Text to decode: what encodes, forgiven forms of it, and what is not Base64 at all.
const bytesOf = (bytes) => btoa(String.fromCharCode(...bytes))
const inputs = [
  '', 'A', 'AA', 'AAA', 'AAAA', 'AA==', 'AAA=', 'AAAA=', 'A===', '====', '===', '==', '=', 'AA=A', '=AAA', 'A=AA',
  'SGVsbG8=', 'SGVsbG8', 'SGVsbG8==', 'dGVzdA==', 'dGVzdA=', 'dGVzdA', 'Zm9v', 'Zm9vYg', 'Zm9vYg=', 'Zm9vYg==', 'Zh==', 'Zm9',
  'SGVs bG8=', ' SGVsbG8= ', 'SGVs\nbG8=', 'SGVs\r\nbG8=', 'SGVs\tbG8=', 'SGVs\u{c}bG8=', 'SGVs\u{b}bG8=', 'SGVs\u{a0}bG8=', 'SGVsbG8=\n', '\nSGVsbG8=',
  'S GVsbG8', 'SG VsbG8=', 'S G V s b G 8 =', 'SGVsbG8 =', 'SGVsbG8= =', '!@#$', '!!!not-base64!!!', 'SGVs-G8=', 'SGVs_G8=', 'SGVs.bG8=',
  'SGVs\u{e9}bG8=', 'ＳＧＶｓ', '😀😀😀😀', 'SGVs😀bG8=', 'SGVsbG8=😀', '٣٣٣٣', 'ǅǅǅǅ',
  '77u/SGk=', '77u/77u/', '77u/', '77u', '/8MoQQ==', '4oA=', '4oA', 'wA==', 'gA==', '/w==', '8J+agA==', '8J+ag', '8J+a', 'wCg=', '7aCA', '9JCAgA==', '9JCA', '8JCAgA==',
  '44GT44KT44Gr44Gh44Gv', '44GT44KT44Gr44Gh44G', '44GT44KT44Gr44Gh', '+/+/', '+/+', '+/', '-_-_', 'AAAAAAAA', 'AAAAAAA=', 'AAAAAA==',
]
for (const text of texts) {
  const encoded = encodeBase64(text)
  inputs.push(encoded, encoded.replace(/=+$/, ''), `${encoded.slice(0, 4)} ${encoded.slice(4)}`, `${encoded}\n`)
}
// Random bytes: the UTF-8 that is ill-formed, from every length.
for (let i = 0; i < 500; i += 1) {
  const bytes = Array.from({ length: 1 + next(9) }, () => (next(3) === 0 ? 0x80 + next(0x80) : pick([0xc0, 0xc2, 0xe0, 0xed, 0xef, 0xf0, 0xf4, 0xf5, 0xff, 0x7f, 0x41])))
  inputs.push(bytesOf(bytes), bytesOf(bytes).replace(/=+$/, ''))
}
// Random strings of the alphabet and what is near it.
const SYMBOLS = ['A', 'Q', 'g', 'z', '0', '9', '+', '/', '=', '=', ' ', '\n', '-', '_', '!', 'é', '😀']
for (let i = 0; i < 700; i += 1) {
  let input = ''
  for (let j = 0, length = 1 + next(12); j < length; j += 1) input += pick(SYMBOLS)
  inputs.push(input)
}

// atob and TextDecoder, as decodeBase64 does them; null when it throws.
const decoded = (input) => {
  try {
    return decodeBase64(input)
  } catch {
    return null
  }
}

const corpus = {
  encodes: texts.map((text) => ({ text, encoded: encodeBase64(text) })),
  decodes: inputs.map((input) => ({ input, valid: isValidBase64(input), decoded: decoded(input) })),
}
const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(`{"encodes":[\n${lines(corpus.encodes)}\n],\n"decodes":[\n${lines(corpus.decodes)}\n]}`)
