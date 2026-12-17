// The answers of `main`'s Image Compressor (src/components/feature/image/
// ImageCompressor.tsx) that logic-image-compress is held to
// (tests/javascript.rs): the saving it says, the name it gives the download,
// and the number `Number(val)` makes of the control's text. The component
// holds those three in its JSX, so each is written below exactly as it is
// there, beside the line it is from. Regenerate the corpus with Node:
//   node crates/logic/image-compress/tests/javascript/corpus.mjs > crates/logic/image-compress/tests/javascript/corpus.json

// Seeded, so the corpus is the same on every run.
let seed = 20261205
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

// `CompressResult`: `const ratio = result ? Math.round((1 - result.size / source.size) * 100) : null`, shown
// as "{ratio}% smaller" when `ratio != null && ratio > 0`, "No reduction" otherwise.
const saving = (source, result) => {
  const ratio = Math.round((1 - result / source) * 100)
  return ratio != null && ratio > 0 ? ratio : null
}

// `getDownloadFilename`: the extension from the result's type, the stem from the source's name.
const downloadName = (sourceName, type) => {
  const ext = type === 'image/webp' ? 'webp' : 'jpg'
  return `compressed-${sourceName.replace(/\.[^.]+$/, '')}.${ext}`
}

// `onChange={(val) => setControls({ quality: Number(val) })}`, shown as `Quality (${controls.quality})`.
const quality = (text) => ({ text, number: Number.isNaN(Number(text)) ? null : Number(text), label: String(Number(text)) })

const sizes = [0, 1, 2, 99, 100, 199, 200, 201, 1000, 1024, 5000, 2 ** 31, 2 ** 40]
const savings = []
for (const source of sizes) {
  for (const result of [0, 1, 99, 100, 199, 200, 995, 996, 999, 1000, 1001, 1500, 2 ** 31, 2 ** 40]) {
    savings.push({ source, result, saving: saving(source, result) })
  }
}
// Every tie of a percent: `result` of `source` = 200 with a half-percent saving, and its neighbours.
for (let result = 150; result <= 200; result += 1) savings.push({ source: 200, result, saving: saving(200, result) })
for (let i = 0; i < 400; i += 1) {
  const source = 1 + next(4 * 1024 * 1024)
  const result = next(source * 2)
  savings.push({ source, result, saving: saving(source, result) })
}

const names = []
const stems = ['photo', 'a.b.c', 'archive.tar', 'café', '写真', ' spaced name ', 'x', '']
const endings = ['.jpg', '.JPG', '.jpeg', '.webp', '.', '', '.a.', '..', '.x y']
for (const stem of stems) {
  for (const ending of endings) {
    for (const type of ['image/jpeg', 'image/webp', 'image/png', '']) {
      names.push({ name: stem + ending, type, download: downloadName(stem + ending, type) })
    }
  }
}
names.push({ name: '.jpg', type: 'image/jpeg', download: downloadName('.jpg', 'image/jpeg') })
names.push({ name: 'a\n.jpg', type: 'image/jpeg', download: downloadName('a\n.jpg', 'image/jpeg') })
names.push({ name: 'a.j\npg', type: 'image/webp', download: downloadName('a.j\npg', 'image/webp') })

// The number box passes only a whole number's text, an empty box or a lone minus.
const texts = ['0', '1', '80', '100', '101', '250', '-1', '-5', '', '-', '007', '12345']
const qualities = texts.map(quality)
for (let i = 0; i < 100; i += 1) qualities.push(quality(String(next(400) - 100)))

console.log(JSON.stringify({ savings, names, qualities }, null, 1))
