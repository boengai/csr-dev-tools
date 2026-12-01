// The differential corpus: React's `resampleRgba` (src/utils/resample.ts) run in Node on
// small random RGBA images, and the bytes it gave, which tests/corpus.rs compares
// byte for byte. Regenerate with Node (it runs TypeScript as it is):
//   node crates/logic/resample/tests/data/corpus.mjs > crates/logic/resample/tests/data/corpus.json
// An image is not stored: it is made from its `seed`, `mode` and size by `image()`
// below and by its twin in tests/corpus.rs, which must stay the same.
import { prepareRgba, resamplePrepared, resampleRgba } from '../../../../../src/utils/resample.ts'

/** mulberry32, over u32. */
const generator = (seed) => {
  let state = seed >>> 0
  return () => {
    state = (state + 0x6d2b79f5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return (t ^ (t >>> 14)) >>> 0
  }
}

const alphaOf = (mode, next) => {
  if (mode === 'opaque') return 255
  const v = next() >>> 24
  if (mode === 'alpha') return v
  if (mode === 'sparse') return v < 64 ? 0 : v < 96 ? v : 255
  return 250 + (v % 6) // nearOpaque: 250..255
}

const image = (seed, mode, width, height) => {
  const next = generator(seed)
  const data = new Uint8ClampedArray(width * height * 4)
  for (let i = 0; i < data.length; i += 4) {
    data[i] = next() >>> 24
    data[i + 1] = next() >>> 24
    data[i + 2] = next() >>> 24
    data[i + 3] = alphaOf(mode, next)
  }
  return { data, height, width }
}

const hex = (data) => Array.from(data, (b) => b.toString(16).padStart(2, '0')).join('')
const MODES = ['opaque', 'alpha', 'sparse', 'nearOpaque']
const GAPS = [undefined, undefined, 1, 1.5, 2, 3, 3, 5]

const run = (source, box, width, height, reducingGap) => {
  try {
    return { ok: hex(resampleRgba(source, box, width, height, { reducingGap }).data) }
  } catch (error) {
    return { error: /^Invalid resample size/.test(error.message) ? 'size' : /gap/.test(error.message) ? 'gap' : 'box' }
  }
}

const pick = (next, n) => next() % n
const between = (next, lo, hi) => lo + pick(next, hi - lo + 1)
// A fraction of 1/4 plus float noise, as a centred crop gives.
const fraction = (next) => pick(next, 4) / 4 + (pick(next, 3) === 0 ? pick(next, 50) * 1e-9 : 0)

const master = generator(20261201)
const cases = []
const add = (seed, mode, width, height, box, target, reducingGap) => {
  const source = image(seed, mode, width, height)
  cases.push({ box, expected: run(source, box, target.width, target.height, reducingGap), mode, reducingGap, seed, source: { height, width }, target })
}

for (let n = 0; n < 150; n++) {
  const seed = master()
  const mode = MODES[pick(master, MODES.length)]
  const big = n % 3 === 0
  const width = big ? between(master, 60, 220) : between(master, 1, 40)
  const height = big ? between(master, 60, 160) : between(master, 1, 40)
  const target = {
    height: big ? between(master, 1, 14) : between(master, 1, 28),
    width: big ? between(master, 1, 14) : between(master, 1, 28),
  }
  let box = { height, width, x: 0, y: 0 }
  if (pick(master, 2) === 0) {
    const x = Math.min(pick(master, width) + fraction(master), width - 1)
    const y = Math.min(pick(master, height) + fraction(master), height - 1)
    box = { height: Math.max(0.5, height - y - pick(master, 3) * fraction(master)), width: Math.max(0.5, width - x - pick(master, 3) * fraction(master)), x, y }
    // Keep the far edge inside, or one float away from it.
    box.width = Math.min(box.width, width - x)
    box.height = Math.min(box.height, height - y)
  }
  add(seed, mode, width, height, box, target, GAPS[pick(master, GAPS.length)])
}

// Edges: the identity, a box a float past the edge, a box of no size at the edge, and refusals.
const edge = (mode, width, height, box, target, gap) => add(master(), mode, width, height, box, target, gap)
edge('alpha', 9, 7, { height: 7, width: 9, x: 0, y: 0 }, { height: 7, width: 9 }, undefined)
edge('alpha', 9, 7, { height: 7, width: 9, x: 0, y: 0 }, { height: 7, width: 9 }, 3)
edge('opaque', 20, 20, { height: 20, width: 20 + 5e-7, x: 0, y: 0 }, { height: 6, width: 6 }, undefined)
edge('opaque', 20, 20, { height: 20, width: 20 + 5e-7, x: 0, y: 0 }, { height: 4, width: 4 }, 2)
edge('opaque', 20, 20, { height: 1e-7, width: 1e-7, x: 20, y: 20 }, { height: 3, width: 3 }, undefined)
edge('opaque', 60, 60, { height: 1e-7, width: 1e-7, x: 60, y: 60 }, { height: 3, width: 3 }, 2)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: 0 }, { height: 0, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: 0 }, { height: 5, width: 0 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: 0 }, { height: 5, width: 5 }, 0.5)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: 0 }, { height: 5, width: 5 }, 0)
edge('alpha', 30, 30, { height: 30, width: 30, x: -1, y: 0 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: -1 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 31, x: 0, y: 0 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 31, width: 30, x: 0, y: 0 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 0, width: 30, x: 0, y: 0 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 0, x: 0, y: 0 }, { height: 5, width: 5 }, undefined)
edge('alpha', 30, 30, { height: 30, width: 30, x: 0, y: 0 }, { height: 5, width: 5 }, 1)

// One axis kept whole, and a crop at 1:1 scale, on each axis: a pass is skipped only when it is the identity.
const whole = (width, height) => ({ height, width, x: 0, y: 0 })
for (const mode of ['opaque', 'alpha']) {
  for (const gap of [undefined, 3]) {
    edge(mode, 20, 14, whole(20, 14), { height: 5, width: 20 }, gap)
    edge(mode, 14, 20, whole(14, 20), { height: 20, width: 5 }, gap)
    edge(mode, 20, 14, { height: 14, width: 10, x: 0, y: 0 }, { height: 14, width: 10 }, gap)
    edge(mode, 14, 20, { height: 10, width: 14, x: 0, y: 0 }, { height: 10, width: 14 }, gap)
    edge(mode, 12, 9, { height: 9, width: 11, x: 1, y: 0 }, { height: 9, width: 12 }, gap)
    edge(mode, 9, 12, { height: 11, width: 9, x: 0, y: 1 }, { height: 12, width: 9 }, gap)
    edge(mode, 12, 9, { height: 9, width: 11, x: 0, y: 0 }, { height: 9, width: 12 }, gap)
    edge(mode, 9, 12, { height: 11, width: 9, x: 0, y: 0 }, { height: 12, width: 9 }, gap)
  }
}
// The vertical pass keeps its rows but the box moves, while the horizontal pass enlarges: pass order.
for (const mode of ['opaque', 'alpha', 'sparse']) {
  edge(mode, 8, 10, { height: 9, width: 8, x: 0, y: 0.5 }, { height: 10, width: 16 }, undefined)
  edge(mode, 12, 6, { height: 5.5, width: 12, x: 0, y: 0.25 }, { height: 6, width: 20 }, undefined)
  edge(mode, 9, 9, { height: 8.5, width: 9, x: 0, y: 0.5 }, { height: 9, width: 17 }, undefined)
  edge(mode, 30, 30, { height: 28.75, width: 30, x: 0, y: 1.25 }, { height: 30, width: 37 }, undefined)
}
// A box that ends well inside the source, so the reduction's safe box stops short of the edge.
for (const mode of ['opaque', 'alpha']) {
  edge(mode, 160, 120, { height: 45, width: 60, x: 10.5, y: 7.25 }, { height: 7, width: 9 }, 2)
  edge(mode, 200, 150, whole(90, 70), { height: 8, width: 11 }, 3)
  edge(mode, 200, 150, { height: 150, width: 90, x: 0, y: 0 }, { height: 20, width: 11 }, 3)
  edge(mode, 200, 150, { height: 70, width: 200, x: 0, y: 0 }, { height: 8, width: 25 }, 3)
  edge(mode, 203, 157, { height: 61.5, width: 77.25, x: 3.5, y: 2 }, { height: 9, width: 6 }, 2)
  edge(mode, 99, 150, { height: 70, width: 40, x: 20, y: 30 }, { height: 8, width: 5 }, 3)
}

// One prepared source, many sizes, one shared reduce cache: the icon generators' path.
const shared = []
for (let n = 0; n < 6; n++) {
  const seed = master()
  const mode = MODES[n % MODES.length]
  const width = between(master, 90, 180)
  const height = between(master, 90, 150)
  const prepared = prepareRgba(image(seed, mode, width, height))
  const reduceCache = new Map()
  const runs = []
  for (const [w, h, gap] of [[16, 9, 2], [16, 9, 2], [32, 20, 2], [12, 12, 3], [12, 12, 3], [5, 3, 3], [40, 30, 2], [7, 9, undefined]]) {
    const box = { height, width, x: 0, y: 0 }
    runs.push({ box, expected: hex(resamplePrepared(prepared, box, w, h, { reduceCache, reducingGap: gap }).data), reducingGap: gap, target: { height: h, width: w } })
  }
  shared.push({ mode, runs, seed, source: { height, width } })
}

process.stdout.write(`${JSON.stringify({ cases, shared })}\n`)
