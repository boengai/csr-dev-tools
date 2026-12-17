// The head of one Tool page, written over the eight tags of a template.
import { SITE_ORIGIN } from './site.ts'

export type RouteHead = {
  description: string
  path: string
  title: string
  url: string
}

const escapeHtml = (str: string): string =>
  str.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;')

// Replace exactly one tag, throwing when the template no longer contains it so
// a renamed/removed tag in crates/app/index.html fails the build instead of
// silently shipping the home page's metadata on every tool route. A function replacer
// is used so `$&`, `$'`, `$1`… inside titles are inserted literally.
const replaceTag = (html: string, pattern: RegExp, replacement: string, label: string): string => {
  if (!pattern.test(html)) {
    throw new Error(`[stamp] index.html is missing the expected ${label} tag`)
  }
  return html.replace(pattern, () => replacement)
}

export const renderRouteHtml = (template: string, route: RouteHead): string => {
  const title = escapeHtml(route.title)
  const description = escapeHtml(route.description)
  const url = `${SITE_ORIGIN}${route.url}`

  const replacements: Array<[RegExp, string, string]> = [
    [/<title>[^<]*<\/title>/, `<title>${title}</title>`, '<title>'],
    [/<meta name="description"[^>]*>/, `<meta name="description" content="${description}">`, 'description'],
    [/<meta property="og:title"[^>]*>/, `<meta property="og:title" content="${title}">`, 'og:title'],
    [
      /<meta property="og:description"[^>]*>/,
      `<meta property="og:description" content="${description}">`,
      'og:description',
    ],
    [/<meta property="og:url"[^>]*>/, `<meta property="og:url" content="${url}">`, 'og:url'],
    [/<meta name="twitter:title"[^>]*>/, `<meta name="twitter:title" content="${title}">`, 'twitter:title'],
    [
      /<meta name="twitter:description"[^>]*>/,
      `<meta name="twitter:description" content="${description}">`,
      'twitter:description',
    ],
    [/<link rel="canonical"[^>]*>/, `<link rel="canonical" href="${url}">`, 'canonical'],
  ]

  return replacements.reduce(
    (html, [pattern, replacement, label]) => replaceTag(html, pattern, replacement, label),
    template,
  )
}
