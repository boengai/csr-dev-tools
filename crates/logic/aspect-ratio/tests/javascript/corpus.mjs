// The answers of `main`'s `src/utils/aspect-ratio.ts` that logic-aspect-ratio
// is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/aspect-ratio/tests/javascript/corpus.mjs > crates/logic/aspect-ratio/tests/javascript/corpus.json
import {
  calculateDimension,
  parseRatio,
  simplifyRatio,
  solveAspectRatio,
} from '../../../../../src/utils/aspect-ratio.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// Numbers are written as text: JSON has no Infinity or NaN, and `String` is the
// shortest text that reads back as the same number.
const show = (value) => String(value)
const attempt = (run) => {
  try {
    return { value: run() }
  } catch (error) {
    return { error: error.message }
  }
}

// Boxes: what a visitor types, and where JavaScript's `Number` and Rust's parser differ.
const BOXES = [
  '1920', '1080', '1', '2', '3', '7', '16', '9', '100', '600', '800', '1000', '1921', '1081', '2560', '720', '0', '-5', '-0',
  '0.4', '0.5', '2.5', '1.5', '100.4', '1920.4', '.5', '5.', '+7', '1e3', '1E3', '1e-3', '1e21', '1e22', '1e300', '1e400',
  '12345678901234567890', '123456789012345678901234', '0.1', '0.3', '0x10', '0X1f', '0b11', '0o17', '0xFFFFFFFFFFFFFFFFFFFF',
  `0x${'f'.repeat(40)}`, `0x1${'0'.repeat(40)}`, `0x${'f'.repeat(33)}1234`, `0b${'1'.repeat(200)}`, `0o${'7'.repeat(60)}`,
  'Infinity', '+Infinity', '-Infinity', 'infinity', 'inf', 'NaN', 'abc', '1_000', '1 000', '1,000', '١٢', '１２', '', '  ',
  ' 640 ', ' 640 ', '\t640\n', '\u{feff}640', '\u0085640', '1e', 'e1', '.', '+', '-', '--1', '0x', '-0x10',
]
const RATIOS = [
  '16:9', '4:3', '1:1', '21:9', '9:16', '3:2', '1.778', '1.5', '2', '0.5', '.5', '5.', 'abc', '0:9', '16:0', '-16:9', '16:9:4',
  ' 16:9 ', '16 : 9', '16:', ':9', ':', '', '  ', '16:9\n', '1e1:5', '0x10:9', 'Infinity:1', '1:Infinity', 'Infinity:Infinity',
  'Infinity', '1e400:1', '1:1e400', '1e-400:1', '1e-320:1', '2.5:1', '1.5:1.5', '100000:1', '1:100000', 'NaN:9', '9:NaN', 'inf',
]
const LOCKS = [null, 'width', 'height']
const SIDES = ['width', 'height']

const solves = []
const solve = (input) => solves.push({ ...input, ...attempt(() => solveAspectRatio(input)) })
const nothing = { height: '', lastEdited: 'width', locked: null, ratio: '', width: '' }
// Every box on its own, and every ratio on its own, from each source.
for (const source of ['width', 'height', 'ratio']) {
  for (const box of BOXES) {
    solve({ ...nothing, source, width: box })
    solve({ ...nothing, source, height: box, lastEdited: 'height' })
  }
  for (const ratio of RATIOS) solve({ ...nothing, source, ratio, width: '1920' })
}
// Boxes and a ratio together, with the lock and the box edited last, drawn from the same lists.
for (let i = 0; i < 2500; i += 1) {
  solve({
    height: pick(BOXES),
    lastEdited: pick(SIDES),
    locked: pick(LOCKS),
    ratio: next(3) === 0 ? '' : pick(RATIOS),
    source: pick(['width', 'height', 'ratio']),
    width: pick(BOXES),
  })
}

const numberTexts = [...BOXES, ...RATIOS]
const FUZZ = [...'0123456789', ...'0123456789', '.', 'e', 'E', '+', '-', 'x', 'X', 'b', 'o', 'a', 'f', ' ', '_', 'I', 'n', 'f', 'i', 't', 'y', '\n', ' ', '١']
for (let i = 0; i < 1500; i += 1) {
  const length = 1 + next(8)
  numberTexts.push(Array.from({ length }, () => pick(FUZZ)).join(''))
}
// Prefixed integers of any length: where the 53 bits a float keeps end, the half above them and what is below it decide the rounding.
for (const [prefix, radix, size] of [['0x', 16, 4], ['0o', 8, 3], ['0b', 2, 1]]) {
  for (let i = 0; i < 150; i += 1) {
    const length = 1 + next(Math.ceil(700 / size))
    const digits = Array.from({ length }, () => (next(3) === 0 ? '0' : (radix - 1 - next(radix)).toString(radix))).join('')
    numberTexts.push(`${prefix}${digits}`)
  }
  // A 1, then zeros, then a 1 at each place past the float's 53 bits: a tie, and a tie broken by a digit far below it.
  for (let place = 50; place < 62; place += 1) {
    const bits = `1${'0'.repeat(place)}1${'0'.repeat(next(80))}${next(2)}`
    const padded = bits.padStart(Math.ceil(bits.length / size) * size, '0')
    const digits = padded.match(new RegExp(`.{${size}}`, 'g')).map((chunk) => parseInt(chunk, 2).toString(radix)).join('')
    numberTexts.push(`${prefix}${digits}`)
  }
}
// Doubles halfway between two shortest texts, which JavaScript writes with the even last digit: a whole
// number and an odd number of 128ths, where the spacing of floats passes 1e-6, and small numbers with few binary places.
for (const power of [31, 33, 36, 40, 44, 46]) {
  for (const k of [1, 3, 5, 7, 9, 25, 63, 127]) {
    numberTexts.push(String(2 ** power + k / 128), String(-(2 ** power) - k / 128))
  }
}
for (const bits of [21, 23, 24, 25, 27, 30, 33, 40, 45]) {
  for (const k of [1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31]) numberTexts.push(String(k / 2 ** bits))
}
for (const power of [54, 56, 60, 64, 70, 80]) {
  for (const k of [1, 3, 5, 7, 9, 11]) numberTexts.push(String(k * 2 ** power + 2 ** (power - 1)))
}
const numbers = numberTexts.map((input) => ({ input, value: show(Number(input)), negativeZero: Object.is(Number(input), -0) }))

// `Math.round(x).toString()`, over numbers, halves, the floating-point edge and the exponent form.
const roundTexts = [
  '0', '0.5', '1.5', '2.5', '-0.5', '-1.5', '-2.5', '0.49999999999999994', '4503599627370495.5', '4503599627370497',
  '9007199254740993', '1e20', '1e21', '1.5e21', '123456789012345680000', '1e300', 'Infinity', '-Infinity', 'NaN', '-0', '-0.3',
  '1e-7', '0.0000001', '100.4999', '100.5', '1920.4', '56.2445',
]
for (let i = 0; i < 300; i += 1) roundTexts.push(`${next(100000)}.${next(10)}${next(10)}`)
const rounds = roundTexts.map((input) => ({ input, value: show(Math.round(Number(input))) }))

const ratios = [...RATIOS, ...BOXES].map((input) => {
  const parsed = parseRatio(input)
  return { input, parsed: parsed && { w: show(parsed.w), h: show(parsed.h) } }
})

const SIZES = ['1920', '1080', '1', '2', '12', '1921', '2560', '0', '0.3', '0.5', '2.5', '1920.4', '-1', '1e15', '1e21', '3e300', '9007199254740993', 'Infinity', 'NaN', '7', '49']
const simplified = []
for (const w of SIZES) for (const h of SIZES) simplified.push({ w, h, ...attempt(() => simplifyRatio(Number(w), Number(h))) })

const KNOWNS = ['1920', '1080', '0', '-5', '0.3', '1e21', 'Infinity', 'NaN', '1e-320', '3e300']
const SIDES_OF_RATIO = ['16', '9', '4', '1.778', '0', '-1', 'Infinity', 'NaN', '1e-320', '1e300']
const dimensions = []
for (const known of KNOWNS)
  for (const w of SIDES_OF_RATIO)
    for (const h of SIDES_OF_RATIO)
      for (const solveFor of SIDES)
        dimensions.push({ known, w, h, solveFor, value: show(calculateDimension(Number(known), Number(w), Number(h), solveFor)) })

const lines = (rows) => rows.map((row) => JSON.stringify(row)).join(',\n')
console.log(
  `{"numbers":[\n${lines(numbers)}\n],\n"rounds":[\n${lines(rounds)}\n],\n"ratios":[\n${lines(ratios)}\n],\n"simplified":[\n${lines(simplified)}\n],\n"dimensions":[\n${lines(dimensions)}\n],\n"solves":[\n${lines(solves)}\n]}`,
)
