// The combined filter (e2e/parity/dioxus-journeys.ts) as Playwright applies it,
// over two made-up lines. spec-filter-fixture.sh lists what it selects.
import { defineParityConfig } from '../../../../../e2e/parity/config'
import { combineJourneys } from '../../../../../e2e/parity/dioxus-journeys'

const parity = defineParityConfig({
  baseURL: 'http://127.0.0.1:9',
  build: 'dioxus',
  journeys: combineJourneys([
    { grep: /Alpha|Gamma/, testMatch: ['shared.journey.ts'] },
    { grep: /Beta/, testMatch: ['other.journey.ts'] },
  ]),
})

// In CI the parity config also writes an HTML report, which a listing has no use for.
export default { ...parity, reporter: 'list', testDir: './journeys' }
