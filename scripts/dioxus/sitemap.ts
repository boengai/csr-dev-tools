// The sitemap of a Dioxus build, written by the stamper from the Tool routes
// it stamps, and the check that it lists what the pages declare. Each URL is
// a page's own canonical, so the sitemap cannot drift from the Tool list.
// No <lastmod>: the build has no date for a page that is true of that page,
// and a made-up one is worse than none.
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

import { appHomeHead } from './app-home-head.ts'
import { SITE_ORIGIN } from './site.ts'
import { TOOL_ROUTES } from './tool-routes.ts'

const NAMESPACE = 'http://www.sitemaps.org/schemas/sitemap/0.9'

const escapeXml = (text: string): string =>
  text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;')

/** The canonical URL of a Tool's page, as renderRouteHtml writes it. */
export const toolUrl = (canonicalPath: string): string => `${SITE_ORIGIN}${canonicalPath}`

/** The home page's canonical, from crates/app/index.html, then one URL for each Tool's canonical path. */
export const sitemapUrls = (canonicalPaths: ReadonlyArray<string>): Array<string> => [
  appHomeHead().canonical,
  ...canonicalPaths.map(toolUrl),
]

export const renderSitemap = (urls: ReadonlyArray<string>): string =>
  `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="${NAMESPACE}">\n${urls
    .map((url) => `  <url>\n    <loc>${escapeXml(url)}</loc>\n  </url>\n`)
    .join('')}</urlset>\n`

const LOC = /<loc>([^<]*)<\/loc>/g
const CANONICAL = /<link rel="canonical" href="([^"]*)"/

const unescapeXml = (text: string): string =>
  text
    .replace(/&quot;/g, '"')
    .replace(/&gt;/g, '>')
    .replace(/&lt;/g, '<')
    .replace(/&amp;/g, '&')

const canonicalOf = (file: string): string | undefined => CANONICAL.exec(readFileSync(file, 'utf8'))?.[1]

/** `a` and `b` as sets: what each lacks of the other, named. */
const differences = (what: string, against: string, a: Iterable<string>, b: ReadonlySet<string>): Array<string> => {
  const missing = [...a].filter((url) => !b.has(url))
  return missing.map((url) => `${url} is ${what}, but not ${against}`)
}

/**
 * Every problem with the sitemap of the build at `dist`: its URLs are not each listed once, are not the
 * canonicals of the build's pages (the home page and each `tools/<key>/index.html`) and the Tool routes of
 * tool-routes.ts, or `robots.txt` does not point at it.
 */
export const checkSitemap = (dist: string): Array<string> => {
  const problems: Array<string> = []
  const sitemapFile = join(dist, 'sitemap.xml')
  if (!existsSync(sitemapFile)) return [`${sitemapFile} does not exist`]
  const listed = [...readFileSync(sitemapFile, 'utf8').matchAll(LOC)].map((match) => unescapeXml(match[1] ?? ''))
  const listedSet = new Set(listed)
  for (const url of listedSet)
    if (listed.filter((other) => other === url).length > 1) problems.push(`${url} is listed twice`)

  const declared = new Set<string>()
  const pages: Array<[string, string]> = [['index.html', join(dist, 'index.html')]]
  const toolsDir = join(dist, 'tools')
  if (existsSync(toolsDir)) {
    for (const entry of readdirSync(toolsDir, { withFileTypes: true }).filter((e) => e.isDirectory())) {
      pages.push([`tools/${entry.name}/index.html`, join(toolsDir, entry.name, 'index.html')])
    }
  }
  for (const [name, file] of pages) {
    const canonical = existsSync(file) ? canonicalOf(file) : undefined
    if (canonical === undefined) problems.push(`${name} declares no canonical`)
    else declared.add(canonical)
  }
  problems.push(...differences('a page canonical', 'in sitemap.xml', declared, listedSet))
  problems.push(...differences('in sitemap.xml', 'the canonical of a page', listedSet, declared))

  const registry = new Set(sitemapUrls(TOOL_ROUTES.map((route) => route.canonicalPath)))
  problems.push(...differences('a registry route', 'in sitemap.xml', registry, listedSet))
  problems.push(...differences('in sitemap.xml', 'a registry route', listedSet, registry))

  const robotsFile = join(dist, 'robots.txt')
  const robots = existsSync(robotsFile) ? readFileSync(robotsFile, 'utf8') : ''
  const pointed = [...robots.matchAll(/^Sitemap:[ \t]*(\S+)[ \t]*$/gim)].map((match) => match[1])
  const want = `${SITE_ORIGIN}/sitemap.xml`
  if (!pointed.includes(want)) problems.push(`robots.txt has no "Sitemap: ${want}" line`)
  return problems
}
