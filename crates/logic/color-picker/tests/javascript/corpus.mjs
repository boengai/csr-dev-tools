// The answers of `main`'s `pixelToColor` and `readCanvasColorAt`
// (src/utils/color-picker.ts) that logic-color-picker is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/color-picker/tests/javascript/corpus.mjs > crates/logic/color-picker/tests/javascript/corpus.json
import { pixelToColor, readCanvasColorAt } from '../../../../../src/utils/color-picker.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

// Colours: the corners, every channel at its steps, the greys, and random ones.
const rgbs = []
const edges = [0, 1, 2, 127, 128, 254, 255]
for (const r of edges) for (const g of edges) for (const b of edges) rgbs.push([r, g, b])
for (let v = 0; v < 256; v += 1) rgbs.push([v, v, v])
for (let v = 0; v < 256; v += 1) rgbs.push([255, v, 0], [v, 0, 255], [0, 255, v], [255, 0, v])
for (let i = 0; i < 2000; i += 1) rgbs.push([next(256), next(256), next(256)])
const seen = new Set()
const colors = rgbs
  .filter((rgb) => !seen.has(rgb.join()) && seen.add(rgb.join()))
  .map(([r, g, b]) => ({ b, g, r, ...pixelToColor(r, g, b) }))

// Pixels: a canvas of this size holds a colour at each of its pixels that is a
// fixed function of the pixel, and a click at a viewport point reads one.
const colorAt = (x, y) => [(x * 7 + y * 13) & 255, (x * 31 + y * 3) & 255, (x * 5 + y * 11 + 17) & 255]
const read = (width, height, rect, clientX, clientY) => {
  let read = null
  const canvas = {
    getBoundingClientRect: () => rect,
    getContext: () => ({
      getImageData: (x, y, w, h) => {
        if (w !== 1 || h !== 1) throw new Error('a 1x1 read')
        read = [x, y]
        return { data: [...colorAt(x, y), 255] }
      },
    }),
    height,
    width,
  }
  const color = readCanvasColorAt(canvas, clientX, clientY)
  return { color, read }
}

const canvases = [
  [200, 100, { height: 50, left: 10, top: 20, width: 100 }],
  [40, 20, { height: 40, left: 0, top: 0, width: 80 }],
  [1, 1, { height: 300, left: 5.5, top: 7.25, width: 300 }],
  [1000, 600, { height: 333.3, left: 123.456, top: 78.9, width: 555.5 }],
  [640, 480, { height: 480, left: 0, top: 0, width: 640 }],
  [3, 7, { height: 21, left: 100, top: 100, width: 9 }],
  [4000, 3000, { height: 250.5, left: 17.25, top: 31.75, width: 333.75 }],
]
const points = []
for (const [width, height, rect] of canvases) {
  const spots = [
    [rect.left, rect.top],
    [rect.left + rect.width, rect.top + rect.height],
    [rect.left + rect.width / 2, rect.top + rect.height / 2],
    [rect.left - 50, rect.top - 50],
    [rect.left + rect.width + 1000, rect.top + rect.height + 1000],
    [rect.left + rect.width - 0.001, rect.top + rect.height - 0.001],
    [1e9, -1e9],
  ]
  for (let i = 0; i < 40; i += 1) spots.push([rect.left + (next(1200) - 100) * rect.width / 1000, rect.top + (next(1200) - 100) * rect.height / 1000])
  // Every pixel boundary along a row of a small canvas, where `floor` decides.
  if (width <= 40) for (let x = 0; x <= width; x += 1) spots.push([rect.left + (x * rect.width) / width, rect.top + 0.25])
  for (const [clientX, clientY] of spots) {
    const { color, read: pixel } = read(width, height, rect, clientX, clientY)
    const [r, g, b] = colorAt(...pixel)
    points.push({ client: [clientX, clientY], color: { b, g, r, ...color }, image: [width, height], pixel, rect: [rect.left, rect.top, rect.width, rect.height] })
  }
}

// One case to a line, so that a change to the corpus reads as a diff.
const lines = (cases) => cases.map((one) => `  ${JSON.stringify(one)}`).join(',\n')
console.log(`{\n "colors": [\n${lines(colors)}\n ],\n "points": [\n${lines(points)}\n ]\n}`)
