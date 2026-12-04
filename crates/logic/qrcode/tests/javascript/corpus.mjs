// The answers of `main`'s QR Code Generator that logic-qrcode is held to
// (tests/javascript.rs). `main` runs no QR code of its own here: `QrCodeGenerator.tsx` calls
// `generateQrCodeDataUrl` and `generateQrCodeSvgString` (src/wasm/qrcode.ts), which call the
// `qrcode` wasm package's `generate_qr_png_data_url` and `generate_qr_svg_string` with
// `(text, size, foreground, background, errorCorrection)`. So this loads that package as
// `wasm-pack build wasm/crates/qrcode --target nodejs` makes it from `main`, and asks it the same
// for every text under the four error-correction levels, sizes and colours. The script lives here,
// not on `main`, so the package is built from a checkout of `main` (its own implementation is what
// the corpus records) and the script is run from this one:
//   (in a checkout of `main`) wasm-pack build wasm/crates/qrcode --target nodejs --out-dir /tmp/pkg-qrcode
//   node crates/logic/qrcode/tests/javascript/corpus.mjs /tmp/pkg-qrcode \
//     > crates/logic/qrcode/tests/javascript/corpus.json
// Each case keeps what `main` answered as the SHA-256 of the SVG, and of the PNG's header and
// inflated pixels (the compressed bytes depend on the zlib backend), or the message it threw.
// `data` is a text, or `{ "payload": n }` for the printable text of n bytes that the Rust test
// writes the same way.
import { createHash } from 'node:crypto'
import { createRequire } from 'node:module'
import { resolve } from 'node:path'
import { inflateSync } from 'node:zlib'

const require = createRequire(import.meta.url)
const wasm = require(resolve(process.argv[2], 'qrcode.js'))

const sha256 = (input) => createHash('sha256').update(input).digest('hex')

// A small deterministic generator, so the corpus is the same on every run.
const mulberry32 = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const rand = mulberry32(107)
const below = (n) => Math.floor(rand() * n)
const pick = (list) => list[below(list.length)]

// Byte-mode capacities of versions 1 to 40 at L, M, Q and H (ISO/IEC 18004 table 7).
const CAPACITY = [
  [17, 14, 11, 7], [32, 26, 20, 14], [53, 42, 32, 24], [78, 62, 46, 34], [106, 84, 60, 44], [134, 106, 74, 58],
  [154, 122, 86, 64], [192, 152, 108, 84], [230, 180, 130, 98], [271, 213, 151, 119], [321, 251, 177, 137],
  [367, 287, 203, 155], [425, 331, 241, 177], [458, 362, 258, 194], [520, 412, 292, 220], [586, 450, 322, 250],
  [644, 504, 364, 280], [718, 560, 394, 310], [792, 624, 442, 338], [858, 666, 482, 382], [929, 711, 509, 403],
  [1003, 779, 565, 439], [1091, 857, 611, 461], [1171, 911, 661, 511], [1273, 997, 715, 535], [1367, 1059, 751, 593],
  [1465, 1125, 805, 625], [1528, 1190, 868, 658], [1628, 1264, 908, 698], [1732, 1370, 982, 742], [1840, 1452, 1030, 790],
  [1952, 1538, 1112, 842], [2068, 1628, 1168, 898], [2188, 1722, 1228, 958], [2303, 1809, 1283, 983],
  [2431, 1911, 1351, 1051], [2563, 1989, 1423, 1093], [2699, 2099, 1499, 1139], [2809, 2213, 1579, 1219],
  [2953, 2331, 1663, 1273],
]
const LEVELS = ['L', 'M', 'Q', 'H']

// The slider holds 128 to 512; the rest is what its number box takes. (A debug run draws every pixel,
// so only one size is above 512.)
const SIZES = [0, 1, 4, 57, 58, 100, 128, 200, 256, 300, 400, 512]
const COLOURS = [
  ['#000000', '#ffffff'], ['#ff8800', '#00ff88'], ['#FF8800', '#00FF88'], ['#123456', '#fedcba'],
  ['#ffffff', '#000000'], ['#ff0000', '#ff0000'], ['#0a0b0c', '#f0f1f2'],
]

// The cases of `src/utils/qr-code.spec.ts`, of the journey (`e2e/image-tools.spec.ts`), and of
// what a person types: URLs, words, Wi-Fi codes, numbers, characters the SVG and the PNG must
// carry as bytes, and text that is blank.
const TEXTS = [
  'hello', 'Hello', 'https://example.com', 'https://example.com/path?query=1&other=2#hash', 'a', 'ab', '0', '12345',
  'WIFI:T:WPA;S:my network;P:pass;;', 'mailto:someone@example.com?subject=Hi', 'tel:+15551234567',
  'BEGIN:VCARD\nVERSION:3.0\nFN:Name\nEND:VCARD', ' ', '   ', '\n', '\t', 'two words', ' padded ', 'line one\nline two\r\nthree',
  '"><script>alert(1)</script>', "'\"&<>", '<svg onload=alert(1)>', 'a"b', '\\', '/', '%', '%00', '\u0000', '\u0001\u007f',
  'é', 'café', 'ñandú', 'Ünïcödé', '日本語', '日本語のテキスト', '한국어', 'Привет, мир', 'مرحبا', 'עברית', 'हिन्दी',
  '🎉', '🎉🎉🎉', '👨‍👩‍👧‍👦', 'a🎉b', ' ', ' ', '﻿', '�', 'é', '\u{10ffff}',
  'x'.repeat(100), 'ab'.repeat(100), '0123456789'.repeat(40),
]
const textCases = TEXTS.flatMap((data) => LEVELS.map((ec) => ({ data, ec })))

// Every length from 1 to 40, at each level, then each capacity of five versions and the lengths on
// either side of it, and the lengths just over the largest capacity. (A debug run builds every
// symbol twice, so the larger versions are left to tests/golden.rs.)
const sweepCases = Array.from({ length: 40 }, (_, i) => i + 1).flatMap((length) =>
  LEVELS.map((ec) => ({ data: { payload: length }, ec })),
)
const capacityCases = [0, 2, 5, 9, 13].flatMap((version) =>
  LEVELS.flatMap((ec, level) =>
    [CAPACITY[version][level] - 1, CAPACITY[version][level], CAPACITY[version][level] + 1].map((length) => ({
      data: { payload: length },
      ec,
    })),
  ),
)
const overCases = [1, 2, 3, 4000].flatMap((extra) =>
  LEVELS.map((ec, level) => ({ data: { payload: extra < 4000 ? CAPACITY[39][level] + extra : extra }, ec })),
)
// An error-correction level that is not one, as a saved value could hold.
const badLevelCases = ['', 'l', 'X', 'LM', ' L'].map((ec) => ({ data: 'hello', ec }))
const emptyCases = LEVELS.map((ec) => ({ data: '', ec }))

const payload = (length) => {
  const printable = Array.from({ length: 95 }, (_, i) => String.fromCharCode(32 + i))
  return Array.from({ length }, (_, i) => printable[(i * 7 + Math.floor(i / 95)) % printable.length]).join('')
}

const decodePng = (dataUrl) => {
  const png = Buffer.from(dataUrl.replace('data:image/png;base64,', ''), 'base64')
  const idatLength = png.readUInt32BE(33)
  return sha256(Buffer.concat([png.subarray(16, 29), inflateSync(png.subarray(41, 41 + idatLength))]))
}

const answer = (call) => {
  try {
    return { ok: call() }
  } catch (error) {
    return { error: error.message }
  }
}

const ask = ({ data, ec }) => {
  const text = typeof data === 'string' ? data : payload(data.payload)
  const size = pick(SIZES)
  const [fg, bg] = pick(COLOURS)
  const png = answer(() => decodePng(wasm.generate_qr_png_data_url(text, size, fg, bg, ec)))
  const svg = answer(() => sha256(wasm.generate_qr_svg_string(text, size, fg, bg, ec)))
  return { data, size, fg, bg, ec, png: png.ok ?? null, svg: svg.ok ?? null, error: png.error ?? svg.error ?? null }
}

const cases = [...textCases, ...sweepCases, ...capacityCases, ...overCases, ...badLevelCases, ...emptyCases].map(ask)

// Every size under three colour pairs of one text, so that none of them is only met by chance.
const sizeCases = [...SIZES, 777].flatMap((size) =>
  COLOURS.slice(0, size === 777 ? 1 : 3).map(([fg, bg]) => {
    const text = 'https://example.com'
    const png = answer(() => decodePng(wasm.generate_qr_png_data_url(text, size, fg, bg, 'M')))
    const svg = answer(() => sha256(wasm.generate_qr_svg_string(text, size, fg, bg, 'M')))
    return { data: text, size, fg, bg, ec: 'M', png: png.ok ?? null, svg: svg.ok ?? null, error: png.error ?? svg.error ?? null }
  }),
)

console.log(JSON.stringify({ cases: [...cases, ...sizeCases] }))
