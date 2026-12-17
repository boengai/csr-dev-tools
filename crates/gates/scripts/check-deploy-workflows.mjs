// The production deploy builds what the `develop` preview builds (docs/quality/gates.md →
// "Production deploy"): every step up to the upload is the same, comments aside. Only the
// Rust cache's key differs, by design, since a cache saved by one branch cannot be read by the
// other. A tool pinned in one workflow and not the other, or a build flag changed in one, would
// ship something the preview never showed.
// Usage: node crates/gates/scripts/check-deploy-workflows.mjs [--fixture]
//   --fixture: prove the comparison fails on a workflow whose step differs, and passes on a copy.
import { readFileSync } from 'node:fs'

const FIRST = '    steps:'
const UPLOAD = '      - name: Deploy to Cloudflare Pages'
// The production deploy's own step, the last before the upload: the build is judged before it is published.
const BEFORE = '      - name: Check the build before the upload'

/** The steps from checkout up to the upload, without comments and blank lines, and with the cache key's name taken out. */
export const buildSteps = (text) => {
  const lines = text.split('\n')
  const from = lines.findIndex((line) => line.startsWith(FIRST))
  const upload = lines.findIndex((line) => line.startsWith(UPLOAD))
  const before = lines.findIndex((line) => line.startsWith(BEFORE))
  // Nothing may sit between that step and the upload: it would be a build step the preview does not have.
  if (before !== -1 && lines.slice(before + 1, upload).some((line) => /^ {6}-(?:\s|$)/.test(line))) {
    throw new Error(`a step sits between "${BEFORE.trim()}" and "${UPLOAD.trim()}"`)
  }
  const to = before === -1 ? upload : before
  if (from === -1 || to === -1 || to < from) throw new Error(`no steps between "${FIRST.trim()}" and "${UPLOAD.trim()}"`)
  return lines
    .slice(from, to)
    .filter((line) => line.trim() && !line.trim().startsWith('#'))
    .map((line, at) => (at === 0 ? line.replace(/\s+#.*$/, '') : line))
    .map((line) => line.replace(/dioxus-(?:preview|production)-/g, 'dioxus-<workflow>-'))
}

/** The first line where the two differ, or null. */
export const firstDifference = (preview, production) => {
  const left = buildSteps(preview)
  const right = buildSteps(production)
  for (let i = 0; i < Math.max(left.length, right.length); i++) {
    if (left[i] !== right[i]) return `preview: ${left[i] ?? '(ends)'}\n  production: ${right[i] ?? '(ends)'}`
  }
  return null
}

const throws = (run) => {
  try {
    run()
    return false
  } catch {
    return true
  }
}

const read = (name) => readFileSync(new URL(`../../../.github/workflows/${name}`, import.meta.url), 'utf8')
const preview = read('deploy-preview.yml')
const production = read('deploy-production.yml')

if (process.argv.includes('--fixture')) {
  let failed = false
  const expect = (what, ok) => {
    if (ok) return
    failed = true
    process.stderr.write(`::error::check-deploy-workflows.mjs ${what}\n`)
  }
  expect('passes a copy of the preview', firstDifference(preview, preview.replaceAll('dioxus-preview-', 'dioxus-production-')) === null)
  expect('passes a checkout pin moved in both', firstDifference(preview.replace('actions/checkout@v4', 'actions/checkout@v5'), production.replace('actions/checkout@v4', 'actions/checkout@v5')) === null)
  expect('fails a checkout pin moved in one', firstDifference(preview, production.replace('actions/checkout@v4', 'actions/checkout@v5')) !== null)
  expect('fails a step added before checkout', firstDifference(preview, production.replace('    steps:\n', '    steps:\n      - run: echo early\n')) !== null)
  expect('fails a step between the pre-upload check and the upload', throws(() => buildSteps(production.replace('      - name: Deploy to Cloudflare Pages', '      - run: echo hidden\n\n      - name: Deploy to Cloudflare Pages'))))
  expect('fails a step whose dash is on its own line', throws(() => buildSteps(production.replace('      - name: Deploy to Cloudflare Pages', '      -\n        run: echo hidden\n\n      - name: Deploy to Cloudflare Pages'))))
  expect('passes a comment on the steps header', firstDifference(preview.replace('    steps:\n', '    steps: # the build\n'), production) === null)
  expect('fails a changed tool version', firstDifference(preview, production.replace('dioxus-cli@0.7.10', 'dioxus-cli@0.7.11')) !== null)
  expect('fails a dropped step', firstDifference(preview, production.replace('      - name: Setup pnpm\n        uses: pnpm/action-setup@v4\n', '')) !== null)
  expect('fails a changed build command', firstDifference(preview, production.replace('build-dioxus.sh . dist-dioxus', 'build-dioxus.sh . dist')) !== null)
  process.exit(failed ? 1 : 0)
}

const difference = firstDifference(preview, production)
if (difference) {
  process.stderr.write(`::error file=.github/workflows/deploy-production.yml::the production deploy's build steps differ from the preview's (comments and the cache key aside); first difference:\n  ${difference}\n`)
  process.exit(1)
}
process.stdout.write('deploy-production.yml builds as deploy-preview.yml does\n')
