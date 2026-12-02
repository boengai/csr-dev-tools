// The answers of `main`'s `formatFileSize` (src/utils/file.ts) that
// logic-image-base64 is held to (tests/javascript.rs). `formatBase64Size` has
// the same thresholds and units. Regenerate the corpus with Node:
//   node crates/logic/image-base64/tests/javascript/corpus.mjs > crates/logic/image-base64/tests/javascript/corpus.json
import { formatFileSize } from '../../../../../src/utils/file.ts'

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}

const KB = 1024
const MB = 1024 * 1024
const sizes = [0, 1, 511, 512, 1023, KB - 1, KB, KB + 1, MB - 1, MB, MB + 1, 2 ** 31, 2 ** 40, Number.MAX_SAFE_INTEGER]
// Every eighth of a unit, where `toFixed` meets exact ties.
for (const unit of [KB, MB]) {
  for (const whole of [1, 2, 9, 10, 99, 100, 1000, 1023]) {
    for (let eighth = 0; eighth < 8; eighth += 1) sizes.push(whole * unit + (eighth * unit) / 8)
  }
}
for (let i = 0; i < 400; i += 1) sizes.push(next(4 * MB))
for (let i = 0; i < 100; i += 1) sizes.push(next(2 ** 40))

const cases = [...new Set(sizes)].sort((a, b) => a - b).map((bytes) => ({ bytes, text: formatFileSize(bytes) }))
console.log(JSON.stringify({ cases }, null, 1))
