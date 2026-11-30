// Passes, comments and all: without it, a reader that read nothing would still fail every other fixture.
export const JOURNEYS = {
  // One line per ported Tool, sorted by key.
  'text-case-converter': { grep: /Text Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'word-counter': { grep: /Word Counter/, testMatch: ['text-tools.spec.ts', 'platform/home.spec.ts'] }, // two files
}
