// The answers of `main`'s `base64ToImageInfo` (src/utils/image-base64.ts) and of the
// caption `Base64ToImage.tsx` makes of it, that logic-base64-image is held to
// (tests/javascript.rs). `main`'s own functions run in headless Chromium, which
// is where its `fetch` and `<img>` decode, so the corpus is what a browser said.
// Regenerate it with Node and the Playwright of this repository:
//   node crates/logic/base64-image/tests/javascript/corpus.mjs > crates/logic/base64-image/tests/javascript/corpus.json
import { readFileSync } from 'node:fs'
import { stripTypeScriptTypes } from 'node:module'
import zlib from 'node:zlib'

import { chromium } from '@playwright/test'

const read = (path) => readFileSync(new URL(`../../../../../${path}`, import.meta.url), 'utf8')

// `main`'s own code: the three functions the Tool runs, cut out of their files.
const fn = (source, name) => {
  const start = source.indexOf(`export const ${name}`)
  const end = source.indexOf('\n}\n', start)
  return stripTypeScriptTypes(source.slice(start, end + 2)).replace('export const', 'const')
}
const imageBase64 = read('src/utils/image-base64.ts')
const code = [
  fn(imageBase64, 'detectFormatFromBase64').replace('const detectFormatFromBase64', 'const detectFormatFromBase64'),
  fn(imageBase64, 'base64ToImageInfo'),
  fn(read('src/utils/image.ts'), 'loadImageFromBlob'),
  fn(read('src/utils/file.ts'), 'formatFileSize'),
].join('\n')
const MAGIC = imageBase64.slice(imageBase64.indexOf('const MAGIC_BYTES'), imageBase64.indexOf('export const detectFormat'))
const pageCode = `${stripTypeScriptTypes(MAGIC)}\n${code}
window.convert = async (source) => {
  try {
    const info = await base64ToImageInfo(source.trim())
    return {
      ok: true,
      caption: \`\${info.width}×\${info.height} \${info.format.toUpperCase()} image, about \${formatFileSize(info.estimatedSize)}\`,
      filename: \`image.\${info.format}\`,
      src: info.dataUri,
    }
  } catch {
    return { ok: false }
  }
}`

// Images, built here.
const crcTable = Array.from({ length: 256 }, (_, n) => {
  let c = n
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
  return c >>> 0
})
const crc = (buf) => {
  let c = 0xffffffff
  for (const b of buf) c = crcTable[(c ^ b) & 255] ^ (c >>> 8)
  return (c ^ 0xffffffff) >>> 0
}
const chunk = (type, data) => {
  const body = Buffer.concat([Buffer.from(type), data])
  const length = Buffer.alloc(4)
  length.writeUInt32BE(data.length)
  const sum = Buffer.alloc(4)
  sum.writeUInt32BE(crc(body))
  return Buffer.concat([length, body, sum])
}
const SIGNATURE = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10])
const header = (w, h, edit) => {
  const ihdr = Buffer.alloc(13)
  ihdr.writeUInt32BE(w, 0)
  ihdr.writeUInt32BE(h, 4)
  ihdr[8] = 8
  edit?.(ihdr)
  return chunk('IHDR', ihdr)
}
const idat = (w, h) => chunk('IDAT', zlib.deflateSync(Buffer.alloc((Math.min(w, 64) + 1) * Math.min(h, 4))))
const png = (w, h, { edit, before = [], data = idat(w, h), end = true } = {}) =>
  Buffer.concat([SIGNATURE, header(w, h, edit), ...before, data, ...(end ? [chunk('IEND', Buffer.alloc(0))] : [])])
const b64 = (buf) => Buffer.from(buf).toString('base64')
const svgText = (attrs = '', body = '') => `<svg xmlns="http://www.w3.org/2000/svg" ${attrs}>${body}</svg>`
const svg = (attrs, body) => Buffer.from(svgText(attrs, body))
const gif = (lsd = [1, 1], frame = [0, 0, 1, 1]) => {
  const out = Buffer.from('R0lGODlhAQABAIAAAP///wAAACH5BAAAAAAALAAAAAABAAEAAAICRAEAOw==', 'base64')
  out.writeUInt16LE(lsd[0], 6)
  out.writeUInt16LE(lsd[1], 8)
  frame.forEach((value, i) => out.writeUInt16LE(value, 28 + 2 * i))
  return out
}
const bmp = (w = 3, h = 2, bits = 24, edit, palette = false) => {
  const colours = palette && bits <= 8 ? 4 << bits : 0
  const out = Buffer.alloc(54 + colours + 12 * Math.min(Math.abs(h), 4))
  out.write('BM')
  out.writeUInt32LE(out.length, 2)
  out.writeUInt32LE(54 + colours, 10)
  out.writeUInt32LE(40, 14)
  out.writeInt32LE(w, 18)
  out.writeInt32LE(h, 22)
  out.writeUInt16LE(1, 26)
  out.writeUInt16LE(bits, 28)
  edit?.(out)
  return out
}

const browser = await chromium.launch({ args: ['--no-sandbox'] })
const page = await browser.newPage()
await page.addScriptTag({ content: pageCode })
const canvasImage = (type, w, h) =>
  page.evaluate(([t, w, h]) => {
    const c = document.createElement('canvas')
    c.width = w
    c.height = h
    const x = c.getContext('2d')
    x.fillStyle = 'red'
    x.fillRect(0, 0, Math.ceil(w / 2), h)
    return c.toDataURL(t).split(',')[1]
  }, [type, w, h])
const jpeg = Buffer.from(await canvasImage('image/jpeg', 7, 5), 'base64')
const webp = Buffer.from(await canvasImage('image/webp', 7, 5), 'base64')
const lossless = Buffer.from('UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==', 'base64')
// A plain lossy WebP: the `VP8 ` chunk of the canvas's, alone in a RIFF.
const vp8At = webp.indexOf('VP8 ')
const vp8Size = webp.readUInt32LE(vp8At + 4)
const lossy = Buffer.concat([Buffer.from('RIFF'), Buffer.from([0, 0, 0, 0]), Buffer.from('WEBP'), webp.subarray(vp8At, vp8At + 8 + vp8Size + (vp8Size & 1))])
lossy.writeUInt32LE(lossy.length - 8, 4)
const ok = async (buf, type = 'png') => (await page.evaluate((s) => window.convert(s), `data:image/${type};base64,${b64(buf)}`)).ok

const cases = {}
const add = (name, input) => { cases[name] = input }
const uri = (buf, type = 'png') => `data:image/${type};base64,${b64(buf)}`
const sofAt = jpeg.indexOf(Buffer.from([0xff, 0xc0]))

// Each format, as raw Base64 and as a data URI.
const formats = { png: [png(1, 1), 'png'], png16: [png(16, 16), 'png'], jpeg: [jpeg, 'jpeg'], webp: [webp, 'webp'], lossless: [lossless, 'webp'], lossy: [lossy, 'webp'], gif: [gif(), 'gif'], bmp: [bmp(), 'bmp'], svg: [svg('width="10" height="20"'), 'svg+xml'] }
for (const [name, [buf, type]] of Object.entries(formats)) {
  add(`${name} data uri`, uri(buf, type))
  add(`${name} raw`, b64(buf))
  add(`${name} padded with spaces`, `  \n${uri(buf, type)}\n `)
  add(`${name} wrong label`, uri(buf, type === 'png' ? 'jpeg' : 'png'))
  add(`${name} untyped`, `data:;base64,${b64(buf)}`)
  add(`${name} plain text type`, `data:text/plain;base64,${b64(buf)}`)
  add(`${name} not base64`, `data:image/${type},${b64(buf)}`)
}
add('png whitespace inside raw', b64(png(3, 2)).replace(/(.{20})/g, '$1\n '))
add('png tab and carriage return', `${uri(png(3, 2))}`.replace(/(.{30})/g, '$1\t\r'))
add('png percent-encoded', uri(png(3, 2)).replace('iVBOR', '%69VBOR'))
add('png unpadded', uri(png(3, 2)).replace(/=+$/, ''))
add('png url-safe alphabet', uri(png(300, 2)).replace(/\+/g, '-').replace(/\//g, '_'))
add('png fragment', `${uri(png(3, 2))}#fragment`)
add('png query', `${uri(png(3, 2))}?x=1`)
add('png second comma', `${uri(png(3, 2))},x`)
add('png upper scheme', uri(png(3, 2)).replace('data:', 'DATA:'))
add('png upper type', uri(png(3, 2), 'PNG'))
add('png jpg label', uri(png(3, 2), 'jpg'))
add('png x-icon label', uri(png(3, 2), 'x-icon'))
add('png no semicolon', `data:image/png,${b64(png(3, 2))}`)
add('png charset param', `data:image/png;charset=utf-8;base64,${b64(png(3, 2))}`)
add('png space before base64', `data:image/png; base64,${b64(png(3, 2))}`)
add('png upper BASE64', `data:image/png;BASE64,${b64(png(3, 2))}`)
add('png BOM and nbsp around', `﻿ ${b64(png(3, 2))} ﻿`)
add('png next line around', `\u0085${b64(png(3, 2))}\u0085`)
add('png trailing garbage', b64(Buffer.concat([png(3, 2), Buffer.from('trailing garbage')])))
add('png leading garbage', b64(Buffer.concat([Buffer.from('  '), png(3, 2)])))
add('png mod 1', `${b64(png(3, 2))}A`)
add('png astral char', `${b64(png(3, 2))}😀`)
add('png is "!!!"', '!!!not-base64!!!')
for (const [name, buf] of Object.entries({ text: Buffer.from('hello world'), zeros: Buffer.alloc(32), empty: Buffer.alloc(0) })) add(`${name} raw`, b64(buf))
add('blank data uri', 'data:')
add('data uri only comma', 'data:,')
add('data uri no comma', 'data:image/png;base64')
add('size 3 bytes png sig only', b64(SIGNATURE))
// Sizes of the image in the text, which `main` takes from its length.
for (const extra of [0, 1, 2, 500, 760, 761, 1000, 2500]) add(`png with ${extra} trailing bytes`, b64(Buffer.concat([png(5, 6), Buffer.alloc(extra, 65)])))
add('png astral comma estimate', uri(png(3, 2)).replace(',', ',😀,'))

// PNG headers.
const hdr = (w, h, edit) => b64(png(w, h, { edit }))
for (const [w, h] of [[0, 5], [5, 0], [1, 1], [1000000, 1], [1000001, 1], [23170, 23170], [23171, 23171], [16385, 16385], [32768, 32768], [100000, 100000], [2147483647, 5], [2147483648, 5], [4294967295, 4294967295]]) add(`png ${w}x${h}`, hdr(w, h))
for (const [label, edit] of Object.entries({ depth7: (i) => { i[8] = 7 }, depth16: (i) => { i[8] = 16 }, depth1: (i) => { i[8] = 1 }, depth0: (i) => { i[8] = 0 }, colour1: (i) => { i[9] = 1 }, colour2: (i) => { i[9] = 2 }, colour3: (i) => { i[9] = 3 }, colour6: (i) => { i[9] = 6 }, colour7: (i) => { i[9] = 7 }, colour2depth4: (i) => { i[9] = 2; i[8] = 4 }, compression1: (i) => { i[10] = 1 }, filter1: (i) => { i[11] = 1 }, interlace1: (i) => { i[12] = 1 }, interlace2: (i) => { i[12] = 2 } })) add(`png header ${label}`, hdr(3, 2, edit))
const broken = png(3, 2)
broken[8 + 8 + 13] ^= 0xff
add('png bad header checksum', b64(broken))
const lengthy = png(3, 2)
lengthy.writeUInt32BE(12, 8)
add('png header length 12', b64(lengthy))
add('png chunk before header', b64(Buffer.concat([SIGNATURE, chunk('tEXt', Buffer.from('a\0b')), header(3, 2), idat(3, 2)])))
add('png ancillary before data', b64(png(3, 2, { before: [chunk('tEXt', Buffer.from('a\0b')), chunk('pHYs', Buffer.alloc(9))] })))
add('png ancillary bad checksum', b64(png(3, 2, { before: [(() => { const c = chunk('tEXt', Buffer.from('a\0b')); c[c.length - 1] ^= 1; return c })()] })))
add('png palette type without palette', hdr(3, 2, (i) => { i[9] = 3 }))
add('png no data chunk', b64(png(3, 2, { data: Buffer.alloc(0) })))
add('png no end chunk', b64(png(3, 2, { end: false })))
add('png empty data chunk', b64(png(3, 2, { data: chunk('IDAT', Buffer.alloc(0)) })))
add('png garbage data', b64(png(3, 2, { data: chunk('IDAT', Buffer.from('not deflate at all')) })))
add('png huge ancillary length', b64(png(3, 2, { before: [(() => { const c = chunk('tEXt', Buffer.alloc(4)); c.writeUInt32BE(0xffffffff, 0); return c })()] })))
add('png data after end', b64(Buffer.concat([png(3, 2, { data: Buffer.alloc(0) }), idat(3, 2)])))
const whole = png(40, 40)
for (const cut of [0, 7, 8, 12, 20, 32, 33, 40, 41, 42, 43, 44, whole.length - 13, whole.length - 1]) add(`png cut at ${cut}`, b64(whole.subarray(0, cut)))

// JPEG.
const jpegWith = (edit) => { const out = Buffer.from(jpeg); edit(out); return out }
for (const marker of [0xc0, 0xc1, 0xc2, 0xc3, 0xc5, 0xc6, 0xc7, 0xc9, 0xca, 0xcb, 0xcd, 0xce, 0xcf]) add(`jpeg frame ${marker.toString(16)}`, uri(jpegWith((j) => { j[sofAt + 1] = marker }), 'jpeg'))
for (const precision of [0, 8, 12, 16]) add(`jpeg precision ${precision}`, uri(jpegWith((j) => { j[sofAt + 4] = precision }), 'jpeg'))
for (const components of [0, 1, 3, 4, 5]) add(`jpeg ${components} components`, uri(jpegWith((j) => { j[sofAt + 9] = components }), 'jpeg'))
for (const [w, h] of [[0, 5], [5, 0], [65500, 1], [65501, 1], [1, 65535], [40000, 40000], [23170, 23170], [23171, 23171], [300, 200]]) add(`jpeg ${w}x${h}`, uri(jpegWith((j) => { j.writeUInt16BE(h, sofAt + 5); j.writeUInt16BE(w, sofAt + 7) }), 'jpeg'))
// An EXIF orientation, which a browser draws turned: its size is the turned image's.
const tiff = (order, orientation) => {
  const le = order === 'II'
  const u16 = (v) => { const b = Buffer.alloc(2); le ? b.writeUInt16LE(v) : b.writeUInt16BE(v); return b }
  const u32 = (v) => { const b = Buffer.alloc(4); le ? b.writeUInt32LE(v) : b.writeUInt32BE(v); return b }
  return Buffer.concat([Buffer.from(order), u16(42), u32(8), u16(1), u16(0x112), u16(3), u32(1), u16(orientation), Buffer.alloc(2), u32(0)])
}
const exifJpeg = (order, orientation) => {
  const body = Buffer.concat([Buffer.from('Exif\0\0'), tiff(order, orientation)])
  const segment = Buffer.concat([Buffer.from([0xff, 0xe1]), Buffer.from([(body.length + 2) >> 8, (body.length + 2) & 255]), body])
  return Buffer.concat([jpeg.subarray(0, 2), segment, jpeg.subarray(2)])
}
for (const order of ['II', 'MM']) for (const o of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9]) add(`jpeg exif ${order} orientation ${o}`, uri(exifJpeg(order, o), 'jpeg'))
const pngWithExif = (o) => b64(png(3, 2, { before: [chunk('eXIf', tiff('MM', o))] }))
for (const o of [1, 6, 8]) add(`png exif orientation ${o}`, pngWithExif(o))
add('jpeg starts ff d8 fe', uri(Buffer.concat([Buffer.from([0xff, 0xd8, 0xfe, 0, 4, 0x41, 0x42]), jpeg.subarray(2)]), 'jpeg'))
add('jpeg fill bytes', uri(Buffer.concat([jpeg.subarray(0, sofAt), Buffer.from([0xff, 0xff]), jpeg.subarray(sofAt)]), 'jpeg'))
add('jpeg two frames', uri(Buffer.concat([jpeg.subarray(0, sofAt), jpeg.subarray(sofAt, sofAt + 19), jpeg.subarray(sofAt)]), 'jpeg'))
add('jpeg scan before frame', uri(Buffer.concat([jpeg.subarray(0, 2), jpeg.subarray(jpeg.indexOf(Buffer.from([0xff, 0xda])))]), 'jpeg'))
add('jpeg bad frame length', uri(jpegWith((j) => { j.writeUInt16BE(12, sofAt + 2) }), 'jpeg'))
add('jpeg extra bytes before marker', uri(Buffer.concat([jpeg.subarray(0, sofAt), Buffer.from([0x41, 0x42]), jpeg.subarray(sofAt)]), 'jpeg'))
// Where each format first loads, found by the browser itself.
const edges = async (buf, type) => {
  let first = 0
  while (first <= buf.length && !(await ok(buf.subarray(0, first), type))) first += 1
  return [...new Set([0, 1, 2, 3, 4, 8, 12, 16, 20, 24, 30, 54, first - 2, first - 1, first, first + 1, buf.length >> 1, buf.length - 1, buf.length])].filter((n) => n >= 0 && n <= buf.length)
}
for (const [name, buf, type] of [['jpeg', jpeg, 'jpeg'], ['webp', webp, 'webp'], ['lossless', lossless, 'webp'], ['lossy', lossy, 'webp'], ['gif', gif(), 'gif'], ['bmp', bmp(), 'bmp'], ['png', png(3, 2, { before: [chunk('pHYs', Buffer.alloc(9))] }), 'png']]) for (const cut of await edges(buf, type)) add(`${name} cut at ${cut}`, uri(buf.subarray(0, cut), type))

// GIF, BMP and WebP headers.
for (const [lsd, frame] of [[[0, 2], [0, 0, 1, 1]], [[3, 0], [0, 0, 1, 1]], [[0, 0], [0, 0, 4, 5]], [[1, 1], [2, 3, 5, 4]], [[1, 1], [0, 0, 0, 0]], [[65535, 65535], [0, 0, 1, 1]], [[7, 9], [0, 0, 1, 1]], [[23170, 23170], [0, 0, 1, 1]], [[23171, 23171], [0, 0, 1, 1]]]) add(`gif screen ${lsd} frame ${frame}`, uri(gif(lsd, frame), 'gif'))
const gifWithExtension = Buffer.concat([gif().subarray(0, 19), Buffer.from([0x21, 0xfe, 3, 0x61, 0x62, 0x63, 0]), gif().subarray(19)])
add('gif comment extension first', uri(gifWithExtension, 'gif'))
add('gif trailer only', uri(Buffer.concat([gif().subarray(0, 13), Buffer.from([0x3b])]), 'gif'))
add('gif 87a', uri(Buffer.concat([Buffer.from('GIF87a'), gif().subarray(6)]), 'gif'))
add('gif 88a', uri(Buffer.concat([Buffer.from('GIF88a'), gif().subarray(6)]), 'gif'))
for (const bits of [1, 4, 8]) add(`bmp ${bits} bits with palette`, uri(bmp(3, 2, bits, undefined, true), 'bmp'))
for (const [w, h, bits] of [[0, 2, 24], [3, 0, 24], [3, -2, 24], [-3, 2, 24], [3, 2, 1], [3, 2, 4], [3, 2, 8], [3, 2, 16], [3, 2, 32], [3, 2, 7], [3, 2, 0], [100000, 100000, 24], [23170, 23170, 24], [23171, 23171, 24], [2089, 256999, 24], [256999, 2089, 24], [2089, 257000, 24], [32768, 16384, 24], [60000, 8000, 24], [8000, 60000, 24], [100000, 5000, 24], [200000, 2000, 24], [1000000, 500, 24], [65535, 8191, 24], [65536, 8191, 24], [8191, 65536, 24], [30000, 17895, 24], [23170, 23169, 24], [23171, 23170, 24], [26000, 20647, 24], [1, 536870911, 24], [1, -65536, 24], [1, -65535, 24], [65535, 1, 24], [65536, 1, 24], [1, -65537, 24], [1, -100000, 24], [1, -1000000, 24], [1, -2147483647, 24], [1, -2147483648, 24], [2, -32768, 24], [10000, -50000, 24], [30000, -30000, 24]]) add(`bmp ${w}x${h} ${bits} bits`, uri(bmp(w, h, bits), 'bmp'))
for (const size of [...Array.from({ length: 70 }, (_, i) => i), 108, 124, 125, 255, 4294967295]) add(`bmp header size ${size}`, uri(bmp(3, 2, 24, (o) => o.writeUInt32LE(size, 14)), 'bmp'))
for (const size of [16, 20, 24, 28, 32, 36]) for (const c of [1, 2, 3, 4]) add(`bmp header size ${size} with ${c} after it`, uri(bmp(3, 2, 24, (o) => { o.writeUInt32LE(size, 14); o.writeUInt32LE(c, 30) }), 'bmp'))
for (const size of [40, 42, 44, 46, 48, 52, 56, 60, 64, 108, 124]) for (const c of [1, 2, 3, 4]) add(`bmp header size ${size} with ${c} after it`, uri(bmp(3, 2, 24, (o) => { o.writeUInt32LE(size, 14); o.writeUInt32LE(c, 30) }), 'bmp'))
for (const size of [16, 20, 24, 28, 32, 36, 40, 42, 44, 46, 48, 52, 56, 60, 64, 108, 124]) for (const bits of [1, 4, 8, 16, 32]) for (const c of [3, 4]) add(`bmp header size ${size} compression ${c} with ${bits} bits`, uri(bmp(3, 2, bits, (o) => { o.writeUInt32LE(size, 14); o.writeUInt32LE(c, 30) }, true), 'bmp'))
for (const [c, bits] of [[0, 24], [1, 24], [2, 24], [3, 24], [4, 24], [5, 24], [6, 24], [0, 8], [1, 8], [2, 8], [3, 8], [1, 4], [2, 4], [0, 4], [3, 16], [3, 32], [2, 1], [1, 1], [0, 16], [0, 32]]) add(`bmp compression ${c} with ${bits} bits`, uri(bmp(3, 2, bits, (o) => o.writeUInt32LE(c, 30), true), 'bmp'))
add('bmp core header', uri(Buffer.concat([Buffer.from('BM'), Buffer.alloc(12), Buffer.from([12, 0, 0, 0, 3, 0, 2, 0, 1, 0, 24, 0]), Buffer.alloc(12)]), 'bmp'))
const riff = (chunks) => Buffer.concat([Buffer.from('RIFF'), Buffer.from([chunks.length + 4, 0, 0, 0]), Buffer.from('WEBP'), chunks])
const vp8x = (w, h, flags = 0) => { const b = Buffer.alloc(18); b.write('VP8X'); b.writeUInt32LE(10, 4); b[8] = flags; b.writeUIntLE(w - 1, 12, 3); b.writeUIntLE(h - 1, 15, 3); return b }
const vp8l = (w, h) => { const b = Buffer.alloc(18); b.write('VP8L'); b.writeUInt32LE(10, 4); b[8] = 0x2f; b.writeUInt32LE((w - 1) | ((h - 1) << 14), 9); return b }
const vp8 = (w, h) => { const b = Buffer.alloc(18); b.write('VP8 '); b.writeUInt32LE(10, 4); b.set([0x50, 1, 0, 0x9d, 1, 0x2a], 8); b.writeUInt16LE(w, 14); b.writeUInt16LE(h, 16); return b }
for (const [w, h] of [[1, 1], [16384, 16384], [16383, 16383], [16384, 1], [300, 200]]) add(`webp lossless ${w}x${h}`, uri(riff(vp8l(w, h)), 'webp'))
for (const [w, h] of [[0, 5], [5, 0], [1, 1], [16383, 16383], [16384, 16384], [300, 200]]) add(`webp lossy ${w}x${h}`, uri(riff(vp8(w, h)), 'webp'))
add('webp lossy real', uri(lossy, 'webp'))
add('webp lossy real riff size short', uri(Buffer.concat([lossy.subarray(0, 4), Buffer.from([4, 0, 0, 0]), lossy.subarray(8)]), 'webp'))
add('webp lossy real riff size long', uri(Buffer.concat([lossy.subarray(0, 4), Buffer.from([255, 255, 0, 0]), lossy.subarray(8)]), 'webp'))
for (const [w, h, ew, eh] of [[1, 1, 1, 1], [9, 8, 9, 8], [9, 8, 1, 1], [16384, 16384, 16384, 16384], [20000, 3, 16384, 3], [16384, 1, 16384, 1]]) add(`webp extended ${w}x${h} with image ${ew}x${eh}`, uri(riff(Buffer.concat([vp8x(w, h), vp8l(ew, eh)])), 'webp'))
const exifChunk = (o) => { const t = tiff('MM', o); return Buffer.concat([Buffer.from('EXIF'), Buffer.from([t.length, 0, 0, 0]), t, Buffer.alloc(t.length & 1)]) }
for (const o of [1, 6]) {
  add(`webp exif ${o} before image`, uri(riff(Buffer.concat([vp8x(7, 5, 0x08), exifChunk(o), vp8l(7, 5)])), 'webp'))
  add(`webp exif ${o} after image`, uri(riff(Buffer.concat([vp8x(7, 5, 0x08), vp8l(7, 5), exifChunk(o)])), 'webp'))
}
add('webp extended with lossy', uri(riff(Buffer.concat([vp8x(7, 5), webp.subarray(webp.indexOf('VP8 '), webp.indexOf('VP8 ') + 8 + vp8Size + (vp8Size & 1))])), 'webp'))
add('webp extended with lossy wrong canvas', uri(riff(Buffer.concat([vp8x(8, 5), webp.subarray(webp.indexOf('VP8 '), webp.indexOf('VP8 ') + 8 + vp8Size + (vp8Size & 1))])), 'webp'))
add('webp extended alpha lossy real', uri(webp, 'webp'))
add('webp extended alpha wrong canvas', uri(Buffer.concat([webp.subarray(0, 24), Buffer.from([8]), webp.subarray(25)]), 'webp'))
add('webp extended with odd chunk', uri(riff(Buffer.concat([vp8x(1, 1), Buffer.from('ICCP'), Buffer.from([3, 0, 0, 0, 1, 2, 3, 0]), vp8l(1, 1)])), 'webp'))
add('webp extended no image chunk', uri(riff(vp8x(9, 8)), 'webp'))
add('webp extended unknown chunk first', uri(riff(Buffer.concat([vp8x(9, 8), Buffer.from('JUNK'), Buffer.from([3, 0, 0, 0, 1, 2, 3, 0]), vp8l(9, 8)])), 'webp'))
add('webp unknown first chunk', uri(riff(Buffer.concat([Buffer.from('JUNK'), Buffer.from([0, 0, 0, 0])])), 'webp'))
add('webp riff size zero', uri(Buffer.concat([Buffer.from('RIFF'), Buffer.alloc(4), lossless.subarray(8)]), 'webp'))
add('riff not webp', uri(Buffer.concat([Buffer.from('RIFF'), Buffer.alloc(4), Buffer.from('WAVEfmt ')]), 'webp'))

// SVG sizes and documents.
const lengths = { 'width="10.4" height="10.4"': 0, 'width="10.5" height="10.5"': 0, 'width="10.6" height="10.6"': 0, 'width="0" height="5"': 0, 'width="5" height="0"': 0, 'width="-5" height="5"': 0, 'width="100000" height="100000"': 0, 'width="1e12" height="1e12"': 0, 'width="1e999" height="5"': 0, 'width="1e1" height="2e1"': 0, 'width="1e" height="5"': 0, 'width="+5" height="5"': 0, 'width=".5" height="7.5"': 0, 'width="5." height="5"': 0, 'width="12pt" height="6pt"': 0, 'width="1pc" height="1pc"': 0, 'width="10mm" height="5mm"': 0, 'width="1cm" height="2cm"': 0, 'width="1in" height="2in"': 0, 'width="2em" height="1em"': 0, 'width="2ex" height="1ex"': 0, 'width="40q" height="40Q"': 0, 'width="50%" height="50%"': 0, 'width="auto" height="auto"': 0, 'width="50"': 0, 'height="50"': 0, 'width="60" viewBox="0 0 30 40"': 0, 'height="60" viewBox="0 0 30 40"': 0, 'viewBox="0 0 40 10"': 0, 'viewBox="0 0 10 10"': 0, 'viewBox="0 0 10 40"': 0, 'viewBox="0 0 30 40"': 0, 'viewBox="0 0 3 2"': 0, 'viewBox="0,0,30,40"': 0, 'viewBox="0 0 30"': 0, 'viewBox="0 0 0 40"': 0, 'viewBox="0 0 -3 40"': 0, 'viewBox="  0   0 30    40 "': 0, 'viewBox="0 0 30 40 50"': 0, 'viewBox="0 0 3e1 4e1"': 0, 'width=" 10 " height=" 20 "': 0, 'width="10 px" height="5"': 0, 'width="10PX" height="5"': 0, 'width="10foo" height="5"': 0, 'width="100" height="50" viewBox="0 0 30 40"': 0, 'width="50%" height="20"': 0, 'width="10vw" height="5"': 0, 'width="1e1px" height="5"': 0, 'width="--5" height="5"': 0, 'width="0x10" height="5"': 0, 'width="10" Width="20"': 0, 'width="1.5e1" height="2.5"': 0, 'width="33.3" height="66.6" viewBox="0 0 1 1"': 0 }
for (const attrs of Object.keys(lengths)) add(`svg ${attrs}`, uri(svg(attrs), 'svg+xml'))
const doc = (text, enc = 'utf8') => uri(Buffer.from(text, enc), 'svg+xml')
const S = 'xmlns="http://www.w3.org/2000/svg" width="5" height="6"'
const documents = {
  empty: '', plain: `<svg ${S}/>`, 'xml declaration': `<?xml version="1.0" encoding="UTF-8"?><svg ${S}/>`, 'blank before declaration': ` <?xml version="1.0"?><svg ${S}/>`, 'declaration twice': `<?xml version="1.0"?><?xml version="1.0"?><svg ${S}/>`, 'declaration after comment': `<!-- a --><?xml version="1.0"?><svg ${S}/>`,
  unclosed: `<svg ${S}>`, mismatched: `<svg xmlns="http://www.w3.org/2000/svg"><g></svg>`, 'end tag only': '</svg>', 'unquoted attribute': '<svg xmlns="http://www.w3.org/2000/svg" width=5 height="5"/>', 'duplicate attribute': `<svg ${S} width="7"/>`, 'no space between attributes': '<svg xmlns="http://www.w3.org/2000/svg"width="5"/>', 'bare attribute': '<svg xmlns="http://www.w3.org/2000/svg" hidden/>', 'less-than in attribute': `<svg ${S} a="<"/>`, 'single quotes': `<svg xmlns='http://www.w3.org/2000/svg' width='5' height='6'/>`, 'spaces around equals': '<svg xmlns = "http://www.w3.org/2000/svg" width = "5" height = "6" />',
  'unknown entity': `<svg ${S}><text>&nbsp;</text></svg>`, 'known entities': `<svg ${S}><text>&lt;&gt;&amp;&apos;&quot;&#65;&#x41;</text></svg>`, 'bare ampersand': `<svg ${S}>a & b</svg>`, 'entity without semicolon': `<svg ${S}>&amp</svg>`, 'null reference': `<svg ${S}>&#0;</svg>`, 'big reference': `<svg ${S}>&#x110000;</svg>`, 'surrogate reference': `<svg ${S}>&#xD800;</svg>`, 'control reference': `<svg ${S}>&#x1;</svg>`, 'entity in attribute': `<svg ${S} a="&amp;&bogus;"/>`, 'signed reference': `<svg ${S}>&#+65;</svg>`,
  doctype: `<!DOCTYPE svg PUBLIC "-//W3C//DTD SVG 1.1//EN" "http://www.w3.org/Graphics/SVG/1.1/DTD/svg11.dtd"><svg ${S}/>`, 'doctype with entity': `<!DOCTYPE svg [<!ENTITY a "b">]><svg ${S}>&a;</svg>`, 'doctype with undefined use': `<!DOCTYPE svg [<!ENTITY a "b">]><svg ${S}>&c;</svg>`, 'doctype twice': `<!DOCTYPE svg><!DOCTYPE svg><svg ${S}/>`, 'doctype after root': `<svg ${S}/><!DOCTYPE svg>`, 'doctype with bracket in quote': `<!DOCTYPE svg [<!ENTITY a "]">]><svg ${S}>&a;</svg>`,
  comment: `<!-- hi --><svg ${S}/>`, 'comment with double dash': `<svg ${S}><!-- a -- b --></svg>`, 'comment ending triple dash': `<svg ${S}><!-- a ---></svg>`, 'comment after root': `<svg ${S}/><!-- a -->`, 'instruction after root': `<svg ${S}/><?x y?>`, 'instruction named xml': `<svg ${S}><?xml a?></svg>`, 'instruction no data': `<svg ${S}><?x?></svg>`, 'instruction no blank': `<svg ${S}><?xy?></svg>`, cdata: `<svg ${S}><style><![CDATA[a>b]]></style></svg>`, 'cdata end in text': `<svg ${S}>]]></svg>`, 'unclosed cdata': `<svg ${S}><![CDATA[a</svg>`,
  bom: `﻿<svg ${S}/>`, 'leading blanks': `  \n\t<svg ${S}/>`, 'trailing blanks': `<svg ${S}/>  \n`, 'text after root': `<svg ${S}/> text`, 'element after root': `<svg ${S}/><g/>`, 'two roots': `<svg ${S}/><svg ${S}/>`, 'text before root': `text<svg ${S}/>`, 'null character': `<svg ${S}>\u0000</svg>`, 'control character': `<svg ${S}>\u0001</svg>`, 'form feed blank': `<svg ${S}\u000c/>`, 'noncharacter': `<svg ${S}>￾</svg>`, 'astral text': `<svg ${S}>😀</svg>`,
  prefixed: '<svg:svg xmlns:svg="http://www.w3.org/2000/svg" width="5" height="6"/>', 'prefixed root default ns': '<svg:svg xmlns="http://www.w3.org/2000/svg" width="5" height="6"/>', 'wrong namespace': '<svg xmlns="http://example.com" width="5" height="6"/>', 'no namespace': '<svg width="5" height="6"/>', 'html root': '<html xmlns="http://www.w3.org/1999/xhtml"/>', 'upper root': `<SVG ${S}/>`, 'nested svg': `<svg ${S}><svg width="9" height="9"/></svg>`, 'nested no namespace change': `<svg ${S}><g xmlns="http://example.com"><svg width="9"/></g></svg>`, xlink: `<svg ${S} xmlns:xlink="http://www.w3.org/1999/xlink"><use xlink:href="#a"/></svg>`, 'undeclared prefix': `<svg ${S}><x:y/></svg>`, 'undeclared attribute prefix': `<svg ${S} x:a="1"/>`, 'xml prefix': `<svg ${S} xml:space="preserve"/>`, 'xmlns prefix on child': `<svg ${S}><x:y xmlns:x="http://example.com"/></svg>`, 'prefix declared after use': `<svg ${S}><x:y xmlns:x="http://example.com"><x:z/></x:y><x:w/></svg>`, 'name with digits': `<svg ${S}><a1-b.c_d/></svg>`, 'name starting with digit': `<svg ${S}><1a/></svg>`, 'name starting with colon': `<svg ${S}><:a/></svg>`, 'two colons': `<svg ${S} xmlns:a="x"><a:b:c/></svg>`, 'non-ascii name': `<svg ${S}><é/></svg>`,
  script: `<svg ${S}><script>alert(1)</script></svg>`, 'onload attribute': `<svg ${S} onload="alert(1)"/>`, 'foreign object': `<svg ${S}><foreignObject><div xmlns="http://www.w3.org/1999/xhtml">x</div></foreignObject></svg>`, 'external image': `<svg ${S}><image href="http://example.com/x.png"/></svg>`,
  'end tag with blanks': `<svg ${S}></svg  >`, 'end tag with attribute': `<svg ${S}></svg a="1">`, 'empty element then text': `<svg ${S}><g/>text</svg>`, 'greater-than in text': `<svg ${S}>a > b</svg>`, 'less-than in text': `<svg ${S}>a < b</svg>`, 'tag without name': `<svg ${S}><></svg>`, 'unterminated start tag': `<svg ${S}`, 'unterminated attribute': `<svg xmlns="http://www.w3.org/2000/svg" width="5`,
  latin1: { text: `<svg ${S}><title>\xe9</title></svg>`, enc: 'latin1' }, 'utf-16': { text: `﻿<svg ${S}/>`, enc: 'utf16le' }, 'declared latin1': { text: `<?xml version="1.0" encoding="ISO-8859-1"?><svg ${S}><title>\xe9</title></svg>`, enc: 'latin1' },
}
for (const [name, value] of Object.entries(documents)) add(`svg document ${name}`, typeof value === 'string' ? doc(value) : doc(value.text, value.enc))
// Deep and wide documents are written out by `recipe`: head, the unit n times, then the tail.
const recipes = {}
const recipe = (name, head, unit, count, tail) => { recipes[name] = [head, unit, count, tail]; cases[name] = head + unit.repeat(count) + tail }
const plainSvg = (inner) => `data:image/svg+xml,<svg ${S}>${inner}`
for (const depth of [100, 256, 2048, 4998, 4999, 5000, 5001]) recipe(`svg nested ${depth}`, plainSvg(''), '<g>', depth, `${'</g>'.repeat(depth)}</svg>`)
recipe('svg many siblings', plainSvg(''), '<g/>', 2000, '</svg>')
add('svg raw base64', b64(svg('width="10" height="20"')))
add('svg raw base64 xml declaration', b64(Buffer.from(`<?xml version="1.0"?>${svgText('width="3" height="4"')}`)))
add('svg raw base64 leading blank', b64(Buffer.from(` ${svgText('width="3" height="4"')}`)))
add('svg raw base64 comment first', b64(Buffer.from(`<!-- a -->${svgText('width="3" height="4"')}`)))
add('svg mime for png', uri(png(3, 2), 'svg+xml'))
add('png mime for svg', uri(svg('width="10" height="20"'), 'png'))
add('svg upper mime', uri(svg('width="10" height="20"'), 'SVG+XML'))
add('svg mime with params', uri(svg('width="10" height="20"'), 'svg+xml;charset=utf-8'))
add('svg mime utf8 flag', `data:image/svg+xml;utf8,${svgText('width="3" height="4"')}`)
add('svg percent encoded', `data:image/svg+xml,${encodeURIComponent(svgText('width="3" height="4"'))}`)
add('svg percent encoded with comma', `data:image/svg+xml,${encodeURIComponent(svgText('width="3" height="4"', '<text>a,b,c</text>'))}`)
add('svg plain with comma and astral', `data:image/svg+xml;charset=utf-8,${svgText('width="3" height="4"', '<text>a,😀,c</text>')}`)
add('svg plain with hash', `data:image/svg+xml,${svgText('width="3" height="4"', '<path fill="#fff"/>')}`)
add('svg plain with percent', `data:image/svg+xml,${svgText('width="3" height="4"', '<text>100%</text>')}`)
add('svg plain with newline', `data:image/svg+xml,${svgText('width="3" height="4"')}\n`)
add('svg newline in attribute value', `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="1\n0" height="4"/>`)
add('svg tab in attribute value', `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="1\t0" height="4"/>`)
add('svg carriage return in attribute value', `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg" width="1\r0" height="4"/>`)
add('svg newline in type', `data:image/svg+\nxml,<svg xmlns="http://www.w3.org/2000/svg" width="3" height="4"/>`)
add('svg newline before comma', `data:image/svg+xml\n,<svg xmlns="http://www.w3.org/2000/svg" width="3" height="4"/>`)
add('svg newline in tag name', `data:image/svg+xml,<s\nvg xmlns="http://www.w3.org/2000/svg" width="3" height="4"/>`)
add('svg plain with newline inside', `data:image/svg+xml,<svg xmlns="http://www.w3.org/2000/svg"\nwidth="3" height="4"/>`)
add('svg type with blank', `data:image/svg+xml ;base64,${b64(svg('width="3" height="4"'))}`)
add('svg type tab before comma', `data:image/svg+xml\t,<svg xmlns="http://www.w3.org/2000/svg" width="3" height="4"/>`)
add('svg type blank after semicolon', `data:image/svg+xml; charset=utf-8;base64,${b64(svg('width="3" height="4"'))}`)

const answers = []
for (const [name, input] of Object.entries(cases)) {
  const { src, ...answer } = await page.evaluate((s) => window.convert(s), input)
  // `src` is the text trimmed with a head put before it; only the head is kept.
  const trimmed = input.trim()
  const head = src === undefined ? undefined : src.endsWith(trimmed) ? src.slice(0, src.length - trimmed.length) : null
  if (head === null) throw new Error(`${name}: src is not the text with a head`)
  answers.push({ name, ...(recipes[name] ? { recipe: recipes[name] } : { input }), ...answer, ...(head === undefined ? {} : { head }) })
}
await browser.close()
console.log(JSON.stringify({ cases: answers }, null, 1))
