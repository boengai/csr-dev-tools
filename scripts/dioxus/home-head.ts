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

// The registry holds text, not HTML, so entities are decoded. Only the ones
// with one obvious meaning: anything else fails rather than being guessed at.
// A bare `&` (before a space, say) is text; one that starts a reference must
// end it with `;`, since a browser's rules for the rest are not worth copying.
const decodeEntities = (value: string): string =>
  value.replace(
    /&(?:(#x[0-9a-f]+|#[0-9]+|[a-z][a-z0-9]*);|(?=[#a-z]))/gi,
    (entity, name: string | undefined, offset: number) => {
      if (name === undefined) {
        const start = value.slice(offset).match(/^&#?[a-z0-9]*/i)?.[0] ?? entity
        throw new Error(`index.html uses ${start} without its semicolon: end it with ; or write &amp;`)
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

// The head's own markup: a tag in a comment or in the body neither counts
// nor reads.
const headOf = (html: string): string => {
  const head = html.replace(/<!--[\s\S]*?-->/g, '').match(/<head\b[^>]*>([\s\S]*?)<\/head>/i)?.[1]
  if (head === undefined) throw new Error('index.html has no <head>')
  return head
}

const readTag = (head: string, { attribute, label, pattern }: TagRule): string => {
  const matches = [...head.matchAll(pattern)]
  const match = matches.length === 1 ? matches[0] : undefined
  if (match === undefined) throw new Error(`index.html has ${matches.length} ${label} tags, not one`)
  const value = attribute === undefined ? match[1] : match[0].match(new RegExp(`\\s${attribute}="([^"]*)"`))?.[1]
  if (value === undefined) throw new Error(`the ${label} tag in index.html has no ${attribute}`)
  const text = decodeEntities(value)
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
