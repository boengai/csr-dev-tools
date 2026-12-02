import { inflateSync } from 'node:zlib'

import { describe, expect, it } from 'vitest'

import { generateQrCodeDataUrl, generateQrCodeSvgString } from '@/wasm/qrcode'

/** Decode the 8-bit RGB PNG the wasm encoder emits into its side length and a per-pixel "is dark" reader. */
const decodePng = (dataUrl: string) => {
  const png = Buffer.from(dataUrl.replace('data:image/png;base64,', ''), 'base64')
  const side = png.readUInt32BE(16)
  const idatLength = png.readUInt32BE(33)
  const raw = inflateSync(png.subarray(41, 41 + idatLength))
  const stride = 1 + side * 3
  return { isDark: (x: number, y: number) => raw[y * stride + 1 + x * 3] === 0, side }
}

describe('qr-code', () => {
  describe('generateQrCodeDataUrl', () => {
    it('returns a data URL for valid text', async () => {
      const result = await generateQrCodeDataUrl('hello')
      expect(result).toMatch(/^data:image\/png;base64,/)
    }, 15_000)

    it('respects size option', async () => {
      const result = await generateQrCodeDataUrl('hello', { size: 128 })
      expect(result).toMatch(/^data:image\/png;base64,/)
    })

    it('keeps the quiet zone a whole number of modules wide when modules are larger than 1px', async () => {
      // 'hello' is a 21-module code; the wasm adds a 2-module margin each side.
      // 25 modules (21 + 2 * 2 margin) * 4px = 100px => 4px/module, so the borders must be 8px, not 5px.
      const { isDark, side } = decodePng(await generateQrCodeDataUrl('hello', { size: 100 }))
      expect(side).toBe(100)
      // The top-left finder pattern's first row is dark from its first module, so the
      // first dark pixel along y = 8 (the code's first pixel row) is the left border width.
      const firstDark = (at: (i: number) => boolean) => Array.from({ length: side }, (_, i) => i).find(at)
      expect(firstDark((x) => isDark(x, 8))).toBe(8)
      expect(firstDark((y) => isDark(8, y))).toBe(8)
    })

    it('throws for empty text', async () => {
      await expect(generateQrCodeDataUrl('')).rejects.toThrow()
    })

    it('produces different output for different error correction levels', async () => {
      const low = await generateQrCodeDataUrl('hello', { errorCorrectionLevel: 'L' })
      const high = await generateQrCodeDataUrl('hello', { errorCorrectionLevel: 'H' })
      expect(low).not.toBe(high)
    }, 15_000)
  })

  describe('generateQrCodeSvgString', () => {
    it('returns an SVG string', async () => {
      const result = await generateQrCodeSvgString('hello')
      expect(result).toContain('<svg')
      expect(result).toContain('</svg>')
    })
  })
})
