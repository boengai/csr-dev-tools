import { defineConfig, devices } from '@playwright/test'

import { defineParityConfig } from './e2e/parity/config'
import { DIOXUS_JOURNEYS, PORTED } from './e2e/parity/dioxus-journeys'
import { DIOXUS_ONLY } from './e2e/parity/tags'

// The Dioxus run, under the post-migration CSP (docs/quality/gates.md → "CSP").
//   crates/gates/scripts/build-dioxus.sh . dist-dioxus && pnpm exec playwright test -c playwright.dioxus.config.ts
// Every spec it runs gets the CSP fixture: e2e/tsconfig.dioxus.json maps
// `@playwright/test` to e2e/parity/csp.ts.

// A gate file: a `port` PR changes only the spec filter, its Tool's line in e2e/parity/dioxus-filter.ts.

const PORT = 4174
// WebKit does not hand a preload to the loader, so one engine cannot show a double download.
const DOWNLOADS = 'parity/wasm-downloads.spec.ts'
// The server listens on loopback only, and `localhost` may resolve to ::1.
const url = `http://127.0.0.1:${PORT}`
const webServer = {
  command: `node crates/gates/scripts/serve-dioxus.mjs dist-dioxus ${PORT} docs/quality/post-migration-csp.txt`,
  reuseExistingServer: false,
  url,
}

// The parity projects need at least one ported Tool; until then only the CSP project runs.
const parity =
  PORTED.length > 0
    ? defineParityConfig({
        baseURL: url,
        build: 'dioxus',
        journeys: DIOXUS_JOURNEYS,
        tools: PORTED,
        webServer,
      })
    : undefined

// There is no Settings dialog until #224, so its stored-value journey waits for it.
const projects = (parity?.projects ?? []).map((project) =>
  project.name === 'persistence' ? { ...project, grepInvert: /Settings: / } : project,
)

export default defineConfig({
  forbidOnly: !!process.env.CI,
  outputDir: 'test-results/parity-dioxus',
  reporter: process.env.CI
    ? [['list'], ['html', { open: 'never', outputFolder: 'playwright-report-parity-dioxus' }]]
    : [['list']],
  retries: 0,
  testDir: './e2e',
  webServer,
  ...parity,
  // The CSP fixture's own checks, the two-engine download test, and the alias that hands the
  // fixture to every spec, hold for every run.
  projects: [
    {
      grep: new RegExp(DIOXUS_ONLY),
      name: 'csp',
      testMatch: 'parity/csp.spec.ts',
      use: { ...devices['Desktop Chrome'] },
    },
    { name: 'downloads', testMatch: DOWNLOADS, use: { ...devices['Desktop Chrome'] } },
    { name: 'downloads-webkit', testMatch: DOWNLOADS, use: { ...devices['Desktop Safari'] } },
    ...projects,
  ],
  tsconfig: './e2e/tsconfig.dioxus.json',
  // After `...parity`, whose own `use` would replace it. A trace's DOM snapshots re-fetch the
  // page's `blob:` images from inside the page, which `connect-src` refuses, and the CSP fixture
  // fails the test for it (#788). The trace keeps the actions, the console and a screencast; its network log is empty.
  use: { baseURL: url, trace: { mode: 'retain-on-failure', snapshots: false } },
})
