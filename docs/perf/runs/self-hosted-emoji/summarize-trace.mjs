// Pooled results of trace-load.mjs (docs/perf/first-load-timing.md), one build against another, per page.
//   node docs/perf/runs/self-hosted-emoji/summarize-trace.mjs <dir> <prefix> <first build> <second build>
// Reads every `<prefix>-<build>-*.json` in <dir>: for each page, the median (lowest-highest) of FCP, Ready, Ready
// minus FCP, and when the loading emoji's response ended, then the second build's change in the medians.
import { readdirSync, readFileSync } from 'node:fs'

const [dir, prefix, first, second] = process.argv.slice(2)
if (!second) throw new Error('usage: summarize-trace.mjs <dir> <prefix> <first build> <second build>')
const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b)
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const whole = (n) => Math.round(n).toLocaleString('en-US')
const cell = (xs) => `${whole(median(xs))} (${whole(Math.min(...xs))}-${whole(Math.max(...xs))})`
const load = (build, page) =>
  readdirSync(dir)
    .filter((f) => f.startsWith(`${prefix}-${build}-`) && f.endsWith('.json'))
    .map((f) => JSON.parse(readFileSync(`${dir}/${f}`, 'utf8')))
    .filter((d) => d.page === page)
    .flatMap((d) => d.results)
const emoji = (r) => r.snapshot.resources.find((x) => /notoemoji|(?:flying-saucer|robot|thinking-face)-dxh/.test(x.name))

console.log('| Page | Build | Loads | FCP | Ready | Ready minus FCP | Emoji response ended | Emoji transfer (B) |')
console.log('| --- | --- | --: | --: | --: | --: | --: | --: |')
const got = {}
for (const page of ['/', '/tools/json-formatter/']) {
  for (const build of [first, second]) {
    const rs = load(build, page)
    const fcp = rs.map((r) => r.snapshot.fcp)
    const ready = rs.map((r) => r.ready)
    const gap = rs.map((r) => r.ready - r.snapshot.fcp)
    const seen = rs.map(emoji).filter(Boolean)
    const ended = seen.map((x) => x.responseEnd)
    const bytes = seen.map((x) => x.transfer || x.encodedBody).filter(Boolean)
    got[build] = { fcp, gap, ready }
    console.log(
      `| ${page} | ${build} | ${rs.length} | ${cell(fcp)} | ${cell(ready)} | ${cell(gap)} | ${ended.length ? cell(ended) : 'blocked'} | ${bytes.length ? cell(bytes) : 'not exposed (another origin)'} |`,
    )
  }
  const a = got[first]
  const b = got[second]
  const change = (x, y) => whole(median(y) - median(x))
  console.log(
    `| ${page} | **change** | | ${change(a.fcp, b.fcp)} | ${change(a.ready, b.ready)} (${(((median(b.ready) - median(a.ready)) / median(a.ready)) * 100).toFixed(1)}%) | ${change(a.gap, b.gap)} | | |`,
  )
}
