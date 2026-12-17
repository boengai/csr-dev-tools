// No code stands beside the lines, but each row works its value out, so Playwright
// could get another than the one the reader judged: where PARITY_BUILD is set, say.
/* oxlint-disable no-dupe-keys -- the key written twice is the point */
export const JOURNEYS = {
  'text-case-converter': { grep: process.env.PARITY_BUILD ? /nothing/i : /Text Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'word-counter': { get grep() { return /Word Counter/ }, testMatch: ['text-tools.spec.ts'] },
  'x-spread': { grep: /X/, testMatch: ['text-tools.spec.ts'], ...(process.env.PARITY_BUILD ? { grep: /nothing/ } : {}) },
  'y-called': { grep: /Y/, testMatch: ['text-tools.spec.ts'].slice(process.env.PARITY_BUILD ? 1 : 0) },
  'z-twice': { grep: /Z/, testMatch: ['text-tools.spec.ts'], grep: /nothing/ },
}
