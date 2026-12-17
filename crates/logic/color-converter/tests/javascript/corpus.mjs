// The answers of `main`'s Color Converter that logic-color-converter is held to
// (tests/javascript.rs). `main` converts with its wasm module `color`, built from
// wasm/crates/color; its handlers (`ColorConvertor.tsx`) sit inside the component
// and cannot be imported, so the ones that decide what the boxes hold are copied
// here and run against the module's real `convert_color`. Regenerate the corpus
// with Node, from a Node build of the module:
//   wasm-pack build wasm/crates/color --target nodejs --dev --out-dir "$DIR"
//   COLOR_WASM="$DIR/color.js" node crates/logic/color-converter/tests/javascript/corpus.mjs \
//     > crates/logic/color-converter/tests/javascript/corpus.json
import { createRequire } from 'node:module'

const wasm = createRequire(import.meta.url)(process.env.COLOR_WASM)

const KEYS = ['hex', 'rgb', 'oklch', 'hsl', 'lab', 'lch']
const ERROR_MESSAGES = {
  hex: 'Enter a valid hex color (e.g., #3B82F6)',
  hsl: 'Enter a valid HSL color (e.g., hsl(217 91% 60%))',
  lab: 'Enter a valid LAB color (e.g., lab(54 -4 49))',
  lch: 'Enter a valid LCH color (e.g., lch(54 49 97))',
  oklch: 'Enter a valid OKLCH color (e.g., oklch(0.65 0.20 260))',
  rgb: 'Enter a valid RGB color (e.g., rgb(59, 130, 246))',
}
const emptyColors = { hex: '', hsl: '', lab: '', lch: '', oklch: '', rgb: '' }

// What `useToolComputation` does with one input, and what the component then
// puts in the boxes (`onError`, and the effect that adopts a result).
const settle = (format, value) => {
  if (!value.trim()) return { blank: true }
  try {
    return { blank: false, fields: { ...wasm.convert_color(value, format) } }
  } catch {
    return { blank: false, error: ERROR_MESSAGES[format], fields: { ...emptyColors, [format]: value } }
  }
}

// The picker's value, as the component computes it.
const pickerValue = (hex) => (/^#[0-9a-f]{6}$/i.test(hex) ? hex : '#000000')

let seed = 0x2545f491
const random = () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const int = (n) => Math.floor(random() * n)
const pick = (list) => list[int(list.length)]

const WHITESPACE = ['', ' ', '  ', '\t', '\n', '\r\n', ' ', '﻿', ' ', ' ', '\u0085', '​']

// Every format, both ways: colours written in each format by the module itself,
// then fed back as inputs of that format.
const colours = []
for (const hex of ['#000000', '#ffffff', '#ff0000', '#00ff00', '#0000ff', '#c08081', '#3b82f6', '#808080', '#7f7f7f', '#fe0100']) colours.push(hex)
for (let i = 0; i < 260; i++) colours.push('#' + int(0x1000000).toString(16).padStart(6, '0'))

const inputs = []
const add = (format, input) => inputs.push({ format, input })

for (const hex of colours) {
  const all = wasm.convert_color(hex, 'hex')
  for (const format of KEYS) add(format, all[format])
}

// Hex: short and long, with and without the hash, either case, with whitespace.
const HEX = [
  '', '#', '##', '###', '#f', '#ff', '#fff', '#ffff', '#fffff', '#ffffff', '#fffffff', '#ffffffff', '#fffffffff',
  'fff', 'ffffff', 'FFF', 'FfFfFf', '#ABC', '#aBc', '#abcdef', '#ABCDEF', '#abg', '#ggg', '#12345', '#1234567',
  '#ZZZZZZ', '#invalid', 'invalid', 'red', 'transparent', '#-12', '#+12', '#1 2 3', '# fff', '#f f f', '#0x123', '#１２３',
  '#٣٣٣', '#ff000080', '#F00F', '0xfff', '\u{1f600}',
]
for (const hex of HEX) add('hex', hex)
for (const hex of ['#fff', '#abcdef', '#3B82F6']) for (const a of WHITESPACE) for (const b of WHITESPACE) add('hex', a + hex + b)
for (let n = 0; n < 4096; n += 7) add('hex', '#' + n.toString(16).padStart(3, '0'))

// RGB: out of range, signs, decimals, exponents, separators, case, names.
const channel = ['0', '1', '127', '127.5', '128', '254.5', '255', '255.4', '255.5', '256', '300', '999', '-0', '-1', '+1', '1.5', '1e2', '1e-1', '0x10', 'NaN', 'nan', 'Infinity', 'inf', '-inf', '', '.5', '5.', '1_0', '１', '50%', 'abc']
for (const r of channel) for (const g of ['0', '128', '255']) for (const b of ['0', '255', '256', '-1']) add('rgb', `rgb(${r}, ${g}, ${b})`)
for (const text of [
  'rgb(0,0,0)', 'rgb(0 0 0)', 'rgb(0, 0 0)', 'rgb( 1 , 2 , 3 )', 'RGB(1, 2, 3)', 'Rgb(1,2,3)', 'rgba(1, 2, 3, 0.5)', 'rgba(1, 2, 3)', 'rgb(1, 2, 3, 4)',
  'rgb(1, 2)', 'rgb(1)', 'rgb()', 'rgb(', 'rgb', 'rgb(invalid)', 'rgb(1, 2, 3', 'rgb 1, 2, 3', '1, 2, 3', 'rgb(1,2,3)x', 'xrgb(1,2,3)', 'rgb(59, 130, 246) ',
  'rgb(1; 2; 3)', 'rgb(1/2/3)', 'rgb(1,,2,3)', 'rgb(,1,2)', 'rgb(0, -1, 0)', 'rgb(256, 0, 0)', 'rgb(0, 256, 0)', 'rgb(0, 0, 256)',
]) add('rgb', text)
for (const a of WHITESPACE) for (const b of WHITESPACE) add('rgb', `${a}rgb(59, 130, 246)${b}`)

// HSL.
const hue = ['0', '0.5', '30', '119.5', '180', '359', '359.99', '360', '361', '-1', '-0', '720', '1e2', 'NaN', 'inf', '120deg', '0.5turn', '']
const pct = ['0%', '0.5%', '50%', '50.005%', '99.995%', '100%', '100.01%', '101%', '-1%', '50', '50 %', '%', '']
for (const h of hue) for (const s of pct) for (const l of ['0%', '50%', '100%', '101%', '33.33%']) add('hsl', `hsl(${h} ${s} ${l})`)
for (const text of ['hsl(0, 0%, 0%)', 'hsl(0,0%,0%)', 'HSL(0 0% 0%)', 'hsla(0 0% 0% / 0.5)', 'hsl(0 0% 0% / 0.5)', 'hsl(invalid)', 'hsl(0, 101%, 50%)', 'hsl(0, 0%, 101%)', 'hsl(217 91% 60%)', 'hsl(0 0% 50%)', 'hsl(0 0% 49.99%)', 'hsl(0 0% 50.01%)']) add('hsl', text)

// LAB, LCH, OKLCH.
const L = ['0', '0.0049', '0.5', '50', '54', '99.99', '100', '100.5', '101', '-1', 'NaN', 'inf', '']
const ab = ['0', '-4', '49', '127', '128', '-128', '200', '-200', '201', '-201', '0.005', '-0.005', 'NaN']
for (const l of L) for (const a of ab) for (const b of ['0', '49', '-128', '129']) add('lab', `lab(${l} ${a} ${b})`)
for (const l of L) for (const c of ['0', '0.005', '49', '150', '230', '231', '-1', 'NaN', 'inf']) for (const h of ['0', '97', '359', '359.99', '360', '-1', '720']) add('lch', `lch(${l} ${c} ${h})`)
const OL = ['0', '0.00005', '0.5', '0.6655', '0.99995', '1', '1.0001', '2', '-0.5', 'NaN', 'inf', '']
for (const l of OL) for (const c of ['0', '0.00005', '0.0797', '0.2', '0.4', '1', '-0.5', 'NaN', 'inf', '-inf']) for (const h of ['0', '18.38', '260', '359', '359.99', '360', '-1', '720']) add('oklch', `oklch(${l} ${c} ${h})`)
for (const text of ['lab(invalid)', 'lch(invalid)', 'oklch(invalid)', 'lab(54 -4 49)', 'LAB(54 -4 49)', 'lab(54, -4, 49)', 'lab(54 -4 49 / 1)', 'lab(54% -4 49)', 'oklch(0.65 0.20 260)', 'oklch(65% 0.2 260)', 'oklch(0.65 0.20 260deg)', 'lch(54 49 97)', 'lab(0 0 0)', 'lab(100 0 0)', 'lch(0 0 0)', 'lch(100 0 0)', 'oklch(0 0 0)', 'oklch(1 0 0)']) add(text.split('(')[0].toLowerCase(), text)

// Blank and wrong-format input in every format.
for (const format of KEYS) for (const text of ['', ' ', '   ', '\t', ' ', '﻿', '\u0085', 'garbage', '#fff', 'rgb(1, 2, 3)', 'hsl(0 0% 0%)', 'lab(0 0 0)', 'lch(0 0 0)', 'oklch(0 0 0)']) add(format, text)

// Random colours in every format, with the source's own text perturbed: the
// source field must keep it exactly as typed.
for (let i = 0; i < 400; i++) {
  const format = pick(KEYS)
  const all = wasm.convert_color(pick(colours), 'hex')
  add(format, pick(WHITESPACE) + all[format] + pick(WHITESPACE))
}

const unique = [...new Map(inputs.map((i) => [`${i.format}\u0000${i.input}`, i])).values()]
const cases = unique.map(({ format, input }) => ({ format, input, ...settle(format, input) }))

const pickers = unique.filter(({ format }) => format === 'hex').map(({ input }) => ({ text: input, value: pickerValue(input) }))

process.stdout.write(JSON.stringify({ cases, pickers }) + '\n')
