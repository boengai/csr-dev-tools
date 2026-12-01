// The archives jszip writes for the file lists that logic-zip is held to
// (tests/jszip.rs, ADR-0033 §1). Regenerate the corpus with Node, from the
// repository root, which is where `jszip` is installed:
//   node crates/logic/zip/tests/jszip/corpus.mjs > crates/logic/zip/tests/jszip/corpus.json
// Each case is built the way `buildZipBlob` (`src/utils/zip.ts`) builds one: a
// `new JSZip()`, one `zip.file(path, content)` per entry in order, then
// `generateAsync` with its defaults. jszip stamps each entry with `new Date()`,
// so the clock is pinned to the case's `millis`, which the Rust test hands to
// `ZipTime::from_unix_millis`.
import { createRequire } from 'node:module'

const JSZip = createRequire(`${process.cwd()}/`)('jszip')

const text = (value) => new TextEncoder().encode(value)
const everyByte = Uint8Array.from({ length: 256 }, (_, i) => i)
const repeated = Uint8Array.from({ length: 4096 }, (_, i) => i % 7)

// The instants are the DOS time's corners: both ends of its range, a leap
// day, a century year that is not a leap year, an odd second, and midnight.
const NOON = Date.UTC(2026, 11, 2, 12, 34, 56)

export const CASES = [
  { name: 'no files', millis: NOON, entries: [] },
  { name: 'one file', millis: NOON, entries: [['a.txt', text('hi')]] },
  { name: 'an empty file', millis: NOON, entries: [['empty.bin', new Uint8Array()]] },
  {
    name: 'the favicon bundle: files, then a folder',
    millis: NOON,
    entries: [
      ['manifest.json', text('{"name":"test"}')],
      ['icons/icon-192.png', Uint8Array.of(0x89, 0x50, 0x4e, 0x47)],
      ['icons/icon-512.png', Uint8Array.of(0x89, 0x50, 0x4e, 0x47, 1)],
    ],
  },
  {
    name: 'the splash bundle: folders that nest and come back',
    millis: NOON,
    entries: [
      ['ios-splash/a.png', text('a')],
      ['icons/maskable/m.png', text('m')],
      ['icons/i.png', text('i')],
      ['ios-splash/deep/er/b.png', text('b')],
      ['apple-splash-meta.html', text('<meta>')],
      ['icons/maskable/n.png', text('n')],
    ],
  },
  { name: 'a file named like a folder', millis: NOON, entries: [['icons', text('f')], ['icons/a.png', text('a')]] },
  { name: 'every byte value', millis: NOON, entries: [['bytes.bin', everyByte]] },
  { name: 'bytes that a deflate would shrink', millis: NOON, entries: [['big.bin', repeated]] },
  {
    name: 'names that are not ASCII',
    millis: NOON,
    entries: [['naïve/日本語.txt', text('é')], ['emoji 🎉.png', text('x')]],
  },
  { name: 'names with spaces and dots', millis: NOON, entries: [['my photo.final.png', text('p')], ['.hidden', text('h')]] },
  { name: 'the first moment of 1980', millis: Date.UTC(1980, 0, 1, 0, 0, 0), entries: [['a.txt', text('a')]] },
  { name: 'the last second a DOS time holds, in 2107', millis: Date.UTC(2107, 11, 31, 23, 59, 58), entries: [['a.txt', text('a')]] },
  { name: 'an odd second', millis: Date.UTC(2026, 11, 2, 12, 34, 57), entries: [['a.txt', text('a')]] },
  { name: 'the last second of a day', millis: Date.UTC(2026, 5, 30, 23, 59, 59, 999), entries: [['a.txt', text('a')]] },
  { name: 'a leap day', millis: Date.UTC(2024, 1, 29, 8, 0, 0), entries: [['a.txt', text('a')]] },
  { name: 'a century that is not a leap year', millis: Date.UTC(2100, 2, 1, 0, 0, 0), entries: [['a.txt', text('a')]] },
  { name: 'a leap century', millis: Date.UTC(2000, 1, 29, 23, 0, 0), entries: [['a.txt', text('a')]] },
  { name: 'the day after a leap day', millis: Date.UTC(2024, 2, 1, 0, 0, 0), entries: [['a.txt', text('a')]] },
  { name: 'new year', millis: Date.UTC(2027, 0, 1, 0, 0, 0), entries: [['a.txt', text('a')]] },
]

const hex = (bytes) => Buffer.from(bytes).toString('hex')

const archive = async ({ millis, entries }) => {
  const RealDate = Date
  globalThis.Date = class extends RealDate {
    constructor(...args) {
      super(...(args.length > 0 ? args : [millis]))
    }

    static now() {
      return millis
    }
  }
  try {
    const zip = new JSZip()
    for (const [path, content] of entries) zip.file(path, content)
    return await zip.generateAsync({ type: 'uint8array' })
  } finally {
    globalThis.Date = RealDate
  }
}

const cases = []
for (const c of CASES) {
  cases.push({
    archive: hex(await archive(c)),
    entries: c.entries.map(([path, content]) => ({ bytes: hex(content), path })),
    millis: c.millis,
    name: c.name,
  })
}

// One case per line, so a regenerated corpus diffs line by line.
process.stdout.write(`{\n "cases": [\n${cases.map((c) => `  ${JSON.stringify(c)}`).join(',\n')}\n ]\n}\n`)
