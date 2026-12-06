// The answers of `main`'s Favicon Generator that logic-favicon is held to
// (tests/javascript.rs): `FAVICON_SIZES` and `generateFaviconLinkTags` of
// `utils/favicon.ts`, and the geometry of its `resizeToCanvas`. Each is copied
// from `main` below, with its TypeScript types removed. Regenerate the corpus
// with Node:
//   node crates/logic/favicon/tests/javascript/corpus.mjs > crates/logic/favicon/tests/javascript/corpus.json

const FAVICON_SIZES = [
  { height: 16, name: 'favicon-16x16.png', rel: 'icon', width: 16 },
  { height: 32, name: 'favicon-32x32.png', rel: 'icon', width: 32 },
  { height: 48, name: 'favicon-48x48.png', rel: 'icon', width: 48 },
  { height: 180, name: 'apple-touch-icon.png', rel: 'apple-touch-icon', width: 180 },
  { height: 192, name: 'favicon-192x192.png', rel: 'icon', width: 192 },
  { height: 512, name: 'favicon-512x512.png', rel: 'icon', width: 512 },
]

const generateFaviconLinkTags = (sizes = FAVICON_SIZES) => {
  return sizes
    .map((size) => {
      if (size.rel === 'apple-touch-icon') {
        return `<link rel="apple-touch-icon" sizes="${size.width}x${size.height}" href="/${size.name}">`
      }
      return `<link rel="icon" type="image/png" sizes="${size.width}x${size.height}" href="/${size.name}">`
    })
    .join('\n')
}

// `resizeToCanvas` up to the call to `draw`: the rectangle the image goes to.
// A natural size of 0 is never drawn (`clipToImage` finds nothing to draw).
const letterbox = (img, width, height) => {
  if (img.width === 0 || img.height === 0) return null
  const scale = Math.min(width / img.width, height / img.height)
  const scaledW = img.width * scale
  const scaledH = img.height * scale
  const x = (width - scaledW) / 2
  const y = (height - scaledH) / 2
  return { height: scaledH, width: scaledW, x, y }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261206
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

const naturals = []
const fixed = [0, 1, 2, 3, 7, 16, 17, 31, 32, 33, 48, 100, 179, 180, 181, 333, 512, 513, 1000, 1920, 4096, 8191, 65535]
for (const width of fixed) for (const height of [0, 1, 5, 16, 48, 180, 511, 512, 700, 4096]) naturals.push([width, height])
for (let i = 0; i < 150; i++) naturals.push([1 + next(6000), 1 + next(6000)])

const boxes = []
for (const [width, height] of naturals) {
  for (const size of FAVICON_SIZES) {
    boxes.push({ height, size: `${size.width}x${size.height}`, target: letterbox({ height, width }, size.width, size.height), width })
  }
}

console.log(
  JSON.stringify({
    boxes,
    linkTags: generateFaviconLinkTags(),
    sizes: FAVICON_SIZES,
  }),
)
