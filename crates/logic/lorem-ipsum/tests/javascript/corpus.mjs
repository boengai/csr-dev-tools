// The answers logic-lorem-ipsum is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/lorem-ipsum/tests/javascript/corpus.mjs > crates/logic/lorem-ipsum/tests/javascript/corpus.json
//
// The text: `main`'s `src/utils/lorem-ipsum.ts` is run as it is. It is
// deterministic (a hash of the word's position), so no random sequence has to
// be shared: both sides make the same text from the same count, unit and opener.
// The word list: `LOREM_WORDS` is not exported, so it is read out of the file.
// The count: `LoremIpsumGenerator.tsx` holds a count with one expression, read
// out of that file and run here.
import { readFileSync } from 'node:fs'

import { generateLoremIpsum } from '../../../../../src/utils/lorem-ipsum.ts'

const read = (path) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

const list = read('src/utils/lorem-ipsum.ts').match(/const LOREM_WORDS = \[([\s\S]*?)\]/)
if (!list) throw new Error('src/utils/lorem-ipsum.ts no longer has LOREM_WORDS: update the corpus')
const words = [...list[1].matchAll(/'([^']+)'/g)].map((match) => match[1])

const component = read('src/components/feature/text/LoremIpsumGenerator.tsx')
const max = component.match(/const MAX_COUNT = (\d+)/)
const clamp = component.match(/Math\.min\(MAX_COUNT, Math\.max\(1, Math\.floor\(count\)\)\)/)
if (!max || !clamp) throw new Error('LoremIpsumGenerator.tsx no longer clamps the count that way: update the corpus')
const held = new Function('count', 'MAX_COUNT', `return ${clamp[0]}`)

// A count is written as text, since `String` is the shortest text that reads
// back as the same number. Only finite ones: `main` rejects a count that is
// not one before it holds it, and JSON has no NaN to hold its answer in.
const COUNTS = [
  '0', '-0', '1', '2', '3', '5.7', '10', '49', '49.9', '50', '50.5', '51', '100', '1000',
  '-1', '-100', '0.5', '0.9999999999999999', '1.0000000000000002', '49.99999999999999', '50.00000000000001', '1e21',
  '1e300', '1.7976931348623157e308', '-1e300', '5e-324', '-5e-324', '2147483647', '4294967296', '9007199254740993',
]
for (let n = -3; n <= 55; n += 1) COUNTS.push(String(n), String(n + 0.5), String(n + 0.999))
const counts = [...new Set(COUNTS)].map((input) => ({ input, count: held(Number(input), Number(max[1])) }))

// Each unit with the opener on and off: every count up to the clamp and past it
// for words and sentences, fewer for paragraphs (each is long), then large ones
// for the hash to wander over the whole list.
const COUNTS_OF = {
  paragraphs: [...Array(13).keys(), 25, 49, 50, 51, 100],
  sentences: [...Array(61).keys(), 100, 200],
  words: [...Array(61).keys(), 100, 200, 500, 1000],
}
const texts = []
for (const [unit, sizes] of Object.entries(COUNTS_OF)) {
  for (const opener of [false, true]) {
    for (const count of sizes) texts.push({ count, opener, text: generateLoremIpsum(count, unit, opener), unit })
  }
}

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(
  `{"words":${JSON.stringify(words)},\n"counts":[\n${lines(counts)}\n],\n"texts":[\n${lines(texts)}\n]}`,
)
