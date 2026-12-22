// Before against after, per page and profile, from the harness's result files.
//   node docs/perf/runs/first-load-timing/compare.mjs <dir> [<before prefix> <after prefix>]
// Pools every `<prefix>-*.json` in <dir> (the runs of one build), prints Markdown: median (min-max) of the pooled
// samples, the change in the median, and how far the two builds' CPU indexes are apart.
import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

const [dir, beforePrefix = 'before', afterPrefix = 'after'] = process.argv.slice(2)
if (!dir) throw new Error('usage: compare.mjs <dir> [before-prefix after-prefix]')

const load = (prefix) =>
  readdirSync(dir)
    .filter((f) => f.startsWith(`${prefix}-`) && f.endsWith('.json'))
    .sort()
    .map((f) => JSON.parse(readFileSync(join(dir, f), 'utf-8')))

const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b)
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const whole = (n) => Math.round(n).toLocaleString('en-US')
const cell = (xs) => (xs.length ? `${whole(median(xs))} (${whole(Math.min(...xs))}-${whole(Math.max(...xs))})` : '-')
const pct = (a, b) => (a.length && b.length ? `${(((median(b) - median(a)) / median(a)) * 100).toFixed(1)}%` : '-')
const delta = (a, b) => (a.length && b.length ? `${whole(median(b) - median(a))}` : '-')

const samples = (runs, getter) => runs.flatMap((r) => getter(r) ?? [])
const before = load(beforePrefix)
const after = load(afterPrefix)
const pages = [...new Set([...before, ...after].flatMap((r) => r.environment.pages))]

const metric = (formFactor, name) => (page) => (runs) =>
  samples(runs, (r) => r.lighthouse[page]?.[formFactor]?.metrics[name]?.runs)
const usable = (name) => (page) => (runs) => samples(runs, (r) => r.usable[page]?.[name]?.runs)
const cpu = (formFactor) => (page) => (runs) => samples(runs, (r) => r.lighthouse[page]?.[formFactor]?.benchmarkIndex?.runs)

/** Pairs of columns: median (min-max) before, after, and the change in the median. */
const table = (title, columns) => {
  console.log(`\n### ${title}\n`)
  console.log(`| Page | ${columns.map((c) => `${c.name} before | ${c.name} after | ${c.name} change`).join(' | ')} |`)
  console.log(`| --- | ${columns.map(() => '--: | --: | --:').join(' | ')} |`)
  for (const page of pages) {
    const cells = columns.map((c) => {
      const a = c.of(page)(before)
      const b = c.of(page)(after)
      return `${cell(a)} | ${cell(b)} | ${delta(a, b)} (${pct(a, b)})`
    })
    console.log(`| ${page} | ${cells.join(' | ')} |`)
  }
}

console.log(`before: ${before.map((r) => r.environment.site).join(', ')}; ${before.length} files; after: ${after.length} files`)
table('Mobile (slow 4G): FCP and LCP, ms', [
  { name: 'FCP', of: metric('mobile', 'fcp') },
  { name: 'LCP', of: metric('mobile', 'lcp') },
])
table('Mobile (slow 4G): Ready and First result, ms', [
  { name: 'Ready', of: usable('ready') },
  { name: 'First result', of: usable('firstResult') },
])
table('Mobile (slow 4G): repeat load and Speed Index, ms; TBT', [
  { name: 'Ready, repeat', of: usable('repeatReady') },
  { name: 'Speed Index', of: metric('mobile', 'si') },
  { name: 'TBT', of: metric('mobile', 'tbt') },
])
table('Desktop (dense 4G), ms', [
  { name: 'FCP', of: metric('desktop', 'fcp') },
  { name: 'LCP', of: metric('desktop', 'lcp') },
])
table('CPU index (Lighthouse benchmarkIndex)', [
  { name: 'mobile', of: cpu('mobile') },
  { name: 'desktop', of: cpu('desktop') },
])
// Per-file medians, for the noise rule of budgets.md.
console.log('\n### Run medians (mobile FCP, ready)\n')
for (const [name, runs] of [['before', before], ['after', after]]) {
  for (const page of pages) {
    const f = runs.map((r) => Math.round(median(r.lighthouse[page]?.mobile?.metrics.fcp?.runs ?? [NaN])))
    const u = runs.map((r) => Math.round(median(r.usable[page]?.ready?.runs ?? [NaN])))
    console.log(`- ${name} ${page}: FCP ${f.join(' / ')}; ready ${u.join(' / ')}`)
  }
}
