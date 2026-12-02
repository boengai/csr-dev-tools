// The answers of `main`'s `src/utils/data-uri.ts` that logic-data-uri is held to
// (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/data-uri/tests/javascript/corpus.mjs > crates/logic/data-uri/tests/javascript/corpus.json
//
// `data-uri.ts` imports `./file-read` with no extension, which Node does not
// resolve, so a hook adds `.ts`. There is no `FileReader` in Node: the stand-in
// writes what `readAsDataURL` writes (`data:<type>;base64,<Base64>`, with
// `application/octet-stream` for a file of no type), and everything else is
// `main`'s own code. `parseDataUrlToBlob` is `fetch` of the URI, which Node
// answers as the browser does.
import { register } from 'node:module'

register(
  'data:text/javascript,' +
    encodeURIComponent(`
export async function resolve(specifier, context, next) {
  try { return await next(specifier, context) } catch (error) {
    if (specifier.startsWith('.') && !specifier.endsWith('.ts')) return next(specifier + '.ts', context)
    throw error
  }
}`),
  import.meta.url,
)

globalThis.FileReader = class {
  readAsDataURL(blob) {
    blob.arrayBuffer().then((buffer) => {
      this.result = `data:${blob.type || 'application/octet-stream'};base64,${Buffer.from(buffer).toString('base64')}`
      this.onload()
    })
  }
}

const { fileToDataUri, isCssCompatibleMimeType, isImageMimeType, isValidDataUri, parseDataUri } = await import(
  '../../../../../src/utils/data-uri.ts'
)
const { parseDataUrlToBlob } = await import('../../../../../src/utils/file.ts')

// `getMimeExtension` of `src/components/feature/data/DataUriGenerator.tsx`, which
// that file does not export: this is its body.
const getMimeExtension = (mimeType) => {
  const sub = mimeType.split('/')[1] ?? 'bin'
  if (sub === 'svg+xml') return 'svg'
  if (sub === 'javascript') return 'js'
  if (sub === 'plain') return 'txt'
  return sub
}

// Seeded, so the corpus is the same on every run.
let seed = 20261202
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]
const hex = (bytes) => Buffer.from(bytes).toString('hex')

// Files: a name, a type and bytes of each kind, and the sizes about 30 KB.
const NAMES = ['test.png', 'a b.txt', 'a&b<c>"d\'.png', 'é🚀.svg', '', '<img src=x onerror=alert(1)>.png', 'large-file.bin', "it's.woff2"]
const TYPES = ['image/png', 'image/svg+xml', 'image/jpeg', 'image/', 'IMAGE/PNG', 'font/woff2', 'font/', 'application/font-woff', 'application/font-woff2', 'application/font-woff3', 'text/plain', 'text/html', 'application/json', 'application/octet-stream', 'application/pdf', 'video/mp4', '', 'text/plain;charset=utf-8', 'x', 'üñí/ç']
const SIZES = [0, 1, 2, 3, 4, 5, 30 * 1024 - 1, 30 * 1024, 30 * 1024 + 1, 31 * 1024]
const files = []
for (let i = 0; i < 160; i += 1) {
  const size = i < SIZES.length ? SIZES[i] : next(40)
  // Past 100 bytes a file is one value repeated, so the corpus holds it once.
  const bytes = Uint8Array.from({ length: size }, () => (size > 100 ? 65 : next(256)))
  files.push({ bytes, name: pick(NAMES), type: pick(TYPES) })
}
const fileCases = []
for (const { bytes, name, type } of files) {
  const file = new File([bytes], name, { type })
  const result = await fileToDataUri(file)
  const repeated = bytes.length > 100 && bytes.every((byte) => byte === bytes[0])
  fileCases.push({
    bytes: repeated ? hex(bytes.subarray(0, 1)) : hex(bytes),
    // `file.type` as the browser holds it: the one the Tool is given.
    fileType: file.type,
    name,
    repeat: repeated ? bytes.length : 1,
    result: {
      cssUrl: result.cssUrl,
      dataUri: result.dataUri,
      encodedSize: result.encodedSize,
      htmlImgTag: result.htmlImgTag,
      isImage: result.isImage,
      isLargeFile: result.isLargeFile,
      mimeType: result.mimeType,
      originalSize: result.originalSize,
    },
  })
}
// Data URIs to read back: what the Tool writes, and every shape of text that is
// near one. Each is read as the Tool reads it: trimmed first.
const PNG = 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=='
const uris = [
  `data:image/png;base64,${PNG}`, 'data:image/png;base64,iVBORw0KGgo=', 'data:font/woff2;base64,d09GMgA=',
  'data:text/plain;base64,SGVsbG8=', 'data:text/plain;base64,YQ==', 'data:text/plain;base64,YWJj',
  'data:text/plain;base64,', 'data:text/plain;base64,=', 'data:text/plain;base64,==', 'data:text/plain;base64,===',
  'data:text/plain;charset=utf-8,Hello', 'data:text/plain;charset=utf-8,Hello%20W%C3%B6rld', 'data:text/plain;x,é🚀',
  'data:text/plain;x,100%', 'data:text/plain;x,%zz%4', 'data:text/plain;x,%', 'data:text/plain;x,%e2%82%ac', 'data:text/plain;x,%ff',
  'data:text/html;base64,PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==', 'data:text/html;x,<script>alert(1)</script>',
  'data:image/svg+xml;utf8,<svg xmlns="http://www.w3.org/2000/svg"/>', 'data:image/svg+xml;base64,PHN2Zy8+',
  'data:a,b;c,d', 'data:a,b;c,d;e', 'data:a;b,c;d', 'data:te,xt/plain;base64,SGVsbG8=', 'data:text/plain;foo=bar;base64,SGVsbG8=',
  'data:text/plain;base64;foo,SGVsbG8=', 'data:text/plain;BASE64,SGVsbG8=', 'data:text/plain; base64,SGVsbG8=', 'data:text/plain;base64 ,SGVsbG8=',
  'data:text/plain;base64,SGVs bG8=', 'data:text/plain;base64,SGVs\tbG8=', 'data:text/plain;base64,SGVs\nbG8=', 'data:text/plain;base64,SGVs\rbG8=',
  'data:text/plain;base64,SGVs bG8=', 'data:text/plain;base64,SGVs bG8=', 'data:text/plain\n;base64\n,SGVsbG8=',
  'data:text/plain;base64,SGVsbG8=#frag', 'data:text/plain;base64,SGVsbG8=?q=1', 'data:text/plain;x,abc#def', 'data:text/plain;x,abc?def#ghi', 'data:text/plain;x,#',
  'data:text/plain;base64,a', 'data:text/plain;base64,ab', 'data:text/plain;base64,abc', 'data:text/plain;base64,abcd=', 'data:text/plain;base64,@@@@',
  'data:text/plain;base64,SGVsbG8', 'data:text/plain;base64,SGVsbG8==', 'data:text/plain;base64,SGVsbG8===', 'data:text/plain;base64,SGVs=bG8=',
  'data:text/plain;base64,SGVsbG8-', 'data:text/plain;base64,é', 'data:text/plain;base64,%53GVsbG8=', 'data:text/plain;base64,SGVsbG8%3D',
  'data:;base64,AAAA', 'data:text/plain;,AAAA', 'data:text/plain;base64', 'data:text/plain,Hello', 'data:image/pngbase64abc', 'data:image/png;base64',
  'data:', 'data:;,', 'data:;;,', 'data:,', 'data:a;b,', 'data:a;b,c', 'not-a-data-uri', 'DATA:text/plain;base64,SGVsbG8=', 'Data:text/plain;base64,SGVsbG8=',
  ' data:text/plain;base64,SGVsbG8=', 'xdata:text/plain;base64,SGVsbG8=', '', ' ', 'hello world', 'data:image/;base64,AA==', 'data:image;base64,AA==',
  'data:Image/PNG;base64,AA==', 'data:text/;base64,AA==', 'data:nothing;base64,AA==', 'data:a/b/c;base64,AA==', 'data:application/json;base64,e30=',
  'data:text/javascript;base64,YQ==', 'data:application/javascript;base64,YQ==',
  'data:text/plain;x,abc #def', 'data:text/plain;x,a b', 'data:text/plain;x,abc %20#', 'data:text/plain;x,abc  ', 'data:text/plain%3Bbase64,SGVsbG8=',
  'data:text/plain;base64,SGVsbG8=%', 'data:text/plain;base64,SGVs%20bG8=', 'data:text/plain;x,a\u0000b', 'data:text/plain;x,a\u007fb',
  'data:text/plain;x,a\\b', 'data:text/plain;x,a|b"c<d>e`f{g}', 'data:text/plain;base64,SGVsbG8=;', 'data:text/plain;base64;,SGVsbG8=', 'data:text/plain;base64,;base64,SGVsbG8=',
  'data:text/plain;base64#,SGVsbG8=', 'data:text/plain;x#a,b', 'data:text/plain;x,a#b,c', 'data:text/plain;base64\u000c,SGVsbG8=', 'data:text/plain;base64\u000b,SGVsbG8=',
  'data:text/plain;base64\u0001,SGVsbG8=', 'data:\u000ctext/plain;base64,SGVsbG8=', 'data: text/plain;base64 ,SGVsbG8=', 'data:text/plain;base64  ,SGVsbG8=',
  'data:text/plain ; base64,SGVsbG8=', 'data:text/plain;base64\u00a0,SGVsbG8=', 'data:text/plain;base64\u2028,SGVsbG8=', 'data:text/plain;x?q,a', 'data:text/plain;x?q#,a',
]
// Around each, the white space a person pastes with it.
const SPACES = ['', ' ', '\n', '\t', ' ', '﻿', '\u0085', ' ', '​', '᠎', '　', '\u000b', '\u000c', '\u0001']
const inputs = []
for (const uri of uris) inputs.push(uri)
for (let i = 0; i < 400; i += 1) inputs.push(pick(SPACES) + pick(uris) + pick(SPACES))
const stripped = [...new Set(inputs)]
const decodeCases = []
for (const input of stripped) {
  const text = input.trim()
  let parsed = null
  try {
    const result = parseDataUri(text)
    parsed = { ...result, extension: getMimeExtension(result.mimeType) }
  } catch {}
  let bytes = null
  try {
    bytes = hex(new Uint8Array(await (await parseDataUrlToBlob(text)).arrayBuffer()))
  } catch {}
  decodeCases.push({ bytes, input, isImage: isImageMimeType(parsed?.mimeType ?? ''), parsed, trimmed: text, valid: isValidDataUri(text) })
}

const mimeTypes = [...new Set([...TYPES, ...uris.map((uri) => uri.slice(5).split(';')[0])])]
const mimeCases = mimeTypes.map((mimeType) => ({
  css: isCssCompatibleMimeType(mimeType), extension: getMimeExtension(mimeType), image: isImageMimeType(mimeType), mimeType,
}))

console.log(JSON.stringify({ decodeCases, fileCases, mimeCases }))
