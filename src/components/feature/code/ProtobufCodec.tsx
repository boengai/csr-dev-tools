import { useCallback, useEffect, useState } from 'react'

import {
  Button,
  CodeInput,
  CodeOutput,
  CopyButton,
  DownloadIcon,
  FieldForm,
  Pane,
  SelectInput,
  SplitPanel,
  ToolStatus,
  UploadInput,
} from '@/components/common'
import { ToolDialogShell } from '@/components/common/dialog/ToolDialogShell'
import { TOOL_REGISTRY_MAP } from '@/constants'
import {
  useDownload,
  useInputLocalStorage,
  useLatestRef,
  useMountOnce,
  useStaleSafeAsync,
  useToast,
  useToolComputation,
} from '@/hooks'
import type {
  CodecInput,
  ContentProps,
  DirectionProfile,
  PersistedState,
  ProtobufCodecAction,
  ProtobufCodecOutput,
  ProtobufContentProps,
  ProtobufDirection,
  ProtobufDownloadButtonProps,
  SchemaParseOutput,
  ToolComponentProps,
  UploadRead,
} from '@/types'
import type { OutputFormat } from '@/types/utils/protobuf-codec'
import { detectProtobufFormat } from '@/wasm/parsers'

// ---------------------------------------------------------------------------
// Decode upload — the tool downloads binary as `.pb` and hex/base64 text as
// `.pb.txt`, so the extension decides: `.pb` / `.bin` are binary, anything else
// is detected from its text. The source text is the same either way, so a
// `.pb` that holds hex or base64 text is recovered by picking that format.
// ---------------------------------------------------------------------------

const BINARY_FILE = /\.(?:pb|bin)$/i

// No protobuf message starts with a UTF-8 BOM (0xEF would be a tag of wire type
// 7, which does not exist), so a file that does is text whatever its name is.
const startsWithBom = (bytes: Uint8Array) => bytes[0] === 0xef && bytes[1] === 0xbb && bytes[2] === 0xbf

const readDecodeUpload = async (file: File): Promise<UploadRead> => {
  const bytes = new Uint8Array(await file.arrayBuffer())
  // latin1 string (preserves all byte values, unlike UTF-8)
  let raw = ''
  for (const byte of bytes) {
    raw += String.fromCharCode(byte)
  }
  if (BINARY_FILE.test(file.name) && !startsWithBom(bytes)) {
    return {
      format: 'binary',
      notice: 'Read as binary. Pick Hex or Base64 if the file holds that text.',
      source: raw,
    }
  }
  const text = new TextDecoder().decode(bytes)
  const detected = await detectProtobufFormat(text)
  return {
    format: detected,
    notice: `Auto-detected format: ${detected}`,
    source: detected === 'binary' ? raw : text,
  }
}

// ---------------------------------------------------------------------------
// Direction profiles — static lookup table, defined once at module load.
// Exported for tests; not part of the component's public API.
// ---------------------------------------------------------------------------

export const DIRECTION_PROFILES: Record<ProtobufDirection, DirectionProfile> = {
  encode: {
    computeFn: async ({ schema, msgType, source, format }) => {
      const { encodeProtobuf } = await import('@/wasm/parsers')
      const result = await encodeProtobuf(schema, msgType, source, format)
      if (result.success) return result.output
      throw new Error(result.error)
    },
    defaultErrorMsg: 'Failed to encode protobuf',
    upload: {
      accept: '.json,application/json',
      buttonLabel: 'Upload JSON',
      read: async (file) => ({ source: await file.text() }),
    },
    sourceInput: {
      kind: 'code',
      placeholder: '{"name": "Alice", "age": 30}',
    },
    formatRadio: { placement: 'belowDivider', label: '' },
    // `format` is the OUTPUT format here: the source is JSON whatever it is.
    isSourceEmpty: (source) => !source.trim(),
    download: {
      build: (result, msgType, format) => {
        const timestamp = Date.now()
        const safeName = msgType.replace(/[^a-zA-Z0-9-_]/g, '_')
        if (format === 'binary') {
          const bytes = new Uint8Array(result.length)
          for (let i = 0; i < result.length; i++) {
            bytes[i] = result.charCodeAt(i) & 0xff
          }
          return {
            blob: new Blob([bytes], { type: 'application/octet-stream' }),
            filename: `encoded_${safeName}_${timestamp}.pb`,
          }
        }
        return {
          blob: new Blob([result], { type: 'text/plain' }),
          filename: `encoded_${safeName}_${timestamp}.pb.txt`,
        }
      },
      ariaLabel: 'Download encoded result',
    },
    resultPlaceholder: 'Paste a .proto schema, pick a message type and enter JSON to encode it',
  },

  decode: {
    computeFn: async ({ schema, msgType, source, format }) => {
      const { decodeProtobuf } = await import('@/wasm/parsers')
      const result = await decodeProtobuf(schema, msgType, source, format)
      if (result.success) return result.output
      throw new Error(result.error)
    },
    defaultErrorMsg: 'Failed to decode protobuf',
    upload: {
      accept: '.pb,.bin,.txt,.protobuf',
      buttonLabel: 'Upload .pb',
      read: readDecodeUpload,
    },
    sourceInput: {
      kind: 'textarea',
      placeholder: 'Paste encoded protobuf data...',
    },
    formatRadio: { placement: 'toolbar', label: 'Input Format' },
    // Binary bytes may all be whitespace (`0x20`), so only the empty string is empty there.
    isSourceEmpty: (source, format) => (format === 'binary' ? source === '' : !source.trim()),
    download: {
      build: (result, msgType, _format) => {
        const timestamp = Date.now()
        const safeName = msgType.replace(/[^a-zA-Z0-9-_]/g, '_')
        return {
          blob: new Blob([result], { type: 'application/json' }),
          filename: `decoded_${safeName}_${timestamp}.json`,
        }
      },
      ariaLabel: 'Download decoded JSON',
    },
    resultPlaceholder: 'Paste a .proto schema, pick a message type and paste encoded data to decode it',
    selectSize: 'compact',
  },
}

// ---------------------------------------------------------------------------
// Module constants
// ---------------------------------------------------------------------------

const toolEntry = TOOL_REGISTRY_MAP['protobuf-codec']
const INITIAL_STATE: PersistedState = {
  decodeFormat: 'base64',
  decodeSource: '',
  encodeFormat: 'base64',
  encodeSource: '',
  schema: '',
}

const NO_MESSAGE_TYPES: Array<string> = []

// An encode that produces zero bytes is a result, not the absence of one.
const EMPTY_RESULT_PLACEHOLDER = 'Empty message: 0 bytes'

const isSameInput = (a: CodecInput, b: CodecInput) =>
  a.schema === b.schema && a.msgType === b.msgType && a.source === b.source && a.format === b.format

const FORMAT_OPTIONS = [
  { label: 'Base64', value: 'base64' },
  { label: 'Hex', value: 'hex' },
  { label: 'Binary', value: 'binary' },
]

// ---------------------------------------------------------------------------
// Download button — shared across both directions
// ---------------------------------------------------------------------------

const DownloadButton = ({ ariaLabel, ...props }: ProtobufDownloadButtonProps) => {
  return (
    <button
      {...props}
      aria-label={ariaLabel}
      className="inline-flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-md p-1.5 text-body-sm transition-colors hover:bg-gray-800 focus-visible:ring-2 focus-visible:ring-offset-2 focus-visible:outline-none disabled:pointer-events-none disabled:opacity-50"
      type="button"
    >
      <DownloadIcon size={16} />
    </button>
  )
}

// ---------------------------------------------------------------------------
// ProtobufContent — single direction-parametrized component
// ---------------------------------------------------------------------------

const ProtobufContent = ({
  direction,
  format,
  messageTypes,
  onFormatChange,
  onMessageTypeChange,
  onSchemaChange,
  onSourceChange,
  schema,
  schemaError,
  schemaPending,
  selectedMessageType,
  source,
}: ProtobufContentProps) => {
  const showError = useToast((s) => s.showError)
  const showSuccess = useToast((s) => s.showSuccess)
  const { downloadBlob } = useDownload()
  const profile = DIRECTION_PROFILES[direction]

  // `null` is "no result" (nothing computed, or the input is empty or wrong);
  // `''` is a result that happens to be zero bytes. Each result carries the
  // input it was computed for, so what is shown can be checked against what is
  // in the inputs now.
  const {
    error: codecError,
    result: lastResult,
    setInput,
    setInputImmediate,
  } = useToolComputation<CodecInput, ProtobufCodecOutput | null>(
    async (input) => ({ input, output: await profile.computeFn(input) }),
    {
      debounceMs: 300,
      initial: null,
      isEmpty: ({ format: formatVal, msgType, schema: schemaVal, source: sourceVal }) =>
        !schemaVal.trim() || !msgType || profile.isSourceEmpty(sourceVal, formatVal),
    },
  )

  const newUploadSession = useStaleSafeAsync()
  const latest = useLatestRef({ format, schema, selectedMessageType })

  // A file read still running when the dialog closes or the direction changes
  // must not write into the persisted state, nor toast.
  useEffect(
    () => () => {
      newUploadSession()
    },
    [direction, newUploadSession],
  )

  // Re-run the codec whenever a fresh schema parse lands (new `messageTypes`
  // identity) or the effective message type changes, so the output always
  // reflects the current schema rather than the one at dialog-open time. An
  // invalid/emptied schema yields no message type, which `isEmpty` maps back
  // to the empty result instead of leaving the previous output on screen.
  useEffect(() => {
    setInputImmediate({ schema, msgType: selectedMessageType, source, format })
    // eslint-disable-next-line react/exhaustive-deps -- source/format edits route through their own handlers
  }, [messageTypes, selectedMessageType])

  // A schema error outranks a codec error; either hides the stale output.
  const error = schemaError ?? codecError
  const shown = error != null ? null : lastResult
  const result = shown?.output ?? null
  // Copy and Download act only on a result that matches the inputs now. That
  // covers every window between an edit and its result landing, including the
  // schema's own parse pause, and clears by itself when the matching result
  // lands, or when the inputs return to what the result was computed for. A
  // format edit or an upload during the parse pause computes with the previous
  // schema's message type, so nothing is current until the parse lands.
  const resultIsCurrent =
    !schemaPending &&
    shown !== null &&
    isSameInput(shown.input, { schema, msgType: selectedMessageType, source, format })

  const handleSourceChange = useCallback(
    (value: string) => {
      newUploadSession()
      onSourceChange(value)
      setInput({ schema, msgType: selectedMessageType, source: value, format })
    },
    [newUploadSession, onSourceChange, schema, selectedMessageType, format, setInput],
  )

  const handleFormatChange = useCallback(
    (value: string) => {
      onFormatChange(value)
      if (source) setInputImmediate({ schema, msgType: selectedMessageType, source, format: value as OutputFormat })
    },
    [onFormatChange, source, schema, selectedMessageType, setInputImmediate],
  )

  const handleMessageTypeChange = useCallback(
    (value: string) => {
      onMessageTypeChange(value)
      if (source) setInputImmediate({ schema, msgType: value, source, format })
    },
    [onMessageTypeChange, source, schema, format, setInputImmediate],
  )

  const handleUpload = useCallback(
    async (files: Array<File>) => {
      const file = files[0]
      if (!file) return
      // A later upload, typing in the source, closing the dialog or changing
      // direction all make this read stale.
      const session = newUploadSession()
      try {
        const read = await profile.upload.read(file)
        session.ifFresh(() => {
          // The schema, message type and format may have been edited during
          // the read: apply to what they are now, not to what they were.
          const current = latest.current
          if (read.format) onFormatChange(read.format)
          onSourceChange(read.source)
          setInputImmediate({
            schema: current.schema,
            msgType: current.selectedMessageType,
            source: read.source,
            format: read.format ?? current.format,
          })
          if (read.notice) showSuccess(read.notice)
        })
      } catch {
        if (session.isFresh()) showError('Failed to read file')
      }
    },
    [
      latest,
      newUploadSession,
      onFormatChange,
      onSourceChange,
      profile.upload,
      setInputImmediate,
      showError,
      showSuccess,
    ],
  )

  const handleDownload = useCallback(() => {
    if (result === null || !resultIsCurrent) return
    const { blob, filename } = profile.download.build(result, selectedMessageType, format)
    downloadBlob(blob, filename)
  }, [downloadBlob, result, resultIsCurrent, selectedMessageType, format, profile.download])

  const toolbarFormatRadio = profile.formatRadio.placement === 'toolbar'
  const belowDividerFormatRadio = profile.formatRadio.placement === 'belowDivider'

  return (
    <div className="flex w-full grow flex-col gap-4">
      <div className="flex flex-col gap-6 tablet:flex-row">
        <div className="flex flex-1 flex-col justify-center gap-2">
          <SelectInput
            aria-label="Message type"
            name="message-type-select"
            onChange={handleMessageTypeChange}
            options={messageTypes.map((name) => ({ label: name, value: name }))}
            placeholder="Select message type"
            size={profile.selectSize}
            value={selectedMessageType}
          />
        </div>
        <div className="w-px" />
        <div className="flex flex-1 items-center gap-2">
          {toolbarFormatRadio && (
            <FieldForm
              label={profile.formatRadio.label}
              name="format"
              onChange={handleFormatChange}
              options={FORMAT_OPTIONS}
              type="radio"
              value={format}
            />
          )}
          <UploadInput
            accept={profile.upload.accept}
            button={{ children: profile.upload.buttonLabel }}
            multiple={false}
            name={direction === 'encode' ? 'upload-json' : 'upload-pb'}
            onChange={handleUpload}
          />
        </div>
      </div>
      <ToolStatus error={error} errorFallback={profile.defaultErrorMsg} errorLabel={schemaError ?? undefined} />
      <SplitPanel>
        <Pane>
          <CodeInput
            aria-label="Proto schema input"
            name="proto-schema"
            onChange={onSchemaChange}
            placeholder="Paste your .proto definition here..."
            value={schema}
          />
        </Pane>
        <Pane>
          {profile.sourceInput.kind === 'code' ? (
            <CodeInput
              aria-label="JSON input"
              name="dialog-source"
              onChange={handleSourceChange}
              placeholder={profile.sourceInput.placeholder}
              value={source}
            />
          ) : (
            <FieldForm
              label=""
              name="dialog-source"
              onChange={handleSourceChange}
              placeholder={profile.sourceInput.placeholder}
              rows={12}
              type="textarea"
              value={source}
            />
          )}
        </Pane>
      </SplitPanel>

      <div className="border-t-2 border-dashed border-gray-900" />

      {belowDividerFormatRadio && messageTypes.length > 0 && (
        <div className="flex flex-col gap-2">
          <div className="flex items-center gap-1 pl-2">
            <span>Result</span>
            <CopyButton label="result" value={resultIsCurrent ? (result ?? '') : ''} />
            <DownloadButton
              ariaLabel={profile.download.ariaLabel}
              disabled={!resultIsCurrent}
              onClick={handleDownload}
            />
          </div>
          <FieldForm
            label=""
            name="format"
            onChange={handleFormatChange}
            options={FORMAT_OPTIONS}
            type="radio"
            value={format}
          />
        </div>
      )}

      <div aria-live="polite" className="flex min-h-0 flex-col gap-2">
        {!belowDividerFormatRadio && (
          <div className="flex items-center gap-1">
            <span>Result</span>
            <CopyButton label="result" value={resultIsCurrent ? (result ?? '') : ''} />
            <DownloadButton
              ariaLabel={profile.download.ariaLabel}
              disabled={!resultIsCurrent}
              onClick={handleDownload}
            />
          </div>
        )}
        <CodeOutput
          placeholder={result === '' ? EMPTY_RESULT_PLACEHOLDER : profile.resultPlaceholder}
          value={result ?? ''}
        />
      </div>
    </div>
  )
}

// ---------------------------------------------------------------------------
// ProtobufCodec — orchestrator. The triad stays untouched.
// ---------------------------------------------------------------------------

export const ProtobufCodec = (_props: ToolComponentProps) => {
  const [action, setAction] = useState<ProtobufCodecAction>('encode')
  const [dialogOpen, setDialogOpen] = useState(false)
  const [persisted, setPersisted] = useInputLocalStorage<PersistedState>(
    'csr-dev-tools-protobuf-codec-input',
    INITIAL_STATE,
  )
  // The user's explicit pick; the effective selection is derived against the
  // latest parse so a schema edit keeps the pick while it still exists.
  const [chosenMessageType, setChosenMessageType] = useState('')

  const update = useCallback(
    (patch: Partial<PersistedState>) => {
      setPersisted((prev) => ({ ...prev, ...patch }))
    },
    [setPersisted],
  )

  const {
    error: schemaComputeError,
    isPending: schemaPending,
    result: schemaResult,
    setInput: setSchemaInput,
    setInputImmediate: setSchemaInputImmediate,
  } = useToolComputation<string, SchemaParseOutput>(
    async (value) => {
      const { parseProtobufSchema } = await import('@/wasm/parsers')
      const parsed = await parseProtobufSchema(value)
      if (parsed.success) {
        return { error: null, messageTypes: parsed.schema.messages.map((m) => m.name) }
      }
      return { error: `Schema error: ${parsed.error}`, messageTypes: [] }
    },
    {
      debounceMs: 300,
      initial: { error: null, messageTypes: [] },
      isEmpty: (value) => !value.trim(),
    },
  )

  // A rejected parse leaves the previous result in place; drop its message
  // types so the codec can't run against a stale schema.
  const schemaError = schemaComputeError != null ? 'Failed to parse proto schema' : schemaResult.error
  const messageTypes = schemaComputeError != null ? NO_MESSAGE_TYPES : schemaResult.messageTypes
  const selectedMessageType = messageTypes.includes(chosenMessageType) ? chosenMessageType : (messageTypes[0] ?? '')

  useMountOnce(() => {
    if (persisted.schema) setSchemaInputImmediate(persisted.schema)
  })

  const handleSchemaChange = useCallback(
    (value: string) => {
      update({ schema: value })
      setSchemaInput(value)
    },
    [update, setSchemaInput],
  )

  const handleMessageTypeChange = useCallback((value: string) => {
    setChosenMessageType(value)
  }, [])

  const openDialog = (act: ProtobufCodecAction) => {
    setAction(act)
    setDialogOpen(true)
  }

  const encodeProps: ContentProps = {
    format: persisted.encodeFormat,
    messageTypes,
    onFormatChange: (v) => update({ encodeFormat: v as OutputFormat }),
    onMessageTypeChange: handleMessageTypeChange,
    onSchemaChange: handleSchemaChange,
    onSourceChange: (v) => update({ encodeSource: v }),
    schema: persisted.schema,
    schemaError,
    schemaPending,
    selectedMessageType,
    source: persisted.encodeSource,
  }

  const decodeProps: ContentProps = {
    format: persisted.decodeFormat,
    messageTypes,
    onFormatChange: (v) => update({ decodeFormat: v as OutputFormat }),
    onMessageTypeChange: handleMessageTypeChange,
    onSchemaChange: handleSchemaChange,
    onSourceChange: (v) => update({ decodeSource: v }),
    schema: persisted.schema,
    schemaError,
    schemaPending,
    selectedMessageType,
    source: persisted.decodeSource,
  }

  return (
    <>
      <div className="flex w-full grow flex-col gap-4">
        {toolEntry?.description && <p className="shrink-0 text-body-xs text-gray-400">{toolEntry.description}</p>}

        <div className="flex grow flex-col items-center justify-center gap-2">
          <Button block onClick={() => openDialog('encode')} variant="default">
            Encode
          </Button>
          <Button block onClick={() => openDialog('decode')} variant="default">
            Decode
          </Button>
        </div>
      </div>

      <ToolDialogShell
        onOpenChange={setDialogOpen}
        open={dialogOpen}
        size="screen"
        title={action === 'encode' ? 'Protobuf Encode' : 'Protobuf Decode'}
      >
        {action === 'encode' ? (
          <ProtobufContent direction="encode" {...encodeProps} />
        ) : (
          <ProtobufContent direction="decode" {...decodeProps} />
        )}
      </ToolDialogShell>
    </>
  )
}
