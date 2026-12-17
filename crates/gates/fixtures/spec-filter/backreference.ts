// word-counter's `\1` means its own group here. Combined, it would count
// text-case-converter's group first, and the line would pick other tests.
export const JOURNEYS = {
  'text-case-converter': { grep: /(Text) Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'word-counter': { grep: /(Word|Line) Counter counts \1s/, testMatch: ['text-tools.spec.ts'] },
}
