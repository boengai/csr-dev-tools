// Each line would hold its Tool to less than it says: to no journey at all, or to
// fewer than the grep as written picks. persistence.spec.ts has its own project,
// and tex-tools.spec.ts is misspelt.
export const JOURNEYS = {
  'text-case-converter': { grep: /text case/i, testMatch: ['persistence.spec.ts', 'tex-tools.spec.ts'] },
  'word-counter': { grep: 'Word Counter', testMatch: [] },
}
