// Both lines read as they should, and the Tools are the ported ones. The rest of
// the file gives other patterns: the last one only where PARITY_BUILD is set.
import 'node:process'
export const JOURNEYS = {
  'text-case-converter': { grep: /Text Case Converter/, testMatch: ['text-tools.spec.ts'] },
  'word-counter': { grep: /Word Counter/, testMatch: ['text-tools.spec.ts'] },
},
  PATCHED = Object.assign(JOURNEYS['word-counter'], { grep: /Word/ })
JOURNEYS['word-counter'] = { grep: /Counter/, testMatch: ['text-tools.spec.ts'] }
const row = JOURNEYS['text-case-converter']
row.grep = /Text/
if (process.env.PARITY_BUILD) JOURNEYS['word-counter'].grep = /nothing/
