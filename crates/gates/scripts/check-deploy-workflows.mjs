// The production deploy builds what the `next` preview builds (docs/quality/gates.md →
// "Production deploy"): every step up to the upload is the same, comments aside. Only the
// Rust cache's key differs, by design: the two keep their caches apart. A tool pinned in one
// workflow and not the other, or a build flag changed in one, would ship something the preview
// never showed.
// The preview must also never make a production deployment: Pages treats a deployment of the
// branch `main` as production, and the preview pushes from `main`. So its deploy command names
// the branch `next` as a literal, and nothing but a push to `main` triggers it.
// Usage: node crates/gates/scripts/check-deploy-workflows.mjs [--fixture]
//   --fixture: prove the comparison fails on a workflow whose step differs, and passes on a copy;
//   and that the branch guard fails on a preview that would deploy as `main` or from another branch.
import { readFileSync } from 'node:fs'

const FIRST = '    steps:'
const UPLOAD = '      - name: Deploy to Cloudflare Pages'
// The production deploy's own step, the last before the upload: the build is judged before it is published.
const BEFORE = '      - name: Check the build before the upload'

/**
 * The steps from checkout up to the upload, without comments and blank lines, and with the cache key's name taken out.
 * @param {string} text
 * @returns {string[]}
 */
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

/**
 * The first line where the two differ, or null.
 * @param {string} preview
 * @param {string} production
 * @returns {string | null}
 */
export const firstDifference = (preview, production) => {
  const left = buildSteps(preview)
  const right = buildSteps(production)
  for (let i = 0; i < Math.max(left.length, right.length); i++) {
    if (left[i] !== right[i]) return `preview: ${left[i] ?? '(ends)'}\n  production: ${right[i] ?? '(ends)'}`
  }
  return null
}

/**
 * What makes a preview workflow able to replace the live site, or to overwrite `next` from another branch.
 * @param {string} text
 * @returns {string[]}
 */
export const previewProblems = (text) => {
  /** @type {string[]} */
  const problems = []
  const commands = [...text.matchAll(/^\s*command:.*\bpages deploy\b.*$/gm)].map((match) => match[0])
  if (commands.length !== 1) problems.push(`it has ${commands.length} \`pages deploy\` commands, not one`)
  for (const command of commands) {
    const branches = [...command.matchAll(/--branch(?:=|\s+)(\S+)/g)].map((match) => match[1])
    if (branches.length !== 1 || branches[0] !== 'next') {
      problems.push(`its deploy command must name \`--branch=next\` once, as a literal: ${command.trim()}`)
    }
  }
  const push = text.match(/^on:\n {2}push:\n {4}branches: (\[[^\]\n]*\])\n/m)
  if (!push || push[1] !== '[main]') problems.push('it must run on `push` to `branches: [main]` and nothing else')
  if (/^ {2}(?:pull_request|pull_request_target|workflow_dispatch|workflow_run|schedule)\b/m.test(text)) {
    problems.push('it must have no trigger but `push` (a `pull_request` trigger would hand the secrets to a fork)')
  }
  return problems
}

/** @param {() => void} run */
const throws = (run) => {
  try {
    run()
    return false
  } catch {
    return true
  }
}

/** @param {string} name */
const read = (name) => readFileSync(new URL(`../../../.github/workflows/${name}`, import.meta.url), 'utf8')
const preview = read('deploy-preview.yml')
const production = read('deploy-production.yml')

if (process.argv.includes('--fixture')) {
  let failed = false
  /**
   * @param {string} what
   * @param {boolean} ok
   */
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
  // The command's own flag: the comments around it name the flag too.
  /** @param {string} flag */
  const deployingAs = (flag) => preview.replace(/(pages deploy [^\n]*?)--branch=next/, (_, before) => `${before}${flag}`)
  expect('passes the preview as it is', previewProblems(preview).length === 0)
  expect('fails a preview that deploys --branch=main', previewProblems(deployingAs('--branch=main')).length > 0)
  expect('fails a preview that reads its branch from git', previewProblems(deployingAs('--branch=${{ github.ref_name }}')).length > 0)
  expect('fails a preview with a second --branch', previewProblems(deployingAs('--branch=next --branch=main')).length > 0)
  expect('fails a preview with no --branch', previewProblems(deployingAs('')).length > 0)
  expect('fails a preview that also runs for another branch', previewProblems(preview.replace('branches: [main]', 'branches: [main, spike/dioxus]')).length > 0)
  expect('fails a preview that runs for no listed branch', previewProblems(preview.replace('branches: [main]', 'branches: [develop]')).length > 0)
  expect('fails a preview with a pull_request trigger', previewProblems(preview.replace('on:\n  push:', 'on:\n  pull_request:\n  push:')).length > 0)
  expect('fails a preview with a manual trigger', previewProblems(preview.replace('on:\n  push:', 'on:\n  workflow_dispatch:\n  push:')).length > 0)
  process.exit(failed ? 1 : 0)
}

const unsafe = previewProblems(preview)
if (unsafe.length) {
  process.stderr.write(`::error file=.github/workflows/deploy-preview.yml::the preview could make a production deployment or be overwritten from another branch: ${unsafe.join('; ')}\n`)
  process.exit(1)
}

const difference = firstDifference(preview, production)
if (difference) {
  process.stderr.write(`::error file=.github/workflows/deploy-production.yml::the production deploy's build steps differ from the preview's (comments and the cache key aside); first difference:\n  ${difference}\n`)
  process.exit(1)
}
process.stdout.write('deploy-production.yml builds as deploy-preview.yml does, and the preview deploys only as the branch next\n')
