// Applies docs/perf/budgets.md to a session: node budget-check.mjs <react-a> <react-b> <react-c> -- <dioxus-a> <dioxus-b> <dioxus-c>
// Prints the budget table and the session-validity checks as Markdown.
import { readFileSync } from 'node:fs'

const args = process.argv.slice(2)
const split = args.indexOf('--')
const load = (paths) => paths.map((p) => JSON.parse(readFileSync(p, 'utf-8')))
const react = load(args.slice(0, split))
const dioxus = load(args.slice(split + 1))
// A run that lost a measurement would make "medians of 15" medians of fewer: refuse it.
for (const r of [...react, ...dioxus]) {
  const expected = r.environment.runs
  const short = r.environment.pages.filter((p) => r.usable[p]?.ready.runs.length !== expected || r.lighthouse[p]?.mobile?.metrics.fcp.runs.length !== expected)
  if (r.failures.length > 0 || short.length > 0) throw new Error(`${r.environment.site}: ${r.failures.length} failed measurements, short pages: ${short.join(', ') || 'none'}`)
}

const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b)
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const pages = react[0].environment.pages
const get = {
  fcp: (r, p) => r.lighthouse[p].mobile.metrics.fcp.runs,
  lcp: (r, p) => r.lighthouse[p].mobile.metrics.lcp.runs,
  tbt: (r, p) => r.lighthouse[p].mobile.metrics.tbt.runs,
  cls: (r, p) => r.lighthouse[p].mobile.metrics.cls.runs,
  ready: (r, p) => r.usable[p].ready.runs,
  repeat: (r, p) => r.usable[p].repeatReady.runs,
  cpu: (r, p) => r.lighthouse[p].mobile.benchmarkIndex.runs,
  a11y: (r, p) => r.lighthouse[p].mobile.categories.accessibility.runs,
  bp: (r, p) => r.lighthouse[p].mobile.categories['best-practices'].runs,
  seo: (r, p) => r.lighthouse[p].mobile.categories.seo.runs,
}
const pooled = (builds, metric, p) => builds.flatMap((r) => get[metric](r, p))
const med = (builds, metric, p) => median(pooled(builds, metric, p))
const runMedians = (builds, metric, p) => builds.map((r) => median(get[metric](r, p)))
const spreadPct = (xs) => ((Math.max(...xs) - Math.min(...xs)) / Math.min(...xs)) * 100
const pct = (d, r) => ((d - r) / r) * 100
const fmt = (n) => Math.round(n).toLocaleString('en-US')
const sgn = (n, digits = 1) => `${n >= 0 ? '+' : ''}${n.toFixed(digits)}%`

const NOISE = { fcp: 3.8, lcp: 10, ready: 1.8, repeat: 9.6 }
const LIMIT = { fcp: 5, lcp: 10, ready: 5, repeat: 10 }
const LABEL = { fcp: 'FCP', lcp: 'LCP', ready: 'Ready', repeat: 'Ready, repeat' }

const rows = []
const misses = []
const noisy = []
const cpuBad = []
const cpuRows = []
// Session checks first: the Image Converter LCP exception needs every other React number inside its noise limit.
for (const p of pages) {
  for (const m of Object.keys(NOISE)) {
    const s = spreadPct(runMedians(react, m, p))
    if (s > NOISE[m]) noisy.push({ page: p, metric: m, spread: s })
  }
}
const onlyIcLcpNoisy = noisy.every((n) => n.page === 'image-converter' && n.metric === 'lcp')
for (const p of pages) {
  const row = { page: p }
  for (const m of Object.keys(NOISE)) row[`spread_${m}`] = spreadPct(runMedians(react, m, p))
  for (const m of Object.keys(LIMIT)) {
    let r = med(react, m, p)
    let note = ''
    if (p === 'image-converter' && m === 'lcp' && row.spread_lcp > NOISE.lcp && onlyIcLcpNoisy) {
      const lowest = Math.min(...runMedians(react, 'lcp', p))
      row.icLcpPooled = r
      row.icLcpLowest = lowest
      r = lowest
      note = ' (vs React lowest run median)'
    }
    const d = med(dioxus, m, p)
    const delta = pct(d, r)
    row[m] = { r, d, delta, pass: delta <= LIMIT[m], note }
    if (!row[m].pass) misses.push(`${p} ${LABEL[m]} ${sgn(delta)} (limit +${LIMIT[m]}%)`)
  }
  const tr = med(react, 'tbt', p)
  const td = med(dioxus, 'tbt', p)
  row.tbt = { r: tr, d: td, delta: td - tr, pass: td - tr <= 50 }
  if (!row.tbt.pass) misses.push(`${p} TBT +${fmt(td - tr)} ms (limit +50 ms)`)
  const cm = med(dioxus, 'cls', p)
  row.cls = { d: cm, max: Math.max(...pooled(dioxus, 'cls', p)), pass: cm <= 0.01 }
  if (!row.cls.pass) misses.push(`${p} CLS ${cm}`)
  row.cats = {}
  for (const [k, label] of [['a11y', 'Accessibility'], ['bp', 'Best practices'], ['seo', 'SEO']]) {
    const r = med(react, k, p)
    const d = med(dioxus, k, p)
    row.cats[k] = { r, d, pass: d >= r }
    if (d < r) misses.push(`${p} ${label} ${d} < React ${r}`)
  }
  const cr = med(react, 'cpu', p)
  const cdx = med(dioxus, 'cpu', p)
  const cdiff = (Math.abs(cr - cdx) / Math.min(cr, cdx)) * 100
  cpuRows.push({ page: p, react: cr, dioxus: cdx, diff: cdiff })
  if (cdiff > 5) cpuBad.push(p)
  rows.push(row)
}

const out = []
out.push('### Budgets, mobile, medians of 15 (Dioxus against React, same session)\n')
out.push('| Page | FCP ms (limit +5%) | LCP ms (+10%) | Ready ms (+5%) | Ready, repeat ms (+10%) | TBT ms (+50 ms) | CLS (0.01) | A11y / BP / SEO (not lower) | Verdict |')
out.push('| --- | --- | --- | --- | --- | --- | --- | --- | --- |')
const cell = (c) => `${fmt(c.r)} → ${fmt(c.d)} (${sgn(c.delta)}) ${c.pass ? '✅' : '❌'}`
for (const r of rows) {
  const cats = ['a11y', 'bp', 'seo'].map((k) => `${r.cats[k].r}→${r.cats[k].d}`).join(' / ')
  const catPass = ['a11y', 'bp', 'seo'].every((k) => r.cats[k].pass)
  const ok = ['fcp', 'lcp', 'ready', 'repeat'].every((m) => r[m].pass) && r.tbt.pass && r.cls.pass && catPass
  out.push(
    `| ${r.page} | ${cell(r.fcp)} | ${cell(r.lcp)}${r.lcp.note ? '†' : ''} | ${cell(r.ready)} | ${cell(r.repeat)} | ${fmt(r.tbt.r)} → ${fmt(r.tbt.d)} (${r.tbt.delta >= 0 ? '+' : ''}${fmt(r.tbt.delta)} ms) ${r.tbt.pass ? '✅' : '❌'} | ${r.cls.d.toFixed(3)} (highest ${r.cls.max.toFixed(3)}) ${r.cls.pass ? '✅' : '❌'} | ${cats} ${catPass ? '✅' : '❌'} | ${ok ? '**pass**' : '**MISS**'} |`,
  )
}
const ic = rows.find((r) => r.page === 'image-converter')
if (ic.icLcpLowest !== undefined) out.push('\n† Image Converter LCP is compared with React\'s lowest run median (budgets.md → "Noisy React runs"): React pooled ' + fmt(ic.icLcpPooled) + ' ms, lowest run median ' + fmt(ic.icLcpLowest) + ' ms.\n')
else out.push('\nImage Converter\'s React LCP spread stayed within 10%, so its pooled median is the reference (the "Noisy React runs" exception was not needed).\n')
out.push('### Session checks\n')
out.push('React run medians (a, b, c) and their spread, against twice the baseline noise (FCP 3.8%, LCP 10%, Ready 1.8%, repeat 9.6%):\n')
out.push('| Page | FCP spread | LCP spread | Ready spread | Repeat spread |')
out.push('| --- | --: | --: | --: | --: |')
for (const r of rows) {
  const f = (m) => `${r[`spread_${m}`].toFixed(1)}%${r[`spread_${m}`] > NOISE[m] ? ' ⚠' : ''}`
  out.push(`| ${r.page} | ${f('fcp')} | ${f('lcp')} | ${f('ready')} | ${f('repeat')} |`)
}
out.push('\nPooled mobile CPU index (Lighthouse benchmarkIndex), must differ by at most 5%:\n')
out.push('| Page | React | Dioxus | Difference |')
out.push('| --- | --: | --: | --: |')
for (const c of cpuRows) out.push(`| ${c.page} | ${fmt(c.react)} | ${fmt(c.dioxus)} | ${c.diff.toFixed(1)}%${c.diff > 5 ? ' ⚠' : ''} |`)
out.push('')
const sessionCounts = cpuBad.length === 0 && onlyIcLcpNoisy
out.push(`**Session ${sessionCounts ? 'counts' : 'is DISCARDED: measure again'}** (CPU index within 5% on every page, and no React number over twice its baseline noise except Image Converter's LCP; power and sleep are not checked here).`)
out.push(`Noisy React numbers: ${noisy.length ? noisy.map((n) => `${n.page} ${LABEL[n.metric]} ${n.spread.toFixed(1)}%`).join('; ') : 'none'}`)
out.push(`CPU index over 5%: ${cpuBad.length ? cpuBad.join(', ') : 'none'}`)
out.push(`Misses: ${misses.length ? '\n- ' + misses.join('\n- ') : 'none'}`)
// Is a miss noise? Each miss's three run medians per build: the Dioxus ones must all be over the limit's line.
const missCells = []
for (const r of rows) for (const m of Object.keys(LIMIT)) if (!r[m].pass) missCells.push([r.page, m])
if (missCells.length) {
  out.push('\n### Each miss, run by run (run medians of 5, runs a, b, c)\n')
  out.push('| Page | Metric | React a / b / c | Dioxus a / b / c | Dioxus over React, per run | Limit |')
  out.push('| --- | --- | --- | --- | --- | --- |')
  for (const [p, m] of missCells) {
    const rm = runMedians(react, m, p)
    const dm = runMedians(dioxus, m, p)
    const per = dm.map((d, i) => sgn(pct(d, rm[i]))).join(' / ')
    out.push(`| ${p} | ${LABEL[m]} | ${rm.map(fmt).join(' / ')} | ${dm.map(fmt).join(' / ')} | ${per} | +${LIMIT[m]}% |`)
  }
}
process.stdout.write(`${out.join('\n')}\n`)
