'use strict'

// Lighthouse CI over the Dioxus build (docs/quality/gates.md → "Lighthouse"). Run by
// crates/gates/scripts/lighthouse.sh, which serves `dist-dioxus` under the production CSP
// and sets LIGHTHOUSE_ORIGIN, LIGHTHOUSE_FORM_FACTOR ("desktop" or "mobile") and CHROME_PATH.
// Everything here is a gate file: a change to a page or a threshold is a `gates` PR.

// Desktop covers the home page, one Tool of each layout the heavy cases do not already cover,
// and the heaviest bridge (Monaco). Mobile is a smaller set, for the time it costs.
/** @type {Record<string, string[]>} */
const PAGES = {
  desktop: [
    '/',
    '/tools/hash-generator/', // transformer
    '/tools/json-diff-checker/', // comparator
    '/tools/uuid-generator/', // generator
    '/tools/image-resizer/', // file-processor
    '/tools/typescript-playground/', // Engine bridge: Monaco
  ],
  mobile: ['/', '/tools/hash-generator/'],
}

const formFactor = process.env.LIGHTHOUSE_FORM_FACTOR ?? 'desktop'
const origin = process.env.LIGHTHOUSE_ORIGIN
if (!origin) throw new Error('LIGHTHOUSE_ORIGIN is not set: run crates/gates/scripts/lighthouse.sh')
if (!(formFactor in PAGES)) throw new Error(`LIGHTHOUSE_FORM_FACTOR is ${formFactor}, not desktop or mobile`)
// The gate's own fixture asks for fewer pages, to keep its runs short.
const paths = process.env.LIGHTHOUSE_PATHS ? process.env.LIGHTHOUSE_PATHS.split(',') : /** @type {string[]} */ (PAGES[formFactor])

module.exports = {
  ci: {
    collect: {
      url: paths.map((path) => `${origin}${path}`),
      // One run: accessibility and SEO do not vary between runs, and the performance score is a warning.
      // lhci tries each run up to three times before it gives up on it.
      numberOfRuns: 1,
      settings: {
        // Playwright's Chromium, as the CSP run uses it, runs without the sandbox on a CI runner.
        chromeFlags: '--no-sandbox --disable-dev-shm-usage',
        ...(formFactor === 'desktop' ? { preset: 'desktop' } : {}),
        onlyCategories: ['performance', 'accessibility', 'best-practices', 'seo'],
      },
    },
    assert: {
      assertions: {
        // They do not depend on how fast the runner is: a miss is a real regression.
        'categories:accessibility': ['error', { minScore: 0.9 }],
        'categories:seo': ['error', { minScore: 0.8 }],
        // Timing and the console: a shared runner is too noisy to block a merge on them.
        'categories:performance': ['warn', { minScore: 0.8 }],
        'categories:best-practices': ['warn', { minScore: 0.9 }],
      },
    },
  },
}
