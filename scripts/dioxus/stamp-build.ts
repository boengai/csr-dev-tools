// Head-stamps a Dioxus build (issue 26, ADR-0035 §6). The tags of a Tool page
// are written by the React build's own function, so both builds stamp the same
// tags the same way. The home page gets the eight values of React's
// index.html, which that function cannot write: it gives three tags one title.
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

import { TOOL_ROUTES } from '../../src/constants/tool-routes.ts'
import { renderRouteHtml } from '../../vite-plugins/prerender.ts'
import { nameByContent } from './content-name.ts'
import { checkPage, earlyModules, homeEarly, withEarlyFetch } from './early-fetch.ts'
import { renderHeaders } from './headers.ts'
import { type HomeHead, readHomeHead } from './home-head.ts'
import { NOT_FOUND_PAGE, renderNotFoundPage } from './not-found-page.ts'
import { patchSplitLoader, reportFailedLoads } from './split-loader.ts'

type HeadTag = {
  /** The tag as renderRouteHtml matches it. */
  find: RegExp
  /** Any tag that claims to be this one, in any letter case, however its attributes are ordered or quoted. */
  claim: RegExp
  label: string
  write: (value: string) => string
}

const claimOf = (attribute: string, value: string): RegExp =>
  new RegExp(`<(?:meta|link)\\b[^>]*\\s${attribute}\\s*=\\s*(?:"${value}"|'${value}'|${value})(?=[\\s/>])`, 'gi')

const metaTag = (kind: 'name' | 'property', key: string): HeadTag => ({
  claim: claimOf(kind, key),
  find: new RegExp(`<meta ${kind}="${key}"[^>]*>`),
  label: key,
  write: (value) => `<meta ${kind}="${key}" content="${value}">`,
})

const HEAD_TAGS: Record<keyof HomeHead, HeadTag> = {
  canonical: {
    claim: claimOf('rel', 'canonical'),
    find: /<link rel="canonical"[^>]*>/,
    label: 'canonical',
    write: (value) => `<link rel="canonical" href="${value}">`,
  },
  description: metaTag('name', 'description'),
  ogDescription: metaTag('property', 'og:description'),
  ogTitle: metaTag('property', 'og:title'),
  ogUrl: metaTag('property', 'og:url'),
  title: {
    claim: /<title\b/gi,
    find: /<title>[^<]*<\/title>/,
    label: '<title>',
    write: (value) => `<title>${value}</title>`,
  },
  twitterDescription: metaTag('name', 'twitter:description'),
  twitterTitle: metaTag('name', 'twitter:title'),
}

const FIELDS = Object.keys(HEAD_TAGS) as Array<keyof HomeHead>

const escapeHtml = (text: string): string =>
  text.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

/**
 * The page with each of the eight tags in it, once. dx's page, from
 * crates/app/index.html, has only a <title> today, so a missing tag is added,
 * empty, for the stamping to fill.
 */
const withHeadTags = (html: string): string =>
  FIELDS.reduce((page, field) => {
    const tag = HEAD_TAGS[field]
    const added = tag.find.test(page) ? page : page.replace('</head>', () => `${tag.write('')}</head>`)
    if ((added.match(tag.claim)?.length ?? 0) > 1) {
      throw new Error(`[stamp] index.html would get two ${tag.label} tags: write it as ${tag.write('…')}`)
    }
    return added
  }, html)

const homePage = (template: string, head: HomeHead): string =>
  FIELDS.reduce((page, field) => {
    const tag = HEAD_TAGS[field]
    const written = tag.write(escapeHtml(head[field]))
    return page.replace(tag.find, () => written)
  }, template)

const routeOf = (key: string) => {
  const route = TOOL_ROUTES.find((candidate) => candidate.key === key)
  if (!route) throw new Error(`[stamp] ${key} is not a Tool in tool-routes.ts`)
  return route
}

const reactHomeHead = (): HomeHead => readHomeHead(readFileSync(new URL('../../index.html', import.meta.url), 'utf8'))

/** The ported Tools of a checkout: those with a crates/tools/<key> directory (ADR-0035 §6). */
export const portedKeys = (checkout: string): Array<string> =>
  readdirSync(join(checkout, 'crates/tools'), { withFileTypes: true })
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .sort()

/**
 * Writes into the build at `dist`: `tools/<key>/index.html` for each key, the
 * home page's head over `index.html`, `_headers` and the page a missing file under
 * `assets/` answers with. Every root stays empty.
 * It also makes the split loader report a module that fails to download, and
 * renames that script by a hash of its patched bytes, since `_headers` serves
 * `/assets/*` as immutable and the patch can change without dx's input moving.
 * Every page is rendered before anything is written, so a key or page it
 * refuses leaves the build as dx wrote it.
 */
export const stampBuild = (
  dist: string,
  keys: ReadonlyArray<string>,
  patch: (script: string) => string = reportFailedLoads,
): void => {
  const built = readFileSync(join(dist, 'index.html'), 'utf8')
  checkPage(built)
  const template = withHeadTags(built)
  const toolPages = keys.map(routeOf).map((route) => ({
    directory: join(dist, route.routePath),
    html: renderRouteHtml(withEarlyFetch(template, earlyModules(dist, route.key)), {
      description: route.seo.description,
      path: route.routePath,
      title: route.seo.title,
      url: route.routePath,
    }),
  }))
  const home = homePage(withEarlyFetch(template, homeEarly(dist)), reactHomeHead())
  const scripts = patchSplitLoader(dist, patch)
  const renames = scripts.map((file) => [file, nameByContent(dist, file)] as const)
  const renamed = (html: string): string => renames.reduce((text, [from, to]) => text.replaceAll(from, to), html)
  for (const { directory, html } of toolPages) {
    mkdirSync(directory, { recursive: true })
    writeFileSync(join(directory, 'index.html'), renamed(html))
  }
  writeFileSync(join(dist, 'index.html'), renamed(home))
  writeFileSync(join(dist, '_headers'), renderHeaders())
  mkdirSync(dirname(join(dist, NOT_FOUND_PAGE)), { recursive: true })
  writeFileSync(join(dist, NOT_FOUND_PAGE), renderNotFoundPage())
}
