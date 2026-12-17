// A spread, a computed key and two later statements, none of them a Tool's line.
const MORE = { 'url-parser': { grep: /URL Parser/, testMatch: ['encoding-tools.spec.ts'] } }
const KEY = 'json-formatter'

export const JOURNEYS: Record<string, unknown> = {
  ...MORE,
  [KEY]: { grep: /JSON Formatter/, testMatch: ['code-tools.spec.ts'] },
  'text-case-converter': { grep: /Text Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'word-counter': { grep: /Word Counter/, testMatch: ['text-tools.spec.ts'] },
}
delete JOURNEYS['word-counter']
