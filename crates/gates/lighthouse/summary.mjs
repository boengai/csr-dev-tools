// Prints a Markdown table of the scores in the Lighthouse reports under <dir>/<form factor>/.lighthouseci
// (crates/gates/scripts/lighthouse.sh), and under it the audits that failed in the two categories that
// block a merge. Usage: node summary.mjs <dir>
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

const CATEGORIES = ['performance', 'accessibility', 'best-practices', 'seo']
const BLOCKING = ['accessibility', 'seo']

const dir = process.argv[2]
if (!dir) {
  process.stderr.write('usage: summary.mjs <dir>\n')
  process.exit(2)
}

const out = []
const failed = []
out.push(
  '| Form factor | Page | Performance | Accessibility | Best practices | SEO |',
  '| --- | --- | --: | --: | --: | --: |',
)
for (const formFactor of ['desktop', 'mobile']) {
  const reports = join(dir, formFactor, '.lighthouseci')
  if (!existsSync(reports)) continue
  for (const name of readdirSync(reports)
    .filter((file) => /^lhr-.*\.json$/.test(file))
    .sort()) {
    const report = JSON.parse(readFileSync(join(reports, name), 'utf8'))
    const path = new URL(report.finalDisplayedUrl ?? report.finalUrl).pathname
    const scores = CATEGORIES.map((id) => {
      const score = report.categories[id]?.score
      return score === null || score === undefined ? 'n/a' : Math.round(score * 100)
    })
    out.push(`| ${formFactor} | \`${path}\` | ${scores.join(' | ')} |`)
    for (const id of BLOCKING) {
      for (const ref of report.categories[id]?.auditRefs ?? []) {
        const audit = report.audits[ref.id]
        if (ref.weight > 0 && audit.score !== null && audit.score < 1) {
          failed.push(
            `- ${formFactor} \`${path}\`, ${id}: \`${ref.id}\` (score ${audit.score}, weight ${ref.weight}): ${audit.title}`,
          )
        }
      }
    }
  }
}
if (failed.length > 0) out.push('', 'Audits below 1 in the accessibility and SEO categories:', ...failed)
process.stdout.write(`${out.join('\n')}\n`)
