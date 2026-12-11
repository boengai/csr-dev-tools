import { deflateSync } from 'node:zlib'

// Byte builders for PNG and JPEG test files: just enough structure for the
// readers in `image-to-pdf-parse.ts`, and real zlib for the PNG IDAT stream.

export const CRC_TABLE = Array.from({ length: 256 }, (_, n) => {
  let c = n
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1
  return c >>> 0
})

export const crc32 = (bytes: Uint8Array): number => {
  let c = 0xffffffff
  for (const b of bytes) c = (CRC_TABLE[(c ^ b) & 0xff] as number) ^ (c >>> 8)
  return (c ^ 0xffffffff) >>> 0
}

export const u32 = (n: number): Array<number> => [(n >>> 24) & 255, (n >>> 16) & 255, (n >>> 8) & 255, n & 255]
export const ascii = (s: string): Array<number> => [...s].map((ch) => ch.charCodeAt(0))
export const cat = (...parts: Array<ArrayLike<number>>): Uint8Array =>
  Uint8Array.from(parts.flatMap((p) => Array.from(p)))

export const chunk = (type: string, data: ArrayLike<number> = []): Uint8Array => {
  const body = cat(ascii(type), data)
  return cat(u32(data.length), body, u32(crc32(body)))
}

export const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]

export const ihdr = (width: number, height: number, depth = 8, colorType = 2, interlace = 0): Uint8Array =>
  chunk('IHDR', cat(u32(width), u32(height), [depth, colorType, 0, 0, interlace]))

/** Filtered scanlines (filter 0) of noise, as a PNG would hold them before deflate. */
export const scanlines = (width: number, height: number, channels = 3): Uint8Array => {
  const raw = new Uint8Array((width * channels + 1) * height)
  for (let i = 0; i < raw.length; i++) raw[i] = (i * 2654435761) >>> 24
  for (let y = 0; y < height; y++) raw[y * (width * channels + 1)] = 0
  return raw
}

export type PngOptions = {
  after?: Array<Uint8Array>
  colorType?: number
  depth?: number
  idat?: Uint8Array
  interlace?: number
  withIend?: boolean
}

export const makePng = (width: number, height: number, options: PngOptions = {}): Uint8Array => {
  const { after = [], colorType = 2, depth = 8, idat, interlace = 0, withIend = true } = options
  const z = idat ?? new Uint8Array(deflateSync(scanlines(width, height)))
  return cat(
    PNG_SIGNATURE,
    ihdr(width, height, depth, colorType, interlace),
    ...after,
    chunk('IDAT', z),
    withIend ? chunk('IEND') : [],
  )
}

const ICC_RGB_TAGS = ['rXYZ', 'gXYZ', 'bXYZ', 'rTRC', 'gTRC', 'bTRC']

/** An ICC header and tag table. Every tag points at the last 20 bytes. */
export const makeIccProfile = (
  space = 'RGB ',
  deviceClass = 'mntr',
  size = 224,
  tags = space === 'GRAY' ? ['kTRC'] : ICC_RGB_TAGS,
): Uint8Array => {
  const p = new Uint8Array(size)
  p.set(u32(size), 0)
  p[8] = 4
  p.set(ascii(deviceClass), 12)
  p.set(ascii(space), 16)
  p.set(ascii('acsp'), 36)
  p.set(u32(tags.length), 128)
  for (const [i, tag] of tags.entries()) p.set(cat(ascii(tag), u32(size - 20), u32(20)), 132 + i * 12)
  return p
}

export const iccpChunk = (profile: Uint8Array): Uint8Array =>
  chunk('iCCP', cat(ascii('test'), [0, 0], deflateSync(profile)))

// A JPEG header with the segments the reader cares about, then scan data.
export const segment = (marker: number, payload: ArrayLike<number>): Uint8Array =>
  cat([0xff, marker], [(payload.length + 2) >> 8, (payload.length + 2) & 255], payload)

export const sof = (width: number, height: number, components = 3, marker = 0xc0): Uint8Array =>
  segment(
    marker,
    cat(
      [8, height >> 8, height & 255, width >> 8, width & 255, components],
      Array.from({ length: components }, (_, i) => [i + 1, 0x11, 0]).flat(),
    ),
  )

export const SOS = segment(0xda, [3, 1, 0, 2, 0x11, 3, 0x11, 0, 63, 0])
export const SOI = [0xff, 0xd8]
export const EOI = [0xff, 0xd9]
export const SCAN = [0x12, 0xff, 0x00, 0x34, 0xff, 0x00, 0x56]

/** An Exif APP1 holding only an orientation entry, in either byte order. */
export const exifOrientation = (value: number, littleEndian = true): Uint8Array => {
  const u16 = (n: number) => (littleEndian ? [n & 255, n >> 8] : [n >> 8, n & 255])
  const tiff = cat(
    ascii(littleEndian ? 'II' : 'MM'),
    u16(42),
    littleEndian ? [8, 0, 0, 0] : [0, 0, 0, 8],
    u16(1),
    u16(0x0112),
    u16(3),
    littleEndian ? [1, 0, 0, 0] : [0, 0, 0, 1],
    u16(value),
    [0, 0],
    [0, 0, 0, 0],
  )
  return segment(0xe1, cat(ascii('Exif'), [0, 0], tiff))
}

export const iccSegment = (profile: Uint8Array, seq = 1, count = 1): Uint8Array =>
  segment(0xe2, cat(ascii('ICC_PROFILE'), [0, seq, count], profile))

export const makeJpeg = (
  header: Array<ArrayLike<number>> = [],
  scan: ArrayLike<number> = SCAN,
  width = 4,
  height = 3,
) => cat(SOI, ...header, sof(width, height), SOS, scan, EOI)
