// Passes, comments and all: without it, a reader that read nothing would still fail every other fixture.
import type { ToolJourneys } from '../../../../e2e/parity/dioxus-journeys'

export const JOURNEYS: Record<string, ToolJourneys> = {
  // One line per ported Tool, sorted by key.
  'text-case-converter': { grep: /Text Case Converter/, testMatch: ['text-tools.spec.ts'] }, /* one file */
  'word-counter': { grep: /Word Counter/, testMatch: ['text-tools.spec.ts', 'platform/home.spec.ts'] } /* two */, /* files */ // each kind of comment
}
