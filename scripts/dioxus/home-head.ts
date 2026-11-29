// Reads the home page's head text from index.html (ADR-0035 §6): the eight
// tags vite-plugins/prerender.ts's renderRouteHtml replaces on a Tool page.
// That file can't be imported here (its imports need Vite), so its tag list
// is restated, with the same patterns.

export type HomeHead = {
  canonical: string
  description: string
  ogDescription: string
  ogTitle: string
  ogUrl: string
  title: string
  twitterDescription: string
  twitterTitle: string
}

type TagRule = {
  // The attribute holding the value; none for <title>, whose value is its text.
  attribute?: 'content' | 'href'
  label: string
  pattern: RegExp
}

const TAGS: Record<keyof HomeHead, TagRule> = {
  canonical: { attribute: 'href', label: 'canonical', pattern: /<link rel="canonical"[^>]*>/g },
  description: { attribute: 'content', label: 'description', pattern: /<meta name="description"[^>]*>/g },
  ogDescription: { attribute: 'content', label: 'og:description', pattern: /<meta property="og:description"[^>]*>/g },
  ogTitle: { attribute: 'content', label: 'og:title', pattern: /<meta property="og:title"[^>]*>/g },
  ogUrl: { attribute: 'content', label: 'og:url', pattern: /<meta property="og:url"[^>]*>/g },
  title: { label: '<title>', pattern: /<title>([^<]*)<\/title>/g },
  twitterDescription: {
    attribute: 'content',
    label: 'twitter:description',
    pattern: /<meta name="twitter:description"[^>]*>/g,
  },
  twitterTitle: { attribute: 'content', label: 'twitter:title', pattern: /<meta name="twitter:title"[^>]*>/g },
}

// A Map, not an object literal: `constructor` and the like must not resolve.
const NAMED_ENTITIES: ReadonlyMap<string, string> = new Map([
  ['amp', '&'],
  ['apos', "'"],
  ['gt', '>'],
  ['lt', '<'],
  ['quot', '"'],
])

// Whether a numeric reference is text a browser reads as itself. Controls are
// out (a browser reads &#128;–&#159; as windows-1252, &#128; as the euro), as
// are NUL, lone surrogates and anything past Unicode. Tab and newlines stay.
const isPlainCharacter = (code: number): boolean =>
  code === 0x09 ||
  code === 0x0a ||
  code === 0x0d ||
  (code >= 0x20 && code < 0x7f) ||
  (code > 0x9f && code < 0xd800) ||
  (code > 0xdfff && code <= 0x10ffff)

// The HTML spec's legacy entity names: a browser decodes these even without
// their `;` (in text, `&copy 2026` is "© 2026", `&notice` is "¬ice").
const LEGACY_ENTITY_NAMES: ReadonlyArray<string> = [
  'AElig',
  'AMP',
  'Aacute',
  'Acirc',
  'Agrave',
  'Aring',
  'Atilde',
  'Auml',
  'COPY',
  'Ccedil',
  'ETH',
  'Eacute',
  'Ecirc',
  'Egrave',
  'Euml',
  'GT',
  'Iacute',
  'Icirc',
  'Igrave',
  'Iuml',
  'LT',
  'Ntilde',
  'Oacute',
  'Ocirc',
  'Ograve',
  'Oslash',
  'Otilde',
  'Ouml',
  'QUOT',
  'REG',
  'THORN',
  'Uacute',
  'Ucirc',
  'Ugrave',
  'Uuml',
  'Yacute',
  'aacute',
  'acirc',
  'acute',
  'aelig',
  'agrave',
  'amp',
  'aring',
  'atilde',
  'auml',
  'brvbar',
  'ccedil',
  'cedil',
  'cent',
  'copy',
  'curren',
  'deg',
  'divide',
  'eacute',
  'ecirc',
  'egrave',
  'eth',
  'euml',
  'frac12',
  'frac14',
  'frac34',
  'gt',
  'iacute',
  'icirc',
  'iexcl',
  'igrave',
  'iquest',
  'iuml',
  'laquo',
  'lt',
  'macr',
  'micro',
  'middot',
  'nbsp',
  'not',
  'ntilde',
  'oacute',
  'ocirc',
  'ograve',
  'ordf',
  'ordm',
  'oslash',
  'otilde',
  'ouml',
  'para',
  'plusmn',
  'pound',
  'quot',
  'raquo',
  'reg',
  'sect',
  'shy',
  'sup1',
  'sup2',
  'sup3',
  'szlig',
  'thorn',
  'times',
  'uacute',
  'ucirc',
  'ugrave',
  'uml',
  'uuml',
  'yacute',
  'yen',
  'yuml',
]

// The registry holds text, not HTML, so entities are decoded. Only the ones
// with one obvious meaning: anything else fails rather than being guessed at.
// An `&` a browser shows as itself (`R&D`, `?a=1&view=grid`) stays text.
// One a browser would decode without its `;` (`&#38 `, `&amp `) is refused:
// copying those rules is not worth it for a file we write ourselves.
// Where a value sits changes one rule: in an attribute, a browser leaves a
// legacy name without its `;` alone when `=` or a letter or digit follows it,
// so `?a=1&copy=2` is a URL there, but `&copy=2` in <title> is "©=2".
const decodeEntities = (value: string, place: 'attribute' | 'text'): string =>
  value.replace(
    /&(?:(#x[0-9a-f]+|#[0-9]+|[a-z][a-z0-9]*);|(#)|([a-z][a-z0-9]*))/gi,
    (entity, name: string | undefined, _hash: string | undefined, word: string | undefined, offset: number) => {
      if (word !== undefined) {
        // The browser takes the longest legacy name the word starts with.
        const legacy = LEGACY_ENTITY_NAMES.filter((candidate) => word.startsWith(candidate)).sort(
          (a, b) => b.length - a.length,
        )[0]
        if (legacy === undefined) return entity
        const next = value[offset + 1 + legacy.length] ?? ''
        if (place === 'attribute' && /[=a-z0-9]/i.test(next)) return entity
        throw new Error(`index.html uses &${legacy} without its semicolon: end it with ; or write &amp;`)
      }
      if (name === undefined) {
        const reference = value.slice(offset).match(/^&#x?[0-9a-f]*/i)?.[0] ?? entity
        throw new Error(`index.html uses ${reference} without its semicolon: end it with ; or write &amp;`)
      }
      if (name.startsWith('#')) {
        const hex = name[1] === 'x' || name[1] === 'X'
        const code = Number.parseInt(name.slice(hex ? 2 : 1), hex ? 16 : 10)
        if (!isPlainCharacter(code)) {
          throw new Error(`index.html uses the entity ${entity}, which is not a character`)
        }
        return String.fromCodePoint(code)
      }
      const text = NAMED_ENTITIES.get(name)
      if (text === undefined) throw new Error(`index.html uses the entity ${entity}: write the character itself`)
      return text
    },
  )

// Drops each comment. Comments and tags are scanned in one pass, so a
// `<!--` inside a quoted value is seen as part of its tag: that fails, since
// cutting it out would change the value without a word.
const withoutComments = (html: string): string =>
  html.replace(/<!--[\s\S]*?-->|<[^>]*>/g, (markup) => {
    if (markup.startsWith('<!--')) return ''
    if (markup.includes('<!--')) throw new Error(`index.html has <!-- inside a tag: ${markup.slice(0, 60)}`)
    return markup
  })

// The head's own markup: a tag in a comment or in the body neither counts
// nor reads.
const headOf = (html: string): string => {
  const head = withoutComments(html).match(/<head\b[^>]*>([\s\S]*?)<\/head>/i)?.[1]
  if (head === undefined) throw new Error('index.html has no <head>')
  return head
}

const readTag = (head: string, { attribute, label, pattern }: TagRule): string => {
  const matches = [...head.matchAll(pattern)]
  const match = matches.length === 1 ? matches[0] : undefined
  if (match === undefined) throw new Error(`index.html has ${matches.length} ${label} tags, not one`)
  const value = attribute === undefined ? match[1] : match[0].match(new RegExp(`\\s${attribute}="([^"]*)"`))?.[1]
  if (value === undefined) throw new Error(`the ${label} tag in index.html has no ${attribute}`)
  const text = decodeEntities(value, attribute === undefined ? 'text' : 'attribute')
  if (text.trim() === '') throw new Error(`the ${label} tag in index.html is blank`)
  return text
}

export const readHomeHead = (html: string): HomeHead => {
  const head = headOf(html)
  return {
    canonical: readTag(head, TAGS.canonical),
    description: readTag(head, TAGS.description),
    ogDescription: readTag(head, TAGS.ogDescription),
    ogTitle: readTag(head, TAGS.ogTitle),
    ogUrl: readTag(head, TAGS.ogUrl),
    title: readTag(head, TAGS.title),
    twitterDescription: readTag(head, TAGS.twitterDescription),
    twitterTitle: readTag(head, TAGS.twitterTitle),
  }
}
