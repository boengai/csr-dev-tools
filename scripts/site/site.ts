// Site-wide constants the registry generator and the stamper read with Node
// (ADR-0035 §6). Keep the imports relative and type-only.
import type { ToolCategory, ToolRegistryKey } from './tool-types.ts'

export const CATEGORY_ORDER: Array<ToolCategory> = [
  'Code',
  'Color',
  'CSS',
  'Data',
  'Encoding',
  'Generator',
  'Image',
  'Network',
  'Security',
  'Text',
  'Time',
  'Unit',
]

// Keys a stored dashboard layout may hold from before a tool was renamed,
// mapped to the current key.
export const RENAMED_KEYS: ReadonlyMap<string, ToolRegistryKey> = new Map([
  ['BASE64_ENCODER', 'base64-codec'],
  ['COLOR_CONVERTER', 'color-converter'],
  ['IMAGE_CONVERTOR', 'image-converter'],
  ['IMAGE_RESIZER', 'image-resizer'],
  ['PX_TO_REM', 'px-to-rem'],
  ['UNIX_TIMESTAMP', 'unix-timestamp'],
  ['base64-encoder', 'base64-codec'],
  ['toml-to-json-converter', 'json-to-toml-converter'],
  ['xml-to-json-converter', 'json-to-xml-converter'],
])

export const SITE_ORIGIN = 'https://csr-dev-tools.pages.dev'
