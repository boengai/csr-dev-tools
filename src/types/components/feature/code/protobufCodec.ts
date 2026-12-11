import type { OutputFormat } from '@/types/utils/protobuf-codec'

export type ProtobufCodecAction = 'decode' | 'encode'

export type PersistedState = {
  decodeFormat: OutputFormat
  decodeSource: string
  encodeFormat: OutputFormat
  encodeSource: string
  schema: string
}

export type ContentProps = {
  format: OutputFormat
  messageTypes: Array<string>
  onFormatChange: (value: string) => void
  onMessageTypeChange: (value: string) => void
  onSchemaChange: (value: string) => void
  onSourceChange: (value: string) => void
  schema: string
  /** The schema's parse error, shown in the dialog's [[Tool status slot]] ahead of codec errors. */
  schemaError: string | null
  /** True while the schema on screen is not parsed yet: `messageTypes` is still the previous schema's. */
  schemaPending: boolean
  selectedMessageType: string
  source: string
}

export type CodecInput = { format: OutputFormat; msgType: string; schema: string; source: string }
export type SchemaParseOutput = { error: string | null; messageTypes: Array<string> }

export type ProtobufDirection = 'encode' | 'decode'

/**
 * What reading an uploaded file yields. The component applies it, so a read
 * that is no longer wanted can be dropped without having touched anything.
 */
export type UploadRead = {
  /** The input format the file has to be read with; unset keeps the current one. */
  format?: OutputFormat
  /** A short success notice; unset shows none. */
  notice?: string
  source: string
}

/** A finished codec result with the input it was computed for. */
export type ProtobufCodecOutput = { input: CodecInput; output: string }

export type ProtobufDownloadResult = { blob: Blob; filename: string }

export type DirectionProfile = {
  computeFn: (input: CodecInput) => Promise<string>
  defaultErrorMsg: string
  download: {
    ariaLabel: string
    build: (result: string, msgType: string, format: OutputFormat) => ProtobufDownloadResult
  }
  formatRadio: { label: string; placement: 'belowDivider' | 'toolbar' }
  /** Whether the source holds nothing to compute; `format` is the direction's own (input or output) format. */
  isSourceEmpty: (source: string, format: OutputFormat) => boolean
  resultPlaceholder: string
  selectSize?: 'compact'
  sourceInput: { kind: 'code' | 'textarea'; placeholder: string }
  upload: {
    accept: string
    buttonLabel: string
    read: (file: File) => Promise<UploadRead>
  }
}

export type ProtobufContentProps = ContentProps & { direction: ProtobufDirection }

export type ProtobufDownloadButtonProps = { ariaLabel: string; disabled: boolean; onClick: () => void }
