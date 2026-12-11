import { deflateSync } from 'node:zlib'

import { describe, expect, it } from 'vitest'

import {
  ascii,
  cat,
  chunk,
  exifOrientation,
  iccpChunk,
  iccSegment,
  ihdr,
  makeIccProfile,
  makeJpeg,
  makePng,
  PNG_SIGNATURE,
  scanlines,
  segment,
  sof,
  SOI,
  SOS,
  EOI,
  SCAN,
  u32,
} from '@/test/fixtures/image-bytes'

import { isUsableIccProfile, pngDataInflates, readJpeg, readPng, readPngProfile } from './image-to-pdf-parse'

// ─── PNG ──────────────────────────────────────────────────────────────────────

describe('readPng', () => {
  it('reads the size and the IDAT payloads of a sound PNG', () => {
    const info = readPng(makePng(7, 5))
    expect(info).toMatchObject({ width: 7, height: 5, rawLength: (7 * 3 + 1) * 5, iccProfile: null })
    expect(info?.idat).toHaveLength(1)
  })

  it('joins several IDAT chunks in order', () => {
    const z = new Uint8Array(deflateSync(scanlines(4, 4)))
    const png = cat(
      PNG_SIGNATURE,
      ihdr(4, 4),
      chunk('IDAT', z.subarray(0, 10)),
      chunk('IDAT', z.subarray(10)),
      chunk('IEND'),
    )
    expect(readPng(png)?.idat.map((p) => p.length)).toEqual([10, z.length - 10])
  })

  it('computes the raw length of an interlaced image from its seven passes', () => {
    // A 3×3 image splits into passes of 1×1, 0, 0, 1×1, 2×1, 1×2 and 3×1 pixels:
    // every pixel once (27 bytes) plus a filter byte for each of the 6 rows.
    const info = readPng(makePng(3, 3, { interlace: 1 }))
    expect(info?.rawLength).toBe(27 + 6)
  })

  it.each([
    ['empty', new Uint8Array(0)],
    ['a bad signature', cat([0x89, 0x50, 0x4e, 0x47, 0, 0, 0, 0], ihdr(1, 1), chunk('IDAT', [1]), chunk('IEND'))],
    ['the first 200 bytes of a PNG', makePng(100, 100).subarray(0, 200)],
    ['the signature alone', Uint8Array.from(PNG_SIGNATURE)],
    ['a missing IEND', makePng(4, 4, { withIend: false })],
    ['no IDAT', cat(PNG_SIGNATURE, ihdr(4, 4), chunk('IEND'))],
    ['no IHDR first', cat(PNG_SIGNATURE, chunk('IDAT', [1, 2, 3]), ihdr(4, 4), chunk('IEND'))],
    ['an IHDR of the wrong length', cat(PNG_SIGNATURE, chunk('IHDR', [0, 0, 0, 1]), chunk('IDAT', [1]), chunk('IEND'))],
    ['a second IHDR', makePng(4, 4, { after: [ihdr(4, 4)] })],
    ['a zero width', makePng(0, 4)],
    ['a zero height', makePng(4, 0)],
    ['a colour type PNG does not define', makePng(4, 4, { colorType: 1 })],
    ['a depth the colour type does not allow', makePng(4, 4, { colorType: 2, depth: 4 })],
    ['an unknown interlace method', makePng(4, 4, { interlace: 2 })],
    ['an animated PNG', makePng(4, 4, { after: [chunk('acTL', [0, 0, 0, 2, 0, 0, 0, 0])] })],
    ['a palette image without a palette', makePng(4, 4, { colorType: 3 })],
    ['a chunk longer than the file', cat(PNG_SIGNATURE, ihdr(4, 4), u32(1_000_000), ascii('IDAT'), [1, 2, 3])],
    ['a chunk length of 2^32 − 1', cat(PNG_SIGNATURE, ihdr(4, 4), u32(0xffffffff), ascii('IDAT'), [1, 2, 3])],
    ['a chunk type that is not letters', cat(PNG_SIGNATURE, ihdr(4, 4), chunk('ID\u0001T', [1]), chunk('IEND'))],
    [
      'dimensions no deflate stream could fill',
      makePng(30000, 30000, { idat: new Uint8Array(deflateSync(new Uint8Array(100))) }),
    ],
  ])('rejects %s', (_label, bytes) => {
    expect(readPng(bytes)).toBeNull()
  })

  it('accepts a palette image that has its palette', () => {
    const png = makePng(2, 2, {
      colorType: 3,
      after: [chunk('PLTE', [0, 0, 0, 255, 255, 255])],
      idat: new Uint8Array(deflateSync(scanlines(2, 2, 1))),
    })
    expect(readPng(png)).toMatchObject({ width: 2, height: 2 })
  })

  it('ignores bytes after IEND', () => {
    expect(readPng(cat(makePng(4, 4), [1, 2, 3]))).not.toBeNull()
  })

  it('hands on only the chunks that decide the pixels', () => {
    const z = new Uint8Array(deflateSync(scanlines(2, 2)))
    const pixels = [PNG_SIGNATURE, ihdr(2, 2), chunk('tRNS', [0, 1, 0, 2, 0, 3]), chunk('IDAT', z), chunk('IEND')]
    const png = cat(
      ...pixels.slice(0, 2),
      chunk('tEXt', ascii('no end')),
      iccpChunk(makeIccProfile()),
      ...pixels.slice(2, 4),
      chunk('iTXt', ascii('no end')),
      chunk('IEND'),
      [1, 2, 3],
    )
    expect(readPng(png)?.bytes).toEqual(cat(...pixels))
    const plain = makePng(2, 2)
    expect(readPng(plain)?.bytes).toBe(plain)
  })

  it('takes a long chunk walk in linear time', () => {
    // 20 000 empty ancillary chunks: a quadratic walk would be visibly slow.
    const filler = Array.from({ length: 20_000 }, () => chunk('tEXt', [65, 0, 66]))
    const started = performance.now()
    expect(readPng(makePng(4, 4, { after: filler }))).not.toBeNull()
    expect(performance.now() - started).toBeLessThan(500)
  })
})

describe('pngDataInflates', () => {
  it('accepts an IDAT stream that inflates to exactly the expected length', async () => {
    const info = readPng(makePng(30, 20))
    expect(info && (await pngDataInflates(info))).toBe(true)
  })

  it('accepts an IDAT stream split over several chunks', async () => {
    const z = new Uint8Array(deflateSync(scanlines(30, 20)))
    const png = cat(
      PNG_SIGNATURE,
      ihdr(30, 20),
      chunk('IDAT', z.subarray(0, 40)),
      chunk('IDAT', z.subarray(40)),
      chunk('IEND'),
    )
    const info = readPng(png)
    expect(info && (await pngDataInflates(info))).toBe(true)
  })

  const stream = new Uint8Array(deflateSync(scanlines(30, 20)))

  it.each([
    ['cut short at its midpoint', stream.subarray(0, stream.length >> 1)],
    ['cut short in the zlib header', stream.subarray(0, 3)],
    ['missing its Adler-32 trailer', stream.subarray(0, stream.length - 4)],
    ['made of zero bytes', new Uint8Array(300)],
    ['made of unrelated bytes', Uint8Array.from({ length: 300 }, (_, i) => (i * 37 + 11) & 255)],
    ['an open stored block with no data', Uint8Array.from([0x78, 0x01, 0, 0, 0, 0xff, 0xff, 0, 0, 0, 0])],
    ['inflating to less than the image needs', new Uint8Array(deflateSync(new Uint8Array(100)))],
    ['inflating to more than the image needs', new Uint8Array(deflateSync(new Uint8Array(1_000_000)))],
    ['followed by stray bytes', Uint8Array.from([...stream, 1, 2, 3])],
  ])('rejects an IDAT stream %s', async (_label, idat) => {
    const info = readPng(makePng(30, 20, { idat }))
    expect(info).not.toBeNull()
    expect(info && (await pngDataInflates(info))).toBe(false)
  })

  it('stops inflating once the stream is longer than the image', async () => {
    // 50 MB of zeros deflate to ~50 KB; the check must give up after the image's own few hundred bytes.
    const bomb = new Uint8Array(deflateSync(new Uint8Array(50_000_000)))
    const info = readPng(makePng(10, 10, { idat: bomb }))
    const started = performance.now()
    expect(info && (await pngDataInflates(info))).toBe(false)
    expect(performance.now() - started).toBeLessThan(1000)
  })
})

describe('readPngProfile', () => {
  it('returns an RGB profile from the iCCP chunk', async () => {
    const profile = makeIccProfile()
    const info = readPng(makePng(4, 4, { after: [iccpChunk(profile)] }))
    expect(info?.iccProfile).not.toBeNull()
    expect(info && (await readPngProfile(info))).toEqual(profile)
  })

  it('returns null when there is no profile', async () => {
    const info = readPng(makePng(4, 4))
    expect(info && (await readPngProfile(info))).toBeNull()
  })

  it('returns null for a profile of another colour space', async () => {
    const info = readPng(makePng(4, 4, { after: [iccpChunk(makeIccProfile('GRAY'))] }))
    expect(info && (await readPngProfile(info))).toBeNull()
  })

  it('returns null for a profile that does not inflate', async () => {
    const bad = chunk('iCCP', cat(ascii('test'), [0, 0], [1, 2, 3, 4, 5, 6]))
    const info = readPng(makePng(4, 4, { after: [bad] }))
    expect(info && (await readPngProfile(info))).toBeNull()
  })

  it('does not use a profile for a greyscale PNG, which pdf-lib writes as RGB', async () => {
    const png = makePng(4, 4, {
      colorType: 0,
      after: [iccpChunk(makeIccProfile('RGB '))],
      idat: new Uint8Array(deflateSync(scanlines(4, 4, 1))),
    })
    const info = readPng(png)
    expect(info).not.toBeNull()
    expect(info && (await readPngProfile(info))).toBeNull()
  })
})

describe('isUsableIccProfile', () => {
  it('accepts a display RGB profile for three components', () => {
    expect(isUsableIccProfile(makeIccProfile(), 3)).toBe(true)
  })

  it('accepts a grey profile for one component', () => {
    expect(isUsableIccProfile(makeIccProfile('GRAY'), 1)).toBe(true)
  })

  it('accepts a profile that converts through a lookup table', () => {
    expect(isUsableIccProfile(makeIccProfile('RGB ', 'mntr', 224, ['A2B0']), 3)).toBe(true)
  })

  it.each([
    ['a colour space that does not match the components', makeIccProfile('RGB '), 1],
    ['CMYK, which is not carried', makeIccProfile('CMYK'), 4],
    ['a device-link profile', makeIccProfile('RGB ', 'link'), 3],
    ['a size field that disagrees with the length', cat(makeIccProfile().subarray(0, 150)), 3],
    ['a header without the acsp signature', Uint8Array.from(makeIccProfile(), (b, i) => (i === 36 ? 0 : b)), 3],
    ['fewer than 128 bytes', new Uint8Array(100), 3],
    ['a profile version above 4', Uint8Array.from(makeIccProfile(), (b, i) => (i === 8 ? 9 : b)), 3],
    ['a header alone', makeIccProfile('RGB ', 'mntr', 132, []).subarray(0, 132), 3],
    [
      'a header with no room for the tag count',
      Uint8Array.from({ length: 128 }, (_, i) => (i === 3 ? 128 : (makeIccProfile()[i] as number))),
      3,
    ],
    [
      'an RGB profile without a tone curve',
      makeIccProfile('RGB ', 'mntr', 224, ['rXYZ', 'gXYZ', 'bXYZ', 'rTRC', 'gTRC']),
      3,
    ],
    ['a tag count larger than the profile', Uint8Array.from(makeIccProfile(), (b, i) => (i === 128 ? 0xff : b)), 3],
    ['a tag outside the profile', Uint8Array.from(makeIccProfile(), (b, i) => (i === 132 + 4 ? 0xff : b)), 3],
  ])('rejects %s', (_label, profile, components) => {
    expect(isUsableIccProfile(profile, components)).toBe(false)
  })
})

// ─── JPEG ─────────────────────────────────────────────────────────────────────

describe('readJpeg', () => {
  it('reads the size and component count', () => {
    expect(readJpeg(makeJpeg([], SCAN, 40, 30))).toMatchObject({
      components: 3,
      height: 30,
      iccProfile: null,
      orientation: 1,
      width: 40,
    })
  })

  it('hands back the same bytes when there is nothing to drop', () => {
    const jpeg = makeJpeg()
    expect(readJpeg(jpeg)?.bytes).toEqual(jpeg)
  })

  it.each([1, 2, 3, 4, 5, 6, 7, 8])('reads little-endian EXIF orientation %i', (value) => {
    expect(readJpeg(makeJpeg([exifOrientation(value)]))?.orientation).toBe(value)
  })

  it.each([1, 2, 3, 4, 5, 6, 7, 8])('reads big-endian EXIF orientation %i', (value) => {
    expect(readJpeg(makeJpeg([exifOrientation(value, false)]))?.orientation).toBe(value)
  })

  it.each([0, 9, 255])('treats an orientation of %i as upright', (value) => {
    expect(readJpeg(makeJpeg([exifOrientation(value)]))?.orientation).toBe(1)
  })

  it('reads the orientation when other segments come first', () => {
    const app0 = segment(0xe0, [...ascii('JFIF'), 0, 1, 1, 0, 0, 1, 0, 1, 0, 0])
    const comment = segment(0xfe, ascii('hello'))
    expect(readJpeg(makeJpeg([app0, comment, exifOrientation(6)]))?.orientation).toBe(6)
  })

  it('treats an Exif segment that is cut short as upright', () => {
    const exif = exifOrientation(6)
    const tiny = segment(0xe1, cat(ascii('Exif'), [0, 0], exif.subarray(10, 20)))
    expect(readJpeg(makeJpeg([tiny]))?.orientation).toBe(1)
  })

  it('treats an IFD offset outside the segment as upright', () => {
    const tiff = cat(ascii('II'), [42, 0], [0xff, 0xff, 0, 0])
    expect(readJpeg(makeJpeg([segment(0xe1, cat(ascii('Exif'), [0, 0], tiff))]))?.orientation).toBe(1)
  })

  it('accepts 0xFF fill bytes before markers in the header, and drops them', () => {
    const clean = makeJpeg([exifOrientation(6)])
    const filled = cat(SOI, [0xff, 0xff, 0xff], exifOrientation(6), [0xff, 0xff], sof(4, 3), [0xff], SOS, SCAN, EOI)
    const info = readJpeg(filled)
    expect(info?.orientation).toBe(6)
    expect(info?.bytes).toEqual(clean)
    expect(info?.bytes.buffer.byteLength).toBe(info?.bytes.length)
  })

  it('leaves entropy-coded data alone, even where it looks like fill bytes', () => {
    const scan = [0xff, 0x00, 0xff, 0x00, 0xff, 0xff, 0xd0, 0x01, 0xff, 0xff, 0xff, 0xd9]
    const jpeg = cat(SOI, [0xff, 0xff], sof(4, 3), SOS, scan)
    const info = readJpeg(jpeg)
    expect(Array.from(info?.bytes.subarray(-scan.length) ?? [])).toEqual(scan)
  })

  it('joins ICC profile chunks in order', () => {
    const profile = makeIccProfile('RGB ', 'mntr', 300)
    const first = iccSegment(profile.subarray(0, 100), 1, 2)
    const second = iccSegment(profile.subarray(100), 2, 2)
    expect(readJpeg(makeJpeg([second, first]))?.iccProfile).toEqual(profile)
  })

  it('reads a profile held in a single chunk', () => {
    const profile = makeIccProfile()
    expect(readJpeg(makeJpeg([iccSegment(profile)]))?.iccProfile).toEqual(profile)
  })

  it('ignores a profile with a chunk missing', () => {
    const profile = makeIccProfile('RGB ', 'mntr', 300)
    expect(readJpeg(makeJpeg([iccSegment(profile.subarray(0, 100), 1, 2)]))?.iccProfile).toBeNull()
  })

  it.each([
    ['empty', new Uint8Array(0)],
    ['not a JPEG', Uint8Array.from(ascii('GIF89a......'))],
    ['SOI alone', Uint8Array.from(SOI)],
    ['no SOF', cat(SOI, SOS, SCAN, EOI)],
    ['no SOS', cat(SOI, sof(4, 3), EOI)],
    ['a header with no scan data behind it', cat(SOI, sof(4, 3), SOS, EOI)],
    ['a header with nothing at all behind it', cat(SOI, sof(4, 3), SOS)],
    ['a segment longer than the file', cat(SOI, [0xff, 0xe1, 0xff, 0xff, 1, 2, 3])],
    ['a segment length under 2', cat(SOI, [0xff, 0xe1, 0, 1], sof(4, 3), SOS, SCAN)],
    ['a zero width', makeJpeg([], SCAN, 0, 3)],
    ['a zero height', makeJpeg([], SCAN, 4, 0)],
    ['two components', cat(SOI, sof(4, 3, 2), SOS, SCAN, EOI)],
    ['a lossless frame', cat(SOI, sof(4, 3, 3, 0xc3), SOS, SCAN, EOI)],
    ['an arithmetic-coded frame', cat(SOI, sof(4, 3, 3, 0xc9), SOS, SCAN, EOI)],
    ['a DAC segment ahead of the frame', cat(SOI, segment(0xcc, [0, 0]), sof(4, 3), SOS, SCAN, EOI)],
    [
      'a 12-bit frame',
      cat(SOI, segment(0xc1, [12, 0, 3, 0, 4, 3, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0]), SOS, SCAN, EOI),
    ],
    ['a frame segment of the wrong length', cat(SOI, segment(0xc0, [8, 0, 3, 0, 4, 3, 1, 0x11, 0]), SOS, SCAN, EOI)],
  ])('rejects %s', (_label, bytes) => {
    expect(readJpeg(bytes)).toBeNull()
  })

  it('accepts baseline, extended and progressive frames', () => {
    for (const marker of [0xc0, 0xc1, 0xc2]) {
      expect(readJpeg(cat(SOI, sof(4, 3, 3, marker), SOS, SCAN, EOI))).not.toBeNull()
    }
  })

  it('accepts one and four components', () => {
    expect(readJpeg(cat(SOI, sof(4, 3, 1), segment(0xda, [1, 1, 0, 0, 63, 0]), SCAN, EOI))?.components).toBe(1)
    expect(readJpeg(cat(SOI, sof(4, 3, 4), SOS, SCAN, EOI))?.components).toBe(4)
  })

  it('takes a long run of fill bytes in linear time', () => {
    const fill = new Array(200_000).fill(0xff)
    const started = performance.now()
    expect(readJpeg(cat(SOI, fill, sof(4, 3), SOS, SCAN, EOI))).not.toBeNull()
    expect(performance.now() - started).toBeLessThan(500)
  })
})
