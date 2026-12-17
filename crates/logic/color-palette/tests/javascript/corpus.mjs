// The answers of `main`'s Color Palette Generator that logic-color-palette is
// held to (tests/javascript.rs). `src/utils/color-palette.ts` is imported as it
// is, over a Node build of the wasm module `color` (loader.mjs); the component's
// own `generate` and `formatHsl` sit inside `ColorPaletteGenerator.tsx` and
// cannot be imported, so their lines are copied here. Regenerate the corpus
// with Node, from a Node build of the module:
//   wasm-pack build wasm/crates/color --target nodejs --dev --out-dir "$DIR"
//   COLOR_WASM="$DIR/color.js" node crates/logic/color-palette/tests/javascript/corpus.mjs \
//     > crates/logic/color-palette/tests/javascript/corpus.json
import { register } from 'node:module'

register('./loader.mjs', import.meta.url)
const palette = await import('../../../../../src/utils/color-palette.ts')

const HARMONIES = ['analogous', 'complementary', 'triadic', 'split-complementary', 'monochromatic']
const GENERATORS = {
  analogous: palette.generateAnalogousPalette,
  complementary: palette.generateComplementaryPalette,
  monochromatic: palette.generateMonochromaticPalette,
  'split-complementary': palette.generateSplitComplementaryPalette,
  triadic: palette.generateTriadicPalette,
}

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// `ColorPaletteGenerator.tsx`: what a swatch says, the hex pattern and the error.
const HEX_PATTERN = /^#?([0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/
const INVALID_HEX = 'Enter a valid hex color (e.g., #3B82F6)'
const formatHsl = (hsl) => `hsl(${Math.round(hsl.h)} ${Math.round(hsl.s)}% ${Math.round(hsl.l)}%)`

// The Tool's `generate`, for text and a harmony, as the status slot and the
// swatches show it.
const generate = async (hex, harmony) => {
  if (typeof hex !== 'string' || !HEX_PATTERN.test(hex.trim())) return { error: INVALID_HEX }
  let colors
  try {
    colors = await palette.generatePalette(hex.trim(), harmony)
  } catch {
    return { error: INVALID_HEX }
  }
  return {
    css: palette.formatPaletteAsCss(colors),
    swatches: colors.map((color) => ({
      details: [color.hex, color.rgb, formatHsl(color.hsl)],
      h: String(color.hsl.h),
      l: String(color.hsl.l),
      s: String(color.hsl.s),
    })),
  }
}

// A number is text in the corpus, as `String` writes it: `serde_json` reads a
// float to within one ulp, and a hue differs from `main`'s in the last digit.
const channel = () => next(256).toString(16).padStart(2, '0')
const texts = [
  '#3b82f6', '3b82f6', '#3B82F6', '#f00', 'f00', '#000', '#000000', '#fff', '#ffffff', '#FFF', '#ff0000', '#00ff00',
  '#0000ff', '#ffff00', '#00ffff', '#ff00ff', '#808080', '#7f7f7f', '#010101', '#fefefe', '#ff0001', '#fe0000',
  '#ff0100', '#10b981', '#c08081', '#f97316', '#8b5cf6',
  // Text that is no colour, or one with whitespace around it.
  '', '#', '##fff', '#ff', '#ffff', '#fffff', '#fffffff', '#zzz', 'not-a-color', '0x3b82f6', 'rgb(1, 2, 3)', '#12g',
  ' #3b82f6', '#3b82f6 ', '\t#f00\n', ' #f00', '﻿#f00', ' #f00', '\u0085#f00', '# f00', '#f 00', '#ｆｆｆ',
  '#😀', '\n', '   ',
]
for (let i = 0; i < 120; i++) texts.push(`#${channel()}${channel()}${channel()}`)
for (let i = 0; i < 30; i++) texts.push(`#${next(16).toString(16)}${next(16).toString(16)}${next(16).toString(16)}`)

const generated = []
for (const hex of texts) {
  for (const harmony of HARMONIES) generated.push({ hex, harmony, ...(await generate(hex, harmony)) })
}

// A colour in HSL, straight to each harmony: the spec's own entry points. A
// hue that two decimals round up to 360 throws in `main`, and is kept.
const values = [0, 0.004, 0.005, 0.01, 0.125, 0.5, 1, 14.99, 15, 15.01, 29.99, 30, 45.5, 50, 59.8, 85, 99.99, 100]
const hues = [0, 0.01, 1, 30, 59.99, 60, 119.5, 120, 180, 217, 240, 300, 329.99, 330, 359, 359.99, 359.994, 359.995, 359.999, 360]
const colors = []
const spot = async (harmony, h, s, l) => {
  try {
    const made = await GENERATORS[harmony]({ h, l, s })
    colors.push({ harmony, h: String(h), s: String(s), l: String(l), colors: made.map((c) => [c.hex, c.rgb, String(c.hsl.h), String(c.hsl.s), String(c.hsl.l)]) })
  } catch {
    colors.push({ harmony, h: String(h), s: String(s), l: String(l), colors: null })
  }
}
for (const harmony of HARMONIES) {
  for (let i = 0; i < 90; i++) await spot(harmony, pick(hues), pick(values), pick(values))
  for (let i = 0; i < 60; i++) await spot(harmony, next(36000) / 100, next(10001) / 100, next(10001) / 100)
}
// Numbers that are exactly halfway at two decimals (the eighths): `toFixed(2)`
// rounds them away from zero, where Rust's `{:.2}` rounds to the even digit.
const ties = [0.125, 0.375, 0.625, 0.875, 8.125, 8.375, 8.625, 8.875, 33.625, 66.375, 91.125, 99.875]
for (const harmony of HARMONIES) {
  for (const tie of ties) {
    await spot(harmony, 180, tie, 50)
    await spot(harmony, 180, 50, tie)
    await spot(harmony, tie, 50, 50)
    await spot(harmony, 217.375, tie, 33.625)
  }
}
for (const harmony of HARMONIES) {
  await spot(harmony, 217, 91.18, 59.8)
  await spot(harmony, 0, 0, 0)
  await spot(harmony, 0, 0, 100)
  await spot(harmony, 359.9999999999999, 50, 50)
}

console.log(JSON.stringify({ colors, generated }))
