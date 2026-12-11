import type { ExifOrientation, JpegInfo, PngInfo } from '@/types'

// ─── shared byte helpers ──────────────────────────────────────────────────────

const u16be = (b: Uint8Array, at: number): number => ((b[at] as number) << 8) | (b[at + 1] as number)

const u32be = (b: Uint8Array, at: number): number =>
  (b[at] as number) * 0x1000000 + (((b[at + 1] as number) << 16) | ((b[at + 2] as number) << 8) | (b[at + 3] as number))

const matches = (b: Uint8Array, at: number, text: string): boolean => {
  if (at < 0 || at + text.length > b.length) return false
  for (let i = 0; i < text.length; i++) if (b[at + i] !== text.charCodeAt(i)) return false
  return true
}

/** `parts` of `whole` in one array, or `whole` itself when nothing of it was left out. */
const join = (parts: Array<Uint8Array>, whole: Uint8Array): Uint8Array => {
  const length = parts.reduce((sum, part) => sum + part.length, 0)
  if (length === whole.length) return whole
  const joined = new Uint8Array(length)
  let at = 0
  for (const part of parts) {
    joined.set(part, at)
    at += part.length
  }
  return joined
}

// ─── ICC profiles ─────────────────────────────────────────────────────────────

const ICC_HEADER_SIZE = 128
// Input, display, output and colour-space profiles. Device-link, abstract and
// named-colour profiles cannot back a PDF ICCBased colour space.
const ICC_USABLE_CLASSES = ['mntr', 'scnr', 'prtr', 'spac']
const ICC_SPACE_FOR_COMPONENTS: Record<number, string> = { 1: 'GRAY', 3: 'RGB ' }
// What a viewer converts with: a lookup table, or these tags together.
const ICC_TAGS_FOR_COMPONENTS: Record<number, ReadonlyArray<string>> = {
  1: ['kTRC'],
  3: ['rXYZ', 'gXYZ', 'bXYZ', 'rTRC', 'gTRC', 'bTRC'],
}
const ICC_MAX_TAGS = 1024
// A profile is a few KB to a few MB; a "profile" larger than this is a bomb.
const ICC_MAX_BYTES = 16 * 1024 * 1024

/** The names in the profile's tag table, or `null` when it or a tag reaches past the end. */
const iccTags = (profile: Uint8Array): Set<string> | null => {
  const table = ICC_HEADER_SIZE + 4
  if (profile.length < table) return null
  const count = u32be(profile, ICC_HEADER_SIZE)
  if (count > ICC_MAX_TAGS || table + count * 12 > profile.length) return null
  const tags = new Set<string>()
  for (let at = table; at < table + count * 12; at += 12) {
    if (u32be(profile, at + 4) + u32be(profile, at + 8) > profile.length) return null
    tags.add(String.fromCharCode(...profile.subarray(at, at + 4)))
  }
  return tags
}

/**
 * Whether `profile` is an ICC profile, sound in its header and tag table, that describes `components`
 * device channels (3 = RGB, 1 = grey) and may sit behind a PDF `ICCBased`
 * colour space. CMYK is not carried: the JPEG route inverts it separately.
 */
export const isUsableIccProfile = (profile: Uint8Array, components: number): boolean => {
  const space = ICC_SPACE_FOR_COMPONENTS[components]
  if (!space || profile.length < ICC_HEADER_SIZE || profile.length > ICC_MAX_BYTES) return false
  const tags = iccTags(profile)
  if (!tags) return false
  return (
    (tags.has('A2B0') || (ICC_TAGS_FOR_COMPONENTS[components] ?? []).every((tag) => tags.has(tag))) &&
    u32be(profile, 0) === profile.length &&
    (profile[8] as number) <= 4 &&
    matches(profile, 36, 'acsp') &&
    matches(profile, 16, space) &&
    ICC_USABLE_CLASSES.some((deviceClass) => matches(profile, 12, deviceClass))
  )
}

// ─── zlib (DecompressionStream) ───────────────────────────────────────────────

/**
 * Inflate a zlib stream with the platform decoder, handing each output chunk
 * to `onChunk`. Resolves to the output length, or `null` when the stream is
 * truncated, corrupt, followed by stray bytes, longer than `limit`, or when the
 * platform has no decoder. It hands on at most `limit`, but the platform may
 * inflate a whole input chunk (64 KB, so at most 66 MB) before the count sees it.
 */
const inflate = async (
  parts: Array<Uint8Array>,
  limit: number,
  onChunk?: (chunk: Uint8Array) => void,
): Promise<number | null> => {
  if (typeof DecompressionStream === 'undefined') return null
  const reader = new Blob(parts as Array<BlobPart>).stream().pipeThrough(new DecompressionStream('deflate')).getReader()
  try {
    let total = 0
    for (;;) {
      const { done, value } = await reader.read()
      if (done) return total
      total += value.length
      if (total > limit) {
        await reader.cancel()
        return null
      }
      onChunk?.(value)
    }
  } catch {
    return null
  }
}

// ─── PNG ──────────────────────────────────────────────────────────────────────

const PNG_SIGNATURE = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]
const PNG_CHANNELS: Record<number, number> = { 0: 1, 2: 3, 3: 1, 4: 2, 6: 4 }
const PNG_DEPTHS: Record<number, ReadonlyArray<number>> = {
  0: [1, 2, 4, 8, 16],
  2: [8, 16],
  3: [1, 2, 4, 8],
  4: [8, 16],
  6: [8, 16],
}
const PNG_MAX_CHUNK = 0x7fffffff
// The chunks that decide the pixels. UPNG also reads text, profile and other
// chunks, some with a search for a closing NUL that has no bound.
const PNG_PIXEL_CHUNKS = ['IHDR', 'PLTE', 'tRNS', 'IDAT', 'IEND']
// Adam7: [first column, first row, column step, row step] of each pass.
const ADAM7: ReadonlyArray<readonly [number, number, number, number]> = [
  [0, 0, 8, 8],
  [4, 0, 8, 8],
  [0, 4, 4, 8],
  [2, 0, 4, 4],
  [0, 2, 2, 4],
  [1, 0, 2, 2],
  [0, 1, 1, 2],
]
// No deflate stream expands by more than 1032:1 (a 258-byte match in 2 bits).
const DEFLATE_MAX_RATIO = 1032

const isChunkType = (b: Uint8Array, at: number): boolean => {
  for (let i = 0; i < 4; i++) {
    const c = b[at + i] as number
    if (!((c >= 0x41 && c <= 0x5a) || (c >= 0x61 && c <= 0x7a))) return false
  }
  return true
}

/** Bytes the IDAT stream inflates to: one filter byte plus the packed pixels, per scanline. */
const pngRawLength = (width: number, height: number, bitsPerPixel: number, interlaced: boolean): number => {
  const row = (w: number) => 1 + Math.ceil((w * bitsPerPixel) / 8)
  if (!interlaced) return row(width) * height
  let total = 0
  for (const [col, line, colStep, lineStep] of ADAM7) {
    const w = Math.ceil(Math.max(0, width - col) / colStep)
    const h = Math.ceil(Math.max(0, height - line) / lineStep)
    if (w > 0 && h > 0) total += row(w) * h
  }
  return total
}

/**
 * Read a PNG in one linear pass, without decoding anything: the signature,
 * every chunk length inside the file, IHDR first and sound, a palette where one
 * is needed, at least one IDAT, and an IEND. Returns `null` for anything else
 * (including animated PNGs, which pdf-lib cannot embed).
 *
 * pdf-lib's decoder (UPNG) loops for ever, or allocates without bound, on a
 * truncated or lying file, so nothing reaches it that this function refuses.
 * The IDAT payload is checked separately by `pngDataInflates`, and `bytes` is
 * the file without the chunks that do not decide its pixels.
 */
export const readPng = (bytes: Uint8Array): PngInfo | null => {
  if (bytes.length < 8 + 25 + 12) return null
  for (let i = 0; i < 8; i++) if (bytes[i] !== PNG_SIGNATURE[i]) return null

  const idat: Array<Uint8Array> = []
  let idatBytes = 0
  const kept: Array<Uint8Array> = [bytes.subarray(0, 8)]
  let iccProfile: Uint8Array | null = null
  let hasPalette = false
  let ended = false
  let header: { colorType: number; depth: number; height: number; interlace: number; width: number } | null = null

  let pos = 8
  while (pos + 12 <= bytes.length) {
    const length = u32be(bytes, pos)
    if (length > PNG_MAX_CHUNK || pos + 12 + length > bytes.length || !isChunkType(bytes, pos + 4)) return null
    const start = pos + 8
    const end = start + length
    const type = String.fromCharCode(...bytes.subarray(pos + 4, pos + 8))
    if (PNG_PIXEL_CHUNKS.includes(type)) kept.push(bytes.subarray(pos, end + 4))

    if (header === null) {
      if (type !== 'IHDR' || length !== 13) return null
      header = {
        width: u32be(bytes, start),
        height: u32be(bytes, start + 4),
        depth: bytes[start + 8] as number,
        colorType: bytes[start + 9] as number,
        interlace: bytes[start + 12] as number,
      }
      const depths = PNG_DEPTHS[header.colorType]
      if (
        header.width < 1 ||
        header.height < 1 ||
        header.width > PNG_MAX_CHUNK ||
        header.height > PNG_MAX_CHUNK ||
        !depths?.includes(header.depth) ||
        bytes[start + 10] !== 0 ||
        bytes[start + 11] !== 0 ||
        header.interlace > 1
      ) {
        return null
      }
    } else if (type === 'IHDR' || type === 'acTL') {
      return null
    } else if (type === 'IDAT') {
      idat.push(bytes.subarray(start, end))
      idatBytes += length
    } else if (type === 'PLTE') {
      if (length === 0 || length % 3 !== 0 || length > 768) return null
      hasPalette = true
    } else if (type === 'iCCP' && iccProfile === null) {
      // keyword (1–79 bytes), NUL, compression method 0, then the zlib stream
      let nul = start
      while (nul < end && nul - start < 80 && bytes[nul] !== 0) nul++
      if (nul > start && bytes[nul] === 0 && nul + 2 < end && bytes[nul + 1] === 0) {
        iccProfile = bytes.subarray(nul + 2, end)
      }
    } else if (type === 'IEND') {
      ended = true
      break
    }
    pos = end + 4
  }

  if (header === null || !ended || idat.length === 0 || (header.colorType === 3 && !hasPalette)) return null

  const bitsPerPixel = (PNG_CHANNELS[header.colorType] as number) * header.depth
  const rawLength = pngRawLength(header.width, header.height, bitsPerPixel, header.interlace === 1)
  if (rawLength > idatBytes * DEFLATE_MAX_RATIO) return null

  return {
    bytes: join(kept, bytes),
    colorType: header.colorType,
    height: header.height,
    iccProfile,
    idat,
    rawLength,
    width: header.width,
  }
}

/**
 * Whether the IDAT payload is a complete, valid zlib stream that inflates to
 * exactly `rawLength` bytes. A stream that is cut short or corrupt makes
 * pdf-lib's own inflate spin, so this runs the platform's decoder first; it
 * stops reading as soon as the output passes `rawLength`.
 */
export const pngDataInflates = async (info: PngInfo): Promise<boolean> =>
  (await inflate(info.idat, info.rawLength)) === info.rawLength

/**
 * The PNG's ICC profile, inflated and checked, when it can describe the RGB
 * pdf-lib writes (an RGB profile on an RGB or palette image). `null` otherwise.
 */
export const readPngProfile = async (info: PngInfo): Promise<Uint8Array | null> => {
  if (info.iccProfile === null || info.colorType === 0 || info.colorType === 4) return null
  const chunks: Array<Uint8Array> = []
  const length = await inflate([info.iccProfile], ICC_MAX_BYTES, (chunk) => chunks.push(chunk))
  if (length === null) return null
  const profile = new Uint8Array(length)
  let at = 0
  for (const chunk of chunks) {
    profile.set(chunk, at)
    at += chunk.length
  }
  return isUsableIccProfile(profile, 3) ? profile : null
}

// ─── JPEG ─────────────────────────────────────────────────────────────────────

// Baseline, extended sequential and progressive Huffman DCT: what browsers
// decode and what the PDF DCTDecode filter reads.
const JPEG_SOF = [0xc0, 0xc1, 0xc2]
// Markers pdf-lib's header walk would mistake for the frame header.
const JPEG_DECOY = [0xc8, 0xcc]
const JPEG_STANDALONE = (m: number): boolean => m === 0x01 || (m >= 0xd0 && m <= 0xd8)

/** The orientation held in an Exif APP1 payload (after the `Exif\0\0` signature), or 1. */
const readExifOrientation = (b: Uint8Array, tiff: number, end: number): ExifOrientation => {
  if (tiff + 8 > end) return 1
  const little = matches(b, tiff, 'II')
  if (!little && !matches(b, tiff, 'MM')) return 1
  const u16 = (at: number) => (little ? (b[at] as number) | ((b[at + 1] as number) << 8) : u16be(b, at))
  const u32 = (at: number) =>
    little
      ? ((b[at] as number) | ((b[at + 1] as number) << 8) | ((b[at + 2] as number) << 16)) +
        (b[at + 3] as number) * 0x1000000
      : u32be(b, at)
  if (u16(tiff + 2) !== 42) return 1
  const ifd = tiff + u32(tiff + 4)
  if (ifd + 2 > end) return 1
  const count = u16(ifd)
  for (let i = 0; i < count; i++) {
    const entry = ifd + 2 + i * 12
    if (entry + 12 > end) return 1
    if (u16(entry) === 0x0112) {
      // SHORT, one value, held in the entry itself
      const value = u16(entry + 8)
      return u16(entry + 2) === 3 && u32(entry + 4) === 1 && value >= 1 && value <= 8 ? (value as ExifOrientation) : 1
    }
  }
  return 1
}

/** The ICC profile held in APP2 `ICC_PROFILE` chunks, joined in order, or null when incomplete. */
const joinIccChunks = (chunks: Map<number, Uint8Array>, count: number): Uint8Array | null => {
  if (count === 0 || chunks.size !== count) return null
  const parts: Array<Uint8Array> = []
  let length = 0
  for (let seq = 1; seq <= count; seq++) {
    const part = chunks.get(seq)
    if (!part) return null
    parts.push(part)
    length += part.length
  }
  const profile = new Uint8Array(length)
  let at = 0
  for (const part of parts) {
    profile.set(part, at)
    at += part.length
  }
  return profile
}

/**
 * Read a JPEG's header: the frame (size, components), the Exif orientation and
 * the ICC profile, and at least one byte of scan data behind the scan header.
 * `bytes` is the file with `0xFF` fill bytes dropped from the header segments —
 * pdf-lib's walk reads a fill byte as the start of the next marker — and is
 * the file itself when there were none. Entropy-coded data is never touched.
 *
 * Returns `null` for a file that is not a JPEG pdf-lib could embed. Whether the
 * scan data actually decodes is for the browser to say.
 */
export const readJpeg = (bytes: Uint8Array): JpegInfo | null => {
  const n = bytes.length
  if (n < 4 || bytes[0] !== 0xff || bytes[1] !== 0xd8) return null

  let frame: { components: number; height: number; width: number } | null = null
  let orientation: ExifOrientation = 1
  let sawExif = false
  const iccChunks = new Map<number, Uint8Array>()
  let iccCount = 0
  let iccBroken = false
  // Header segments with their fill bytes dropped; null while nothing was dropped.
  const kept: Array<Uint8Array> = [bytes.subarray(0, 2)]
  let dropped = false
  let scanStart = -1

  let pos = 2
  while (pos < n) {
    // Fill bytes: any number of 0xFF may precede a marker's own 0xFF.
    const markerAt = pos
    while (pos < n && bytes[pos] === 0xff && bytes[pos + 1] === 0xff) pos++
    if (pos + 1 >= n || bytes[pos] !== 0xff) return null
    if (pos !== markerAt) dropped = true
    const marker = bytes[pos + 1] as number
    if (marker === 0x00 || marker === 0xff) return null

    if (JPEG_STANDALONE(marker)) {
      if (marker === 0xd8) return null
      kept.push(bytes.subarray(pos, pos + 2))
      pos += 2
      continue
    }
    if (marker === 0xd9 || JPEG_DECOY.includes(marker)) return null
    if (pos + 4 > n) return null
    const length = u16be(bytes, pos + 2)
    const end = pos + 2 + length
    if (length < 2 || end > n) return null
    const payload = pos + 4

    if (marker === 0xda) {
      if (frame === null) return null
      kept.push(bytes.subarray(pos, end))
      scanStart = end
      break
    }

    if (JPEG_SOF.includes(marker)) {
      if (frame !== null) return null
      const components = bytes[payload + 5] as number
      const height = u16be(bytes, payload + 1)
      const width = u16be(bytes, payload + 3)
      if (
        bytes[payload] !== 8 ||
        width < 1 ||
        height < 1 ||
        ![1, 3, 4].includes(components) ||
        length !== 8 + 3 * components
      ) {
        return null
      }
      frame = { components, height, width }
    } else if (marker === 0xe1 && !sawExif && matches(bytes, payload, 'Exif\0\0')) {
      sawExif = true
      orientation = readExifOrientation(bytes, payload + 6, end)
    } else if (marker === 0xe2 && matches(bytes, payload, 'ICC_PROFILE\0') && end - payload >= 14) {
      const seq = bytes[payload + 12] as number
      const count = bytes[payload + 13] as number
      if (seq === 0 || iccChunks.has(seq) || (iccCount !== 0 && iccCount !== count)) iccBroken = true
      iccCount = count
      iccChunks.set(seq, bytes.subarray(payload + 14, end))
    }
    kept.push(bytes.subarray(pos, end))
    pos = end
  }

  if (frame === null || scanStart < 0) return null
  // Scan data: at least one byte that is not just the closing EOI.
  const tail = n - scanStart
  if (tail - (bytes[n - 2] === 0xff && bytes[n - 1] === 0xd9 ? 2 : 0) < 1) return null

  let out = bytes
  if (dropped) {
    const headerLength = kept.reduce((sum, part) => sum + part.length, 0)
    out = new Uint8Array(headerLength + tail)
    let at = 0
    for (const part of kept) {
      out.set(part, at)
      at += part.length
    }
    out.set(bytes.subarray(scanStart), at)
  }

  return {
    bytes: out,
    components: frame.components,
    height: frame.height,
    iccProfile: iccBroken ? null : joinIccChunks(iccChunks, iccCount),
    orientation,
    width: frame.width,
  }
}
