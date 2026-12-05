// The answers of `main`'s Image Cropper that logic-image-crop is held to
// (tests/javascript.rs): `utils/crop.ts` (`getDefaultCrop`,
// `scaleCropToNatural`, `clampCropRegion`) and the download name and output
// type of `ImageCropper.tsx`. Each function is copied from `main` below, with
// its TypeScript types removed. Regenerate the corpus with Node:
//   node crates/logic/image-crop/tests/javascript/corpus.mjs > crates/logic/image-crop/tests/javascript/corpus.json

// Seeded, so the corpus is the same on every run.
let seed = 20261205
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

const scaleCropToNatural = (crop, displayWidth, displayHeight, naturalWidth, naturalHeight) => {
  if (displayWidth === 0 || displayHeight === 0) return { height: 0, width: 0, x: 0, y: 0 }
  const scaleX = naturalWidth / displayWidth
  const scaleY = naturalHeight / displayHeight
  return {
    height: Math.round(crop.height * scaleY),
    width: Math.round(crop.width * scaleX),
    x: Math.round(crop.x * scaleX),
    y: Math.round(crop.y * scaleY),
  }
}

const clampCropRegion = (crop, maxWidth, maxHeight) => {
  const x = Math.max(0, Math.min(crop.x, maxWidth - 1))
  const y = Math.max(0, Math.min(crop.y, maxHeight - 1))
  const width = Math.max(1, Math.min(crop.width, maxWidth - x))
  const height = Math.max(1, Math.min(crop.height, maxHeight - y))
  return { height, width, x, y }
}

const getDefaultCrop = (imageWidth, imageHeight, aspectRatio) => {
  const cropWidth = Math.round(imageWidth * 0.8)
  const cropHeight = aspectRatio ? Math.round(cropWidth / aspectRatio) : Math.round(imageHeight * 0.8)
  const clampedHeight = Math.min(cropHeight, imageHeight)
  const clampedWidth = aspectRatio ? Math.round(clampedHeight * aspectRatio) : cropWidth
  return {
    height: clampedHeight,
    width: Math.min(clampedWidth, imageWidth),
    x: Math.round((imageWidth - Math.min(clampedWidth, imageWidth)) / 2),
    y: Math.round((imageHeight - clampedHeight) / 2),
  }
}

// `getDownloadFilename` and `file.type || 'image/png'`.
const downloadName = (sourceName) => {
  const base = sourceName.replace(/\.[^.]+$/, '')
  const ext = sourceName.split('.').pop() || 'png'
  return `cropped-${base}.${ext}`
}
const outputType = (type) => type || 'image/png'

const ratios = [null, 16 / 9, 4 / 3, 1, 3 / 2]
const defaults = []
const sizes = [0, 1, 2, 3, 5, 7, 10, 99, 100, 101, 333, 640, 1000, 1023, 1920, 4096, 8191]
for (const width of sizes) {
  for (const height of sizes) {
    for (const ratio of ratios) defaults.push({ width, height, ratio, crop: getDefaultCrop(width, height, ratio ?? undefined) })
  }
}
for (let i = 0; i < 800; i += 1) {
  const width = next(3000)
  const height = next(3000)
  const ratio = ratios[next(5)]
  defaults.push({ width, height, ratio, crop: getDefaultCrop(width, height, ratio ?? undefined) })
}

// The crop is a float while a pointer drags it (react-image-crop gives pixels with fractions).
const scales = []
for (let i = 0; i < 1500; i += 1) {
  const displayWidth = next(5) === 0 ? next(3) : 1 + next(1200)
  const displayHeight = next(5) === 0 ? next(3) : 1 + next(900)
  const naturalWidth = 1 + next(6000)
  const naturalHeight = 1 + next(6000)
  const fraction = () => (next(2) === 0 ? next(1000) : next(100000) / 100)
  const crop = { x: fraction() / 10, y: fraction() / 10, width: fraction() / 10, height: fraction() / 10 }
  const scaled = scaleCropToNatural(crop, displayWidth, displayHeight, naturalWidth, naturalHeight)
  scales.push({
    crop,
    display: [displayWidth, displayHeight],
    natural: [naturalWidth, naturalHeight],
    scaled,
    clamped: clampCropRegion(scaled, naturalWidth, naturalHeight),
  })
}
// Halves of a pixel, which `Math.round` takes up.
for (const [x, scale] of [[0.5, 2], [1.5, 2], [2.5, 2], [1, 0.5], [3, 0.5], [0.25, 2]]) {
  const crop = { x, y: x, width: x, height: x }
  const scaled = scaleCropToNatural(crop, 100, 100, 100 * scale, 100 * scale)
  scales.push({ crop, display: [100, 100], natural: [100 * scale, 100 * scale], scaled, clamped: clampCropRegion(scaled, 100 * scale, 100 * scale) })
}

const clamps = []
for (let i = 0; i < 1500; i += 1) {
  const region = { x: next(400) - 100, y: next(400) - 100, width: next(400) - 100, height: next(400) - 100 }
  const maxWidth = 1 + next(300)
  const maxHeight = 1 + next(300)
  clamps.push({ region, max: [maxWidth, maxHeight], clamped: clampCropRegion(region, maxWidth, maxHeight) })
}

const names = [
  'photo.png', 'photo.PNG', 'my.photo.jpeg', 'photo', 'photo.', '.png', '', '.', '..', 'a..b', 'a.b.', '.hidden',
  'archive.tar.gz', 'name with spaces.webp', 'ünï.jpg', 'a\nb.png', 'x.y z', 'noext.', '.a.b', 'trailing.dots...', 'UPPER.JPG',
  '日本語.png', 'dot.at.end.', 'a.b.c.d.e',
]
const files = names.map((name) => ({ name, download: downloadName(name) }))
const types = ['', 'image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/svg+xml', 'image/bmp']
const outputs = types.map((type) => ({ type, output: outputType(type) }))

process.stdout.write(JSON.stringify({ defaults, scales, clamps, files, outputs }) + '\n')
