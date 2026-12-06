// The answers of `main`'s Image Converter that logic-image-convert is held to
// (tests/javascript.rs): `parseFileName` (utils/file.ts), the quality options of
// `ImageQualitySelectInput.tsx`, and the test `processImage` (utils/image.ts)
// makes of whether a file needs the encoder. Each is written below exactly as it
// is on `main`, with its TypeScript types removed. Regenerate the corpus with Node:
//   node crates/logic/image-convert/tests/javascript/corpus.mjs > crates/logic/image-convert/tests/javascript/corpus.json

const FILE_EXTENSIONS = {
  'image/avif': 'avif',
  'image/bmp': 'bmp',
  'image/gif': 'gif',
  'image/jpeg': 'jpg',
  'image/png': 'png',
  'image/webp': 'webp',
}

const parseFileName = (source, format, now) => {
  const parts = source.split('.')
  const cleaned = parts
    .slice(0, -1) // remove the last part
    .join('_') // join the parts with a dot
    .replace(/[^a-zA-Z0-9-_]/g, '_') // replace all non-alphanumeric, - or _ characters with an underscore

  return `csr-dev-tools_${cleaned}_${now}.${format ? FILE_EXTENSIONS[format] : parts[parts.length - 1]}`
}

// `ImageQualitySelectInput`'s options.
const qualityOptions = Array.from({ length: 20 }, (_, i) => ({
  label: `${(i + 1) * 5}% Qual.`,
  value: (((i + 1) * 5) / 100).toString(),
}))

// `processImage` with no size set, and the quality `convertImageFormat` passes.
const needsEncoding = (fileType, targetFormat, quality) => {
  const needsResize = Boolean(undefined)
  const needsFormatChange = fileType !== targetFormat
  const needsQualityChange =
    (targetFormat === 'image/avif' || targetFormat === 'image/jpeg' || targetFormat === 'image/webp') &&
    typeof quality === 'number'
  return needsResize || needsFormatChange || needsQualityChange
}

const names = [
  'photo.jpg', 'photo.png', 'my photo!@#.png', 'archive.tar.gz', 'a..b.png', 'photo.', '.png', 'photo', '',
  '.', '..', '...', 'a-b_c9.png', 'UPPER.PNG', 'é.png', 'café au lait.jpeg', '日本語.png', '😀.png', 'a😀b.png',
  '👨‍👩‍👧.png', '\u{10FFFF}.png', 'tab\there.png', 'new\nline.png', 'dir/sub/file.png', 'back\\slash.png',
  'sp ace.tar.gz.bak', 'x'.repeat(300) + '.png', '.hidden', '.hidden.png', 'a.b.c.d.e.f', '-.-', '_._',
]
const times = [0, 1, 1800000000000, 9007199254740991]
const formats = Object.keys(FILE_EXTENSIONS)
const nameRows = []
for (const name of names) {
  for (const format of formats) {
    const now = times[(name.length + format.length) % times.length]
    nameRows.push({ name, mime: format, extension: FILE_EXTENSIONS[format], now, result: parseFileName(name, format, now) })
  }
}

const encodingRows = []
const types = ['', 'image/png', 'image/jpeg', 'image/webp', 'image/avif', 'image/gif', 'image/bmp', 'image/svg+xml', 'image/tiff']
for (const source of types) {
  for (const target of formats) {
    for (const option of qualityOptions) {
      encodingRows.push({ source, target, quality: Number(option.value), encode: needsEncoding(source, target, Number(option.value)) })
    }
  }
}

console.log(
  JSON.stringify(
    {
      names: nameRows,
      options: qualityOptions.map((o) => ({ ...o, number: Number(o.value) })),
      encoding: encodingRows,
    },
    null,
    1,
  ),
)
