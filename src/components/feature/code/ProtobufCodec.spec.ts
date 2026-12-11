import { beforeEach, describe, expect, it, vi } from 'vitest'

/**
 * Cross-direction isolation invariant spec for ProtobufCodec.
 *
 * Verifies that `direction="encode"` calls encodeProtobuf (never decodeProtobuf)
 * and that `direction="decode"` calls decodeProtobuf (never encodeProtobuf).
 *
 * Uses vi.mock on '@/wasm/parsers' so no real WASM binary is needed.
 * vi.mock is hoisted by Vitest at the module boundary regardless of source order,
 * so these imports are safe at the top.
 */
import * as parsers from '@/wasm/parsers'

import { DIRECTION_PROFILES } from './ProtobufCodec'

// Mock the wasm parsers module. Each function is a spy so we can assert
// which one was invoked per direction.
vi.mock('@/wasm/parsers', () => ({
  encodeProtobuf: vi.fn(),
  decodeProtobuf: vi.fn(),
  detectProtobufFormat: vi.fn(),
  parseProtobufSchema: vi.fn(),
  generateSampleJson: vi.fn(),
  // Imported by parse-error-narrators (transitively via the @/utils barrel).
  // ProtobufCodec doesn't call them, but the mock must define them so the
  // narrator registry can read the references at module-load.
  getTomlParseError: vi.fn(),
  getXmlParseError: vi.fn(),
  getYamlParseError: vi.fn(),
}))

const DUMMY_INPUT = {
  schema: 'syntax = "proto3"; message Foo { string bar = 1; }',
  msgType: 'Foo',
  source: '{"bar":"hello"}',
  format: 'base64' as const,
}

describe('ProtobufCodec direction-profile isolation', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  describe('encode profile', () => {
    it('calls encodeProtobuf when computeFn is invoked', async () => {
      const mockEncode = vi.mocked(parsers.encodeProtobuf)
      mockEncode.mockResolvedValueOnce({ success: true, output: 'dGVzdA==' })

      await DIRECTION_PROFILES.encode.computeFn(DUMMY_INPUT)

      expect(mockEncode).toHaveBeenCalledOnce()
      expect(mockEncode).toHaveBeenCalledWith(
        DUMMY_INPUT.schema,
        DUMMY_INPUT.msgType,
        DUMMY_INPUT.source,
        DUMMY_INPUT.format,
      )
    })

    it('never calls decodeProtobuf when encoding', async () => {
      const mockEncode = vi.mocked(parsers.encodeProtobuf)
      const mockDecode = vi.mocked(parsers.decodeProtobuf)
      mockEncode.mockResolvedValueOnce({ success: true, output: 'dGVzdA==' })

      await DIRECTION_PROFILES.encode.computeFn(DUMMY_INPUT)

      expect(mockDecode).not.toHaveBeenCalled()
    })

    it('throws when encodeProtobuf returns success: false', async () => {
      vi.mocked(parsers.encodeProtobuf).mockResolvedValueOnce({
        success: false,
        error: 'schema error',
      })

      await expect(DIRECTION_PROFILES.encode.computeFn(DUMMY_INPUT)).rejects.toThrow('schema error')
    })

    it('has the correct defaultErrorMsg', () => {
      expect(DIRECTION_PROFILES.encode.defaultErrorMsg).toBe('Failed to encode protobuf')
    })
  })

  describe('decode profile', () => {
    it('calls decodeProtobuf when computeFn is invoked', async () => {
      const mockDecode = vi.mocked(parsers.decodeProtobuf)
      mockDecode.mockResolvedValueOnce({ success: true, output: '{"bar":"hello"}' })

      await DIRECTION_PROFILES.decode.computeFn(DUMMY_INPUT)

      expect(mockDecode).toHaveBeenCalledOnce()
      expect(mockDecode).toHaveBeenCalledWith(
        DUMMY_INPUT.schema,
        DUMMY_INPUT.msgType,
        DUMMY_INPUT.source,
        DUMMY_INPUT.format,
      )
    })

    it('never calls encodeProtobuf when decoding', async () => {
      const mockEncode = vi.mocked(parsers.encodeProtobuf)
      const mockDecode = vi.mocked(parsers.decodeProtobuf)
      mockDecode.mockResolvedValueOnce({ success: true, output: '{"bar":"hello"}' })

      await DIRECTION_PROFILES.decode.computeFn(DUMMY_INPUT)

      expect(mockEncode).not.toHaveBeenCalled()
    })

    it('throws when decodeProtobuf returns success: false', async () => {
      vi.mocked(parsers.decodeProtobuf).mockResolvedValueOnce({
        success: false,
        error: 'decode error',
      })

      await expect(DIRECTION_PROFILES.decode.computeFn(DUMMY_INPUT)).rejects.toThrow('decode error')
    })

    it('has the correct defaultErrorMsg', () => {
      expect(DIRECTION_PROFILES.decode.defaultErrorMsg).toBe('Failed to decode protobuf')
    })
  })

  describe('download profile', () => {
    it('encode download: binary format emits .pb with octet-stream', () => {
      const result = 'binarydata'
      const { filename, blob } = DIRECTION_PROFILES.encode.download.build(result, 'MyMessage', 'binary')
      expect(filename).toMatch(/^encoded_MyMessage_\d+\.pb$/)
      expect(blob.type).toBe('application/octet-stream')
    })

    it('encode download: non-binary format emits .pb.txt with text/plain', () => {
      const result = 'dGVzdA=='
      const { filename, blob } = DIRECTION_PROFILES.encode.download.build(result, 'MyMessage', 'base64')
      expect(filename).toMatch(/^encoded_MyMessage_\d+\.pb\.txt$/)
      expect(blob.type).toBe('text/plain')
    })

    it('decode download: always emits .json with application/json', () => {
      const result = '{"bar":"hello"}'
      const { filename, blob } = DIRECTION_PROFILES.decode.download.build(result, 'MyMessage', 'base64')
      expect(filename).toMatch(/^decoded_MyMessage_\d+\.json$/)
      expect(blob.type).toBe('application/json')
    })
  })

  describe('upload reader', () => {
    it('encode upload reads the file text and leaves the format and notice alone', async () => {
      const content = '{"bar":"hello"}'
      const file = new File([content], 'input.json', { type: 'application/json' })

      const read = await DIRECTION_PROFILES.encode.upload.read(file)

      expect(read).toEqual({ source: content })
    })

    it('decode upload of a .txt file detects the format and says so', async () => {
      vi.mocked(parsers.detectProtobufFormat).mockResolvedValueOnce('hex')
      const file = new File(['0a05'], 'payload.pb.txt')

      const read = await DIRECTION_PROFILES.decode.upload.read(file)

      expect(parsers.detectProtobufFormat).toHaveBeenCalledWith('0a05')
      expect(read).toEqual({ format: 'hex', notice: 'Auto-detected format: hex', source: '0a05' })
    })

    it('decode upload of a .protobuf file keeps the detection', async () => {
      vi.mocked(parsers.detectProtobufFormat).mockResolvedValueOnce('base64')
      const file = new File(['CgVoZWxsbw=='], 'payload.protobuf')

      const read = await DIRECTION_PROFILES.decode.upload.read(file)

      expect(read.format).toBe('base64')
      expect(read.source).toBe('CgVoZWxsbw==')
    })

    it('decode upload: a text detected as binary gives the latin1-encoded raw bytes', async () => {
      vi.mocked(parsers.detectProtobufFormat).mockResolvedValueOnce('binary')
      const bytes = new Uint8Array([0x0a, 0x05, 0x68, 0x65, 0x6c, 0x6c, 0x6f, 0xff])
      const file = new File([bytes], 'payload.txt')

      const read = await DIRECTION_PROFILES.decode.upload.read(file)

      expect(read.format).toBe('binary')
      expect(read.source).toHaveLength(bytes.length)
      for (let i = 0; i < bytes.length; i++) {
        expect(read.source.charCodeAt(i)).toBe(bytes[i])
      }
    })

    it.each(['payload.pb', 'payload.bin', 'PAYLOAD.PB', '.pb', 'a.b.bin'])(
      'decode upload of %s is binary without any detection',
      async (name) => {
        // bytes that look like hex text: the tool itself downloads binary as .pb
        vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('hex')
        const file = new File(['0801'], name)

        const read = await DIRECTION_PROFILES.decode.upload.read(file)

        expect(parsers.detectProtobufFormat).not.toHaveBeenCalled()
        expect(read.format).toBe('binary')
        expect(read.source).toBe('0801')
        expect(read.notice).not.toMatch(/Auto-detected/)
      },
    )

    it('decode upload: the binary bytes of a .pb file keep every value', async () => {
      const bytes = new Uint8Array([0x00, 0x20, 0x20, 0x7f, 0x80, 0xff])
      const read = await DIRECTION_PROFILES.decode.upload.read(new File([bytes], 'payload.pb'))
      expect([...read.source].map((c) => c.charCodeAt(0))).toEqual([...bytes])
    })

    it('decode upload: a .pb file that starts with a UTF-8 BOM is text, so it is detected', async () => {
      vi.mocked(parsers.detectProtobufFormat).mockResolvedValueOnce('hex')
      const file = new File([new Uint8Array([0xef, 0xbb, 0xbf]), '0801'], 'payload.pb')

      const read = await DIRECTION_PROFILES.decode.upload.read(file)

      expect(read).toEqual({ format: 'hex', notice: 'Auto-detected format: hex', source: '0801' })
    })

    it('a name that only contains pb or bin is not a binary file', async () => {
      vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('hex')
      for (const name of ['payload.pb.txt', 'bin', 'pb', 'payload.pbx']) {
        const read = await DIRECTION_PROFILES.decode.upload.read(new File(['0801'], name))
        expect(read.format).toBe('hex')
      }
    })
  })

  describe('empty source', () => {
    it('encode: JSON of whitespace is empty whatever the output format', () => {
      for (const format of ['base64', 'binary', 'hex'] as const) {
        expect(DIRECTION_PROFILES.encode.isSourceEmpty('  \n', format)).toBe(true)
        expect(DIRECTION_PROFILES.encode.isSourceEmpty('{}', format)).toBe(false)
      }
    })

    it('decode: only the empty string is empty for binary', () => {
      expect(DIRECTION_PROFILES.decode.isSourceEmpty('', 'binary')).toBe(true)
      expect(DIRECTION_PROFILES.decode.isSourceEmpty('  ', 'binary')).toBe(false)
      expect(DIRECTION_PROFILES.decode.isSourceEmpty('\n', 'binary')).toBe(false)
    })

    it('decode: hex and base64 keep the trim', () => {
      for (const format of ['base64', 'hex'] as const) {
        expect(DIRECTION_PROFILES.decode.isSourceEmpty('', format)).toBe(true)
        expect(DIRECTION_PROFILES.decode.isSourceEmpty(' \n ', format)).toBe(true)
        expect(DIRECTION_PROFILES.decode.isSourceEmpty('0a', format)).toBe(false)
      }
    })
  })

  describe('zero-byte download', () => {
    it('builds a zero-byte .pb for binary and an empty text file for hex and base64', () => {
      const binary = DIRECTION_PROFILES.encode.download.build('', 'M', 'binary')
      expect(binary.blob.size).toBe(0)
      expect(binary.filename).toMatch(/\.pb$/)
      for (const format of ['hex', 'base64'] as const) {
        const text = DIRECTION_PROFILES.encode.download.build('', 'M', format)
        expect(text.blob.size).toBe(0)
        expect(text.filename).toMatch(/\.pb\.txt$/)
      }
    })
  })
})
