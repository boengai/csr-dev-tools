// Medians per build over a session's one-round result files (mobile profile, home page), and each
// build's difference from React. Usage: node medians.mjs <dir> <react-label> <label>...
import { readdirSync, readFileSync } from 'node:fs'

const [dir, reactLabel, ...labels] = process.argv.slice(2)
const median = (values) => {
  const s = [...values].sort((a, b) => a - b)
  const n = s.length
  return n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2
}
const read = (label) => {
  const acc = { cpu: [], fcp: [], lcp: [], ready: [], repeat: [], result: [], tbt: [] }
  for (const file of readdirSync(dir).filter((f) => f.startsWith(`${label}-`) && f.endsWith('.json'))) {
    const j = JSON.parse(readFileSync(`${dir}/${file}`, 'utf8'))
    const m = j.lighthouse.home.mobile
    acc.cpu.push(...m.benchmarkIndex.runs)
    acc.fcp.push(...m.metrics.fcp.runs)
    acc.lcp.push(...m.metrics.lcp.runs)
    acc.tbt.push(...m.metrics.tbt.runs)
    const u = j.usable.home
    acc.ready.push(...u.ready.runs)
    acc.result.push(...u.firstResult.runs)
    acc.repeat.push(...u.repeatReady.runs)
  }
  return acc
}
const react = read(reactLabel)
const names = { cpu: 'CPU index', fcp: 'FCP', lcp: 'LCP', ready: 'Ready', repeat: 'Ready, repeat', result: 'First result', tbt: 'TBT' }
const pct = (a, b) => `${a >= b ? '+' : ''}${(((a - b) / b) * 100).toFixed(1)}%`
const row = (metric, cells) => `| ${names[metric]} | ${cells.join(' | ')} |`
console.log(`| Metric | ${[reactLabel, ...labels].join(' | ')} |`)
console.log(`| --- | ${[reactLabel, ...labels].map(() => '--:').join(' | ')} |`)
const builds = labels.map((l) => [l, read(l)])
for (const metric of ['fcp', 'lcp', 'ready', 'result', 'repeat', 'tbt', 'cpu']) {
  const base = median(react[metric])
  const cells = [Math.round(base).toLocaleString('en-US')]
  for (const [, data] of builds) {
    const value = median(data[metric])
    cells.push(`${Math.round(value).toLocaleString('en-US')}${metric === 'tbt' || metric === 'cpu' ? '' : ` (${pct(value, base)})`}`)
  }
  console.log(row(metric, cells))
}
console.log(`n = ${react.fcp.length} per build`)
