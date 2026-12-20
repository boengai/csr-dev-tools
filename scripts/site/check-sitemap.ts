// Fails when the sitemap of a Dioxus build lists other URLs than its pages
// declare as canonical and the registry routes (gates.md → "Sitemap").
// Usage: node scripts/dioxus/check-sitemap.ts <dist-dioxus>
import { resolve } from 'node:path'

import { checkSitemap } from './sitemap.ts'

const [dist] = process.argv.slice(2)
if (!dist) {
  process.stderr.write('usage: check-sitemap.ts <dist-dioxus>\n')
  process.exit(2)
}

const problems = checkSitemap(resolve(dist))
if (problems.length > 0) {
  process.stderr.write(
    `check-sitemap: ${dist} has ${problems.length} problem(s):\n${problems.map((p) => `  ${p}\n`).join('')}`,
  )
  process.exit(1)
}
process.stdout.write(`check-sitemap: ${dist}: sitemap.xml lists each page's canonical and each registry route\n`)
