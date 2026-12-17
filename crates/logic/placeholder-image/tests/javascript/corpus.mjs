// The answers of `main`'s Placeholder Image Generator that logic-placeholder-image
// is held to (tests/javascript.rs). `src/utils/placeholder-image.ts` is imported
// as it is; the Tool's `toPlaceholderOptions` and `toPickerHex` sit inside
// `PlaceholderImageGenerator.tsx` and cannot be imported, so their lines are
// copied here. The canvas is a stand-in whose text is a fixed share of the font
// wide, so `generatePlaceholderCanvas` runs for real and the fonts it sets are
// what the port is held to. Regenerate the corpus with Node 24 or later:
//   node crates/logic/placeholder-image/tests/javascript/corpus.mjs \
//     > crates/logic/placeholder-image/tests/javascript/corpus.json
const { generatePlaceholderCanvas, generatePlaceholderSvg } = await import(
  '../../../../../src/utils/placeholder-image.ts'
)

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// `PlaceholderImageGenerator.tsx`.
const MAX_DIMENSION = 4096
const HEX_PATTERN = /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/
const toPickerHex = (hex) => {
  if (/^#[0-9a-fA-F]{6}$/.test(hex)) return hex
  const m = hex.match(/^#([0-9a-fA-F])([0-9a-fA-F])([0-9a-fA-F])$/)
  return m ? `#${m[1]}${m[1]}${m[2]}${m[2]}${m[3]}${m[3]}` : '#000000'
}
const parseDimension = (value) => (typeof value === 'string' && value.trim() ? Number(value) : NaN)
const toPlaceholderOptions = ({ bgColor, height, text, textColor, width }) => {
  const w = Math.round(parseDimension(width))
  const h = Math.round(parseDimension(height))
  if (!Number.isFinite(w) || !Number.isFinite(h) || w <= 0 || h <= 0) {
    throw new Error('Enter valid dimensions (e.g., 800 x 600)')
  }
  if (w > MAX_DIMENSION || h > MAX_DIMENSION) throw new Error(`Maximum dimension is ${MAX_DIMENSION}x${MAX_DIMENSION}`)
  if (typeof bgColor !== 'string' || !HEX_PATTERN.test(bgColor)) throw new Error('Pick a valid background color')
  if (typeof textColor !== 'string' || !HEX_PATTERN.test(textColor)) throw new Error('Pick a valid text color')
  return { bgColor, height: h, text: typeof text === 'string' ? text : '', textColor, width: w }
}

// A canvas that records the fonts set on it and measures text as a share of
// the font's size.
const drawn = (options) => {
  const fonts = []
  let font = ''
  const context = {
    fillRect() {},
    fillText() {},
    measureText: (text) => ({ width: text.length * Number(/bold (\S+)px/.exec(font)[1]) * 0.55 }),
    get font() {
      return font
    },
    set font(value) {
      font = value
      fonts.push(value)
    },
  }
  globalThis.document = { createElement: () => ({ getContext: () => context }) }
  generatePlaceholderCanvas(options)
  return fonts
}

const SIDES = [
  '800', '600', '1', '10', '150', '1200', '4096', '4097', '5000', '0', '-1', '0.4', '0.5', '1.5', '2.5', '4095.5',
  '4096.4', '4096.5', '', ' ', '  640  ', '\t480\n', '﻿90 ', '\u0085100', 'abc', 'wide', '1e2', '1e3', '1e5',
  '1E2', '.5e1', '5.', '.', '0x20', '0X1F', '0o17', '0b101', '-0x10', '+7', '+', '-', 'Infinity', '-Infinity', 'NaN',
  '1_000', '12px', '1,5', '٣', '999999999999999999999', '1e999', '0.1', '99.5', '300', '200', '630', '1080', '1920',
]
const COLOURS = [
  '#cccccc', '#666666', '#abc', '#ABC', '#A1b2C3', '#000', '#fff', '#FFFFFF', '#ff0000', '#abcd', '#abcde', 'abc',
  'red', '', '#', '#ggg', '#abcdeg', '#abc ', ' #abc', '#abc\n', '"red"', '#12', '#1234567',
]
const TEXTS = [
  '', 'Hello', 'Hello World', ' ', '  padded  ', '800x600', '<b>&"\'</b>', '</text><script>alert(1)</script>',
  'é', '日本語', '😀', '😀😀😀😀😀😀😀😀', 'a'.repeat(10), 'a'.repeat(11), 'a'.repeat(40), 'a'.repeat(120),
  'W'.repeat(300), 'line\nbreak', 'tab\there', '100%', 'a b c d e f g h i j k l m n o p', 'x'.repeat(1000),
  '\u0000', '​', 'é'.repeat(30),
]

// FNV-1a over UTF-16 units: a long text is held to its hash, and a short one is
// kept to read.
const hash = (text) => {
  let h = 0x811c9dc5
  for (let i = 0; i < text.length; i += 1) h = Math.imul(h ^ text.charCodeAt(i), 0x01000193) >>> 0
  return h
}
const KEEP = 700

const generated = []
const add = (width, height, bgColor, text, textColor) => {
  const fields = { bgColor, height, text, textColor, width }
  try {
    const options = toPlaceholderOptions(fields)
    const svg = generatePlaceholderSvg(options)
    const fonts = drawn(options)
    generated.push({
      ...fields,
      alt: `Placeholder preview: ${options.text || `${options.width}x${options.height}`}, background ${options.bgColor}, text ${options.textColor}`,
      dataUrlHash: hash(`data:image/svg+xml,${encodeURIComponent(svg)}`),
      fonts: { count: fonts.length, hash: hash(fonts.join('\n')), last: fonts.at(-1) },
      stem: `placeholder-${options.width}x${options.height}`,
      svg: svg.length < KEEP ? svg : undefined,
      svgHash: hash(svg),
    })
  } catch (error) {
    generated.push({ ...fields, error: error.message })
  }
}
// Every side with the defaults, then every colour and text, then a seeded mix.
for (const side of SIDES) {
  add(side, '600', '#cccccc', '', '#666666')
  add('800', side, '#cccccc', '', '#666666')
}
for (const colour of COLOURS) {
  add('800', '600', colour, '', '#666666')
  add('800', '600', '#cccccc', '', colour)
}
for (const text of TEXTS) {
  for (const [width, height] of [['800', '600'], ['150', '150'], ['200', '200'], ['1200', '630'], ['100', '100'], ['20', '2000'], ['4096', '4096'], ['1', '1']]) {
    add(width, height, '#cccccc', text, '#666666')
  }
}
for (let i = 0; i < 600; i += 1) {
  add(pick(SIDES), pick(SIDES), pick(COLOURS), pick(TEXTS), pick(COLOURS))
}
for (let i = 0; i < 400; i += 1) {
  const text = 'ab '.repeat(next(60))
  add(String(1 + next(4096)), String(1 + next(4096)), '#cccccc', text, '#666666')
}

const picker = [...COLOURS, '#cccccc', '#F0a', '#0a0'].map((hex) => ({ hex, picker: toPickerHex(hex), valid: HEX_PATTERN.test(hex) }))

process.stdout.write(JSON.stringify({ generated, picker }))
