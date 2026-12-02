// What `main`'s `generateOgMetaTags` (`src/utils/og-tags.ts`) and `getDomain` (`OgPreview.tsx`) answer, that
// logic-og-preview is held to (tests/javascript.rs). Regenerate the corpus with Node:
//   node crates/logic/og-preview/tests/javascript/corpus.mjs > crates/logic/og-preview/tests/javascript/corpus.json
//
// `og-tags.ts` imports `./string-escape` without an extension, which Node does not resolve, so a hook adds `.ts`
// to a relative import that has none. The code that runs is `main`'s own.
import { register } from 'node:module'

register(
  'data:text/javascript,' +
    encodeURIComponent(`
export async function resolve(specifier, context, next) {
  const relative = specifier.startsWith('./') || specifier.startsWith('../')
  return next(relative && !/\\.[cm]?[jt]s$/.test(specifier) ? specifier + '.ts' : specifier, context)
}`),
  import.meta.url,
)

const { generateOgMetaTags } = await import('../../../../../src/utils/og-tags.ts')

// `getDomain` is not exported by `OgPreview.tsx`, so it is copied here, character for character
// (`src/components/feature/data/OgPreview.tsx`, lines 14-20).
const getDomain = (url) => {
  try {
    return new URL(url).hostname
  } catch {
    return url || 'example.com'
  }
}

// Seeded, so the corpus is the same on every run.
let seed = 20261203
const next = (limit) => {
  seed = (seed * 1664525 + 1013904223) % 4294967296
  return Math.floor((seed / 4294967296) * limit)
}
const pick = (items) => items[next(items.length)]

// What a field can hold: nothing, spaces, markup and the marks that close an attribute, entities (which
// escape again), non-ASCII at each UTF-8 length, emoji, controls, and URLs of each kind.
const TEXTS = [
  '', ' ', '  ', '\t', '\n', 'a', 'My Awesome Page', 'A great page about awesome things', 'Example',
  '&', '<', '>', '"', "'", '`', '&amp;', '&lt;', '&#39;', '&#x27;', '&quot;', '&apos;', '&unknown;', '&&', '<>',
  'A & B', 'Tom & Jerry "show" <script>', '<script>alert(1)</script>', '" onload="alert(1)', "' onload='x",
  '"><img src=x onerror=alert(1)>', '-->', '\\', '\\"', '/', '%', '%41', '\u0000', '\u0007', '\u007f', '\u0085', '\ufeff',
  '\u2028', '\u2029', '\u00a0', 'é', 'ß', 'こんにちは', '漢字', '€', '😀', '🖼️ Image Preview', 'e\u0301', '\u{10ffff}',
  'line one\nline two', 'tab\there', 'a'.repeat(40),
]
const URLS = [
  'https://example.com', 'https://example.com/page', 'https://example.com/image.png', 'http://example.com', 'HTTPS://EXAMPLE.COM/A',
  'https://sub.example.com:8080/a/b?c=d#e', 'https://user:pass@example.com/', 'https://user@Example.COM:443/', 'https://example.com:80/',
  'http://example.com:80/', 'http://localhost:3000', 'http://127.0.0.1/', 'http://0x7f.1/', 'http://[::1]/', 'http://[::1]:8080/x',
  'http://[2001:DB8::1]/', 'https://münchen.de/', 'https://xn--mnchen-3ya.de/', 'https://例え.jp/', 'https://EXAMPLE.com./', 'https://a..b/',
  'https://exa mple.com/', 'https://exa%20mple.com/', 'https://a_b.example.com/', 'https://-a.com/', 'https://256.256.256.256/',
  'https://1.2.3/', 'https://1.2.3.4.5/', 'https://999999999999/', 'ftp://ftp.example.com/f', 'ws://x.y/z', 'wss://x.y:9/z',
  'file:///etc/hosts', 'file://host/share', 'file:///C:/x', 'mailto:a@b.c', 'tel:+123', 'data:text/plain,hi', 'javascript:alert(1)',
  'blob:https://example.com/uuid', 'about:blank', 'urn:isbn:1', 'custom://host/path', 'custom:/path', 'custom:path',
  'http://', 'https://', 'https:///', 'https://:80/', 'http:/example.com', 'http:example.com', 'http//example.com', '//example.com/x',
  'example.com', 'example.com/page', 'www.example.com', '/relative/path', './x', '../x', '?q=1', '#h', 'not a url', ' https://example.com',
  'https://example.com ', '\thttps://example.com\n', 'https://exa\tmple.com', 'https://ex\nample.com', ' ', '', ':', 'a:', 'a:b', '1:2',
  'https://example.com/%zz', 'https://[::1', 'https://[:::1]/', 'https://ex<ample.com/', 'https://ex>ample.com/', 'https://ex^ample.com/',
  'https://ex|ample.com/', 'https://ex%ample.com/', 'https://ex#ample.com/', 'https://ex?ample.com/', 'https://ex\\ample.com/',
  'HTTP://Ex.Com', 'http://EX.COM:0/', 'http://ex.com:65535/', 'http://ex.com:65536/', 'http://ex.com:abc/', 'http://ex.com:-1/',
  'https://😀.com/', 'https://ß.de/', 'https://Σ.gr/', 'https://faß.de/', 'https://ǆ.com/', 'https://a\u00adb.com/', 'https://ａｂｃ.com/',
  'https://example。com/', 'https://example．com/', 'https://%41.com/', 'https://a%2Eb.com/',
]
const pool = [...TEXTS, ...URLS]

const config = (fields) => ({ description: '', image: '', siteName: '', title: '', url: '', ...fields })
const FIELDS = ['description', 'image', 'siteName', 'title', 'url']

const configs = []
// Each field alone with each text, and every field present or absent (the 32 forms), with a fixed and a random text.
for (const field of FIELDS) for (const text of pool) configs.push(config({ [field]: text }))
for (let mask = 0; mask < 32; mask += 1) {
  const fields = {}
  FIELDS.forEach((field, at) => {
    if (mask & (1 << at)) fields[field] = 'x'
  })
  configs.push(config(fields))
  const random = {}
  FIELDS.forEach((field, at) => {
    if (mask & (1 << at)) random[field] = pick(pool)
  })
  configs.push(config(random))
}
// Random forms: each field a text, empty or not.
for (let i = 0; i < 500; i += 1) {
  const fields = {}
  for (const field of FIELDS) if (next(3) > 0) fields[field] = pick(pool)
  configs.push(config(fields))
}
// The full form of `main`'s spec.
configs.push(
  config({
    description: 'A great page about awesome things',
    image: 'https://example.com/image.png',
    siteName: 'Example',
    title: 'My Awesome Page',
    url: 'https://example.com/page',
  }),
)

const tags = configs.map((fields) => ({ config: fields, tags: generateOgMetaTags(fields) }))
const domains = pool.map((url) => ({ url, domain: getDomain(url) }))
// URLs the corpus builds: a scheme and a host, each of a few kinds, so that the parts meet in ways the lists do not.
const SCHEMES = ['http', 'https', 'file', 'ftp', 'ws', 'custom', 'mailto', '']
const HOSTS = ['example.com', 'EXAMPLE.com', 'a.b.c', 'ex ample', '', 'ex_ample', '1.2.3.4', '[::1]', 'münchen.de', 'user@host', 'host:80', 'host:99999', '😀', '.', 'a b']
for (const scheme of SCHEMES) {
  for (const host of HOSTS) {
    for (const separator of ['://', ':/', ':', '///']) {
      const url = `${scheme}${scheme ? separator : ''}${host}/p`
      domains.push({ url, domain: getDomain(url) })
    }
  }
}

console.log(`{"tags":[\n${tags.map((row) => JSON.stringify(row)).join(',\n')}\n],\n"domains":[\n${domains.map((row) => JSON.stringify(row)).join(',\n')}\n]}`)
