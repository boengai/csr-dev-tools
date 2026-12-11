/**
 * @vitest-environment jsdom
 */
import { act, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { useToast } from '@/hooks'
import type { ProtobufParseResult } from '@/types'
import { downloadBlob } from '@/utils'
import * as parsers from '@/wasm/parsers'

import { ProtobufCodec } from './ProtobufCodec'

vi.mock('@/wasm/parsers', () => ({
  decodeProtobuf: vi.fn(),
  detectProtobufFormat: vi.fn(),
  encodeProtobuf: vi.fn(),
  generateSampleJson: vi.fn(),
  getTomlParseError: vi.fn(),
  getXmlParseError: vi.fn(),
  getYamlParseError: vi.fn(),
  parseProtobufSchema: vi.fn(),
}))

vi.mock('@/utils', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/utils')>()),
  downloadBlob: vi.fn(),
}))

// CodeMirror and Radix Select don't drive well in jsdom — swap them for
// native elements that honour the same value/onChange contract.
vi.mock('@/components/common', async (importOriginal) => {
  const actual = await importOriginal<typeof import('@/components/common')>()
  return {
    ...actual,
    CodeInput: ({
      'aria-label': ariaLabel,
      onChange,
      value,
    }: {
      'aria-label'?: string
      onChange: (v: string) => void
      value: string
    }) => <textarea aria-label={ariaLabel} onChange={(e) => onChange(e.target.value)} value={value} />,
    SelectInput: ({
      name,
      onChange,
      options,
      value,
    }: {
      name: string
      onChange: (v: string) => void
      options: Array<{ label: string; value: string }>
      value: string
    }) => (
      <select aria-label={name} onChange={(e) => onChange(e.target.value)} value={value}>
        <option value="">none</option>
        {options.map((o) => (
          <option key={o.value} value={o.value}>
            {o.label}
          </option>
        ))}
      </select>
    ),
  }
})

const SCHEMA_AB = 'message A { string x = 1; }\nmessage B { string y = 1; }'
const SCHEMA_ABC = `${SCHEMA_AB}\nmessage C { string z = 1; }`

const STORAGE_KEY = 'csr-dev-tools-protobuf-codec-input'

const store = (patch: Record<string, string>) => {
  localStorage.setItem(
    STORAGE_KEY,
    JSON.stringify({
      decodeFormat: 'base64',
      decodeSource: '',
      encodeFormat: 'base64',
      encodeSource: '{"y":"hi"}',
      schema: SCHEMA_AB,
      ...patch,
    }),
  )
}

const persisted = () => JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}') as Record<string, string>
const toastLabels = () => useToast.getState().items.map((item) => String(item.label))
const copyButton = () => screen.getByRole('button', { name: 'Copy result to clipboard' })
const encodeDownload = () => screen.getByRole('button', { name: 'Download encoded result' })
const decodeDownload = () => screen.getByRole('button', { name: 'Download decoded JSON' })
const sourceField = () => document.querySelector<HTMLTextAreaElement>('textarea[name="dialog-source"]')!
const uploadInput = (name: 'upload-json' | 'upload-pb') =>
  document.querySelector<HTMLInputElement>(`input[name="${name}"]`)!

/** A file whose read waits until the test lets it finish (or fail). */
const slowFile = (name: string, content: string | Uint8Array) => {
  const bytes = typeof content === 'string' ? new TextEncoder().encode(content) : content
  const text = new TextDecoder().decode(bytes)
  const file = new File([text], name)
  let release = () => {}
  let fail = (_error: Error) => {}
  const gate = new Promise<void>((resolve, reject) => {
    release = resolve
    fail = reject
  })
  Object.defineProperty(file, 'arrayBuffer', {
    value: async () => {
      await gate
      const buffer = new ArrayBuffer(bytes.length)
      new Uint8Array(buffer).set(bytes)
      return buffer
    },
  })
  Object.defineProperty(file, 'text', {
    value: async () => {
      await gate
      return text
    },
  })
  return { fail, file, release }
}

const readyFile = (name: string, content: string | Uint8Array) => {
  const slow = slowFile(name, content)
  slow.release()
  return slow.file
}

const upload = async (input: HTMLInputElement, file: File) => {
  await act(async () => {
    fireEvent.change(input, { target: { files: [file] } })
  })
}

/** A schema edit takes two renders to land: the parse, then the re-run it triggers. */
const flushSchemaEdit = async () => {
  await flush()
  await flush()
}

const openDialog = async (direction: 'Decode' | 'Encode') => {
  render(<ProtobufCodec />)
  await flush()
  fireEvent.click(screen.getByRole('button', { name: direction }))
  await flush()
}

const flush = async () => {
  await act(async () => {
    // Each pipeline hop awaits a dynamic import, so alternate timers and
    // import settling until the chain quiesces.
    for (let i = 0; i < 4; i++) {
      await vi.runAllTimersAsync()
      await vi.dynamicImportSettled()
    }
  })
}

beforeEach(() => {
  localStorage.clear()
  vi.useFakeTimers()
  vi.mocked(parsers.parseProtobufSchema).mockImplementation(async (schema: string): Promise<ProtobufParseResult> => ({
    schema: {
      enums: [],
      package: '',
      syntax: 'proto3',
      messages: [...schema.matchAll(/message (\w+)/g)].map(([, name = '']) => ({
        fields: [],
        fullName: name,
        name,
        nestedEnums: [],
        nestedMessages: [],
        oneofs: [],
      })),
    },
    success: true,
  }))
  vi.mocked(parsers.encodeProtobuf).mockImplementation(async (_schema, msgType) => ({
    output: `encoded:${msgType}`,
    success: true,
  }))
  vi.mocked(parsers.decodeProtobuf).mockImplementation(async (_schema, msgType, source, format) => ({
    output: `decoded:${msgType}:${format}:${source}`,
    success: true,
  }))
  useToast.setState({ items: [] })
  localStorage.setItem(
    'csr-dev-tools-protobuf-codec-input',
    JSON.stringify({
      decodeFormat: 'base64',
      decodeSource: '',
      encodeFormat: 'base64',
      encodeSource: '{"y":"hi"}',
      schema: SCHEMA_AB,
    }),
  )
})

afterEach(() => {
  vi.useRealTimers()
  vi.clearAllMocks()
})

describe('ProtobufCodec — schema edits', () => {
  it('clears the stale output when the schema stops yielding message types', async () => {
    render(<ProtobufCodec />)
    await flush()
    fireEvent.click(screen.getByRole('button', { name: 'Encode' }))
    await flush()
    await vi.waitFor(() => expect(screen.getAllByText('encoded:A').length).toBeGreaterThan(0))

    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: 'syntax = "proto3";' } })
    await flush()

    await vi.waitFor(() => expect(screen.queryAllByText('encoded:A')).toHaveLength(0))
  })

  it('keeps the selected message type and re-encodes with the new schema', async () => {
    render(<ProtobufCodec />)
    await flush()
    fireEvent.click(screen.getByRole('button', { name: 'Encode' }))
    await flush()

    fireEvent.change(screen.getByLabelText('message-type-select'), { target: { value: 'B' } })
    await flush()
    await vi.waitFor(() =>
      expect(vi.mocked(parsers.encodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'B', '{"y":"hi"}', 'base64'),
    )

    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: SCHEMA_ABC } })
    await flush()

    expect(screen.getByLabelText('message-type-select')).toHaveValue('B')
    await vi.waitFor(() =>
      expect(vi.mocked(parsers.encodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_ABC, 'B', '{"y":"hi"}', 'base64'),
    )
  })

  it('falls back to the first message type when the selected one disappears', async () => {
    render(<ProtobufCodec />)
    await flush()
    fireEvent.click(screen.getByRole('button', { name: 'Encode' }))
    await flush()

    fireEvent.change(screen.getByLabelText('message-type-select'), { target: { value: 'B' } })
    await flush()

    const schemaA = 'message A { string x = 1; }'
    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: schemaA } })
    await flush()

    expect(screen.getByLabelText('message-type-select')).toHaveValue('A')
    await vi.waitFor(() =>
      expect(vi.mocked(parsers.encodeProtobuf)).toHaveBeenLastCalledWith(schemaA, 'A', '{"y":"hi"}', 'base64'),
    )
  })
})

describe('ProtobufCodec — uploading to Decode', () => {
  it('reads a .pb file as binary without guessing, and Hex still recovers a hex text file', async () => {
    // the tool downloads binary as .pb, so a .pb whose bytes happen to look like hex is still binary
    vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('hex')
    store({ decodeFormat: 'base64' })
    await openDialog('Decode')

    await upload(uploadInput('upload-pb'), readyFile('payload.pb', '0801'))
    await flush()

    expect(parsers.detectProtobufFormat).not.toHaveBeenCalled()
    expect(screen.getByRole('radio', { name: 'Binary' })).toBeChecked()
    expect(sourceField()).toHaveValue('0801')
    expect(vi.mocked(parsers.decodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'A', '0801', 'binary')
    expect(toastLabels().some((label) => label.includes('Auto-detected'))).toBe(false)

    // the source text is the same either way, so a user whose .pb holds hex text picks Hex
    fireEvent.click(screen.getByRole('radio', { name: 'Hex' }))
    await flush()
    expect(vi.mocked(parsers.decodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'A', '0801', 'hex')
    expect(screen.getAllByText('decoded:A:hex:0801').length).toBeGreaterThan(0)
  })

  it('reads a .bin file as binary too, and the bytes survive as latin1 characters', async () => {
    vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('base64')
    await openDialog('Decode')

    await upload(uploadInput('upload-pb'), readyFile('payload.BIN', new Uint8Array([0x20, 0x20, 0xff])))
    await flush()

    expect(parsers.detectProtobufFormat).not.toHaveBeenCalled()
    expect(vi.mocked(parsers.decodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'A', '  \u00ff', 'binary')
  })

  it('keeps the detection for .txt and .protobuf files and says so', async () => {
    vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('hex')
    await openDialog('Decode')

    await upload(uploadInput('upload-pb'), readyFile('payload.pb.txt', '0801'))
    await flush()

    expect(parsers.detectProtobufFormat).toHaveBeenCalledWith('0801')
    expect(screen.getByRole('radio', { name: 'Hex' })).toBeChecked()
    expect(toastLabels()).toContain('Auto-detected format: hex')

    vi.mocked(parsers.detectProtobufFormat).mockResolvedValue('base64')
    await upload(uploadInput('upload-pb'), readyFile('payload.protobuf', 'CAE='))
    await flush()
    expect(screen.getByRole('radio', { name: 'Base64' })).toBeChecked()
    expect(toastLabels()).toContain('Auto-detected format: base64')
  })
})

describe('ProtobufCodec — a source of whitespace', () => {
  it('decodes a binary source of whitespace bytes: only the empty string is empty', async () => {
    store({ decodeFormat: 'binary', decodeSource: '  ' })
    await openDialog('Decode')

    expect(vi.mocked(parsers.decodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'A', '  ', 'binary')

    vi.mocked(parsers.decodeProtobuf).mockClear()
    fireEvent.change(sourceField(), { target: { value: '' } })
    await flush()
    expect(parsers.decodeProtobuf).not.toHaveBeenCalled()
  })

  it('keeps the trim for hex and base64 in the decode direction', async () => {
    store({ decodeFormat: 'hex', decodeSource: '  ' })
    await openDialog('Decode')
    expect(parsers.decodeProtobuf).not.toHaveBeenCalled()

    fireEvent.click(screen.getByRole('radio', { name: 'Base64' }))
    await flush()
    expect(parsers.decodeProtobuf).not.toHaveBeenCalled()
  })

  it('keeps the trim for the JSON of the encode direction, whatever the output format', async () => {
    // in the encode direction the format is the OUTPUT format: Binary must not switch the trim off
    store({ encodeFormat: 'binary', encodeSource: '   ' })
    await openDialog('Encode')
    expect(parsers.encodeProtobuf).not.toHaveBeenCalled()
  })
})

describe('ProtobufCodec — an empty encode result', () => {
  beforeEach(() => {
    vi.mocked(parsers.encodeProtobuf).mockResolvedValue({ output: '', success: true })
    store({ encodeSource: '{}' })
  })

  it('is a result: Download is enabled, the output says 0 bytes, Copy has nothing to copy', async () => {
    await openDialog('Encode')

    expect(encodeDownload()).toBeEnabled()
    expect(copyButton()).toBeDisabled()
    expect(screen.getByText('Empty message: 0 bytes')).toBeInTheDocument()
    expect(screen.queryByText(/Paste a \.proto schema/)).not.toBeInTheDocument()
  })

  it('downloads a zero-byte .pb for Binary and an empty text file for Hex and Base64', async () => {
    store({ encodeFormat: 'binary', encodeSource: '{}' })
    await openDialog('Encode')

    fireEvent.click(encodeDownload())
    const [blob, filename] = vi.mocked(downloadBlob).mock.calls.at(-1) ?? []
    expect(blob?.size).toBe(0)
    expect(filename).toMatch(/^encoded_A_\d+\.pb$/)

    fireEvent.click(screen.getByRole('radio', { name: 'Hex' }))
    await flush()
    expect(encodeDownload()).toBeEnabled()
    fireEvent.click(encodeDownload())
    const [textBlob, textName] = vi.mocked(downloadBlob).mock.calls.at(-1) ?? []
    expect(textBlob?.size).toBe(0)
    expect(textName).toMatch(/^encoded_A_\d+\.pb\.txt$/)
  })

  it('still shows the placeholder and a disabled Download when there is no result', async () => {
    store({ encodeSource: '' })
    await openDialog('Encode')

    expect(encodeDownload()).toBeDisabled()
    expect(copyButton()).toBeDisabled()
    expect(screen.getByText(/Paste a \.proto schema/)).toBeInTheDocument()
    expect(screen.queryByText('Empty message: 0 bytes')).not.toBeInTheDocument()
  })
})

describe('ProtobufCodec — a slow file read', () => {
  it('lets a later upload win over an earlier, slower one', async () => {
    await openDialog('Decode')
    const slow = slowFile('first.pb', 'first')
    const fast = readyFile('second.pb', 'second')

    await upload(uploadInput('upload-pb'), slow.file)
    await upload(uploadInput('upload-pb'), fast)
    await flush()
    expect(sourceField()).toHaveValue('second')

    slow.release()
    await flush()
    expect(sourceField()).toHaveValue('second')
    expect(persisted().decodeSource).toBe('second')
    expect(toastLabels().filter((label) => label.startsWith('Read'))).toHaveLength(1)
  })

  it('does not overwrite what the user typed while the file was being read', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'from the file')
    await upload(uploadInput('upload-pb'), slow.file)

    fireEvent.change(sourceField(), { target: { value: 'typed' } })
    slow.release()
    await flush()

    expect(sourceField()).toHaveValue('typed')
    expect(persisted().decodeSource).toBe('typed')
    expect(persisted().decodeFormat).toBe('base64')
    expect(toastLabels()).toEqual([])
  })

  it('does not toast the error of a stale read', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'x')
    await upload(uploadInput('upload-pb'), slow.file)

    fireEvent.change(sourceField(), { target: { value: 'typed' } })
    slow.fail(new Error('disk gone'))
    await flush()

    expect(toastLabels()).toEqual([])
  })

  it('still toasts the error of the current read', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'x')
    await upload(uploadInput('upload-pb'), slow.file)

    slow.fail(new Error('disk gone'))
    await flush()

    expect(toastLabels()).toEqual(['Failed to read file'])
  })

  it('cannot write into the persisted state once the dialog is closed', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'from the file')
    await upload(uploadInput('upload-pb'), slow.file)
    const before = localStorage.getItem(STORAGE_KEY)

    fireEvent.keyDown(document.body, { key: 'Escape' })
    await flush()
    expect(screen.queryByLabelText('Proto schema input')).not.toBeInTheDocument()

    slow.release()
    await flush()

    expect(localStorage.getItem(STORAGE_KEY)).toBe(before)
    expect(toastLabels()).toEqual([])
  })

  it('cannot write into the other direction after the dialog is reopened there', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'from the file')
    await upload(uploadInput('upload-pb'), slow.file)

    fireEvent.keyDown(document.body, { key: 'Escape' })
    await flush()
    fireEvent.click(screen.getByRole('button', { name: 'Encode' }))
    await flush()

    slow.release()
    await flush()

    expect(persisted().decodeSource).toBe('')
    expect(persisted().decodeFormat).toBe('base64')
    expect(persisted().encodeSource).toBe('{"y":"hi"}')
  })

  it('applies to the schema and message type the user has now, not the ones from when it started', async () => {
    await openDialog('Decode')
    const slow = slowFile('slow.pb', 'raw')
    await upload(uploadInput('upload-pb'), slow.file)

    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: SCHEMA_ABC } })
    await flush()
    fireEvent.change(screen.getByLabelText('message-type-select'), { target: { value: 'B' } })
    await flush()

    slow.release()
    await flush()

    expect(vi.mocked(parsers.decodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_ABC, 'B', 'raw', 'binary')
    expect(screen.getByLabelText('message-type-select')).toHaveValue('B')
    expect(persisted().schema).toBe(SCHEMA_ABC)
    expect(sourceField()).toHaveValue('raw')
  })

  it('keeps the output format the user picked in the encode direction while a JSON file is read', async () => {
    await openDialog('Encode')
    const slow = slowFile('in.json', '{"y":"file"}')
    await upload(uploadInput('upload-json'), slow.file)

    fireEvent.click(screen.getByRole('radio', { name: 'Hex' }))
    slow.release()
    await flush()

    expect(vi.mocked(parsers.encodeProtobuf)).toHaveBeenLastCalledWith(SCHEMA_AB, 'A', '{"y":"file"}', 'hex')
    expect(persisted().encodeFormat).toBe('hex')
  })
})

describe('ProtobufCodec — Copy and Download while the result may be out of date', () => {
  const settled = async () => {
    await openDialog('Encode')
    await vi.waitFor(() => expect(screen.getAllByText('encoded:A').length).toBeGreaterThan(0))
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  }

  it('disables both from an edit of the source until its result lands, with the output still shown', async () => {
    await settled()

    await act(async () => {
      fireEvent.change(screen.getByLabelText('JSON input'), { target: { value: '{"y":"hello"}' } })
    })
    expect(copyButton()).toBeDisabled()
    expect(encodeDownload()).toBeDisabled()
    expect(screen.getAllByText('encoded:A').length).toBeGreaterThan(0)

    await flush()
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('disables both from a schema edit, through the schema parse pause, until the new result lands', async () => {
    await settled()

    await act(async () => {
      fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: SCHEMA_ABC } })
      await vi.advanceTimersByTimeAsync(299)
    })
    // the parent has not parsed the schema yet: the codec's own pipeline is idle
    expect(copyButton()).toBeDisabled()
    expect(encodeDownload()).toBeDisabled()
    expect(screen.getAllByText('encoded:A').length).toBeGreaterThan(0)

    await flushSchemaEdit()
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('keeps both disabled when a format edit computes before the edited schema is parsed', async () => {
    await settled()

    // The new schema no longer has `A`, but the selection still says so until the parse lands.
    await act(async () => {
      fireEvent.change(screen.getByLabelText('Proto schema input'), {
        target: { value: 'message Z { string z = 1; }' },
      })
    })
    await act(async () => {
      fireEvent.click(screen.getByRole('radio', { name: 'Hex' }))
      await vi.advanceTimersByTimeAsync(100)
      await vi.dynamicImportSettled()
      await vi.advanceTimersByTimeAsync(100)
    })
    expect(parsers.encodeProtobuf).toHaveBeenLastCalledWith('message Z { string z = 1; }', 'A', '{"y":"hi"}', 'hex')
    expect(copyButton()).toBeDisabled()
    expect(encodeDownload()).toBeDisabled()

    await flushSchemaEdit()
    expect(screen.getAllByText('encoded:Z').length).toBeGreaterThan(0)
    expect(encodeDownload()).toBeEnabled()
  })

  it('disables both from a format edit and a message type edit until the result lands', async () => {
    await settled()

    await act(async () => {
      fireEvent.click(screen.getByRole('radio', { name: 'Hex' }))
    })
    expect(copyButton()).toBeDisabled()
    expect(encodeDownload()).toBeDisabled()
    await flush()
    expect(encodeDownload()).toBeEnabled()

    await act(async () => {
      fireEvent.change(screen.getByLabelText('message-type-select'), { target: { value: 'B' } })
    })
    expect(copyButton()).toBeDisabled()
    expect(encodeDownload()).toBeDisabled()
    expect(screen.getAllByText('encoded:A').length).toBeGreaterThan(0)
    await flush()
    expect(screen.getAllByText('encoded:B').length).toBeGreaterThan(0)
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('does not stay disabled after an edit that ended in an error', async () => {
    await settled()
    vi.mocked(parsers.encodeProtobuf).mockResolvedValueOnce({ error: 'bad json', success: false })

    fireEvent.change(screen.getByLabelText('JSON input'), { target: { value: '{' } })
    await flush()
    expect(encodeDownload()).toBeDisabled()

    fireEvent.change(screen.getByLabelText('JSON input'), { target: { value: '{"y":"fixed"}' } })
    await flush()
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('does not stay disabled after an edit that ended in the empty state', async () => {
    await settled()

    fireEvent.change(screen.getByLabelText('JSON input'), { target: { value: '' } })
    await flush()
    expect(encodeDownload()).toBeDisabled()

    fireEvent.change(screen.getByLabelText('JSON input'), { target: { value: '{"y":"again"}' } })
    await flush()
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('does not stay disabled after a schema edit that ended in a schema error', async () => {
    await settled()

    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: 'syntax = "proto3";' } })
    await flush()
    // no message type: the result row is gone with the result
    expect(screen.queryByRole('button', { name: 'Download encoded result' })).not.toBeInTheDocument()

    fireEvent.change(screen.getByLabelText('Proto schema input'), { target: { value: SCHEMA_ABC } })
    await flushSchemaEdit()
    expect(copyButton()).toBeEnabled()
    expect(encodeDownload()).toBeEnabled()
  })

  it('applies to the decode direction too', async () => {
    store({ decodeSource: 'CAE=' })
    await openDialog('Decode')
    expect(decodeDownload()).toBeEnabled()

    await act(async () => {
      fireEvent.change(sourceField(), { target: { value: 'CAI=' } })
    })
    expect(decodeDownload()).toBeDisabled()
    await flush()
    expect(decodeDownload()).toBeEnabled()
  })
})
