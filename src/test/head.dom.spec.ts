/**
 * The head and the public files it names (issue #324). Each check reads the
 * real files, so a declared type, size or path that drifts from the file it
 * names fails here rather than on a crawler's preview. Both files go through
 * a real parser (jsdom's DOMParser), so a commented-out tag, a look-alike
 * attribute such as `data-href`, or XML a browser would reject can't pass.
 */
import { readFileSync, statSync } from 'node:fs'
import { resolve } from 'node:path'

import { describe, expect, it } from 'vitest'

const ROOT = resolve(import.meta.dirname, '..', '..')
const SITE_ORIGIN = 'https://csr-dev-tools.pages.dev'
const page = new DOMParser().parseFromString(readFileSync(resolve(ROOT, 'index.html'), 'utf-8'), 'text/html')
/** Only `<head>`: a tag that strays into `<body>` is not head metadata. */
const head = page.head
const browserConfig = new DOMParser().parseFromString(
  readFileSync(resolve(ROOT, 'public', 'browserconfig.xml'), 'utf-8'),
  'application/xml',
)

const meta = (attr: 'name' | 'property', key: string): string | undefined =>
  [...head.querySelectorAll('meta')].find((tag) => tag.getAttribute(attr) === key)?.getAttribute('content') ?? undefined

const jsonLdBlocks = (): Array<string> =>
  [...head.querySelectorAll('script')]
    .filter((script) => script.getAttribute('type') === 'application/ld+json')
    .map((script) => script.textContent ?? '')

/** Every string inside a parsed JSON value. */
const jsonStrings = (value: unknown): Array<string> =>
  typeof value === 'string'
    ? [value]
    : value && typeof value === 'object'
      ? Object.values(value).flatMap(jsonStrings)
      : []

/**
 * The public file a URL on the site's own origin names. An empty or relative
 * URL fails here, so a missing tag can't resolve to `public/` itself. A query
 * or fragment (`?v=2` cache-busting) is not part of the file's name.
 */
const publicFile = (url: string): string => {
  const path = url.startsWith(SITE_ORIGIN) ? url.slice(SITE_ORIGIN.length) : url
  expect(path, `${JSON.stringify(url)} names a file on the site`).toMatch(/^\/[^/]/)
  return resolve(ROOT, 'public', decodeURIComponent(new URL(path, SITE_ORIGIN).pathname).slice(1))
}

/** Whether a path is a regular file; a directory such as `/favicon` is not. */
const isFile = (path: string): boolean => statSync(path, { throwIfNoEntry: false })?.isFile() ?? false

/** The format a file's bytes have, whatever its name says. */
const fileFormat = (file: string): 'ico' | 'png' | 'svg' | 'unknown' => {
  const bytes = readFileSync(file)
  if (bytes.subarray(0, 4).equals(Buffer.from([0x00, 0x00, 0x01, 0x00]))) return 'ico'
  if (bytes.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))) return 'png'
  if (/<svg\b/.test(bytes.toString('utf-8'))) return 'svg'
  return 'unknown'
}

const pngSize = (file: string): { height: number; width: number } => {
  expect(fileFormat(file), `${file} is a PNG`).toBe('png')
  const bytes = readFileSync(file)
  return { height: bytes.readUInt32BE(20), width: bytes.readUInt32BE(16) }
}

describe('the head and the files it names', () => {
  it('parses every JSON-LD block', () => {
    const blocks = jsonLdBlocks()
    expect(blocks.length).toBeGreaterThan(0)
    for (const json of blocks) {
      expect(() => JSON.parse(json)).not.toThrow()
      expect(JSON.parse(json)).toMatchObject({ '@context': 'https://schema.org' })
    }
    // The site's own entry: a WebApplication with its name, URL and description.
    const app = blocks.map((json) => JSON.parse(json)).find((data) => data['@type'] === 'WebApplication')
    expect(app, 'a WebApplication block').toBeDefined()
    expect(app).toMatchObject({ name: expect.any(String), url: `${SITE_ORIGIN}/` })
    expect(app.name.trim(), 'WebApplication name').not.toBe('')
    expect(app.description?.trim() ?? '', 'WebApplication description').not.toBe('')
  })

  it('declares each icon link with the type its file has', () => {
    const types: Record<string, Array<string>> = {
      ico: ['image/x-icon', 'image/vnd.microsoft.icon'],
      png: ['image/png'],
      svg: ['image/svg+xml'],
    }
    const icons = [...head.querySelectorAll('link')].filter((tag) => tag.getAttribute('rel') === 'icon')
    expect(icons.length).toBeGreaterThan(0)
    for (const icon of icons) {
      const href = icon.getAttribute('href') ?? ''
      const file = publicFile(href)
      expect(isFile(file), `${href} is in public/`).toBe(true)
      const extension = file.split('.').pop() ?? ''
      const format = fileFormat(file)
      expect(format, `${href}'s bytes match its extension`).toBe(extension)
      expect(types[format], `${href} has a known format`).toBeDefined()
      expect(types[format], `${href}'s declared type`).toContain(icon.getAttribute('type'))
    }
  })

  it("declares the social image's real size, and a card its shape and size fit", () => {
    const url = meta('property', 'og:image') ?? ''
    const twitterImage = meta('name', 'twitter:image') ?? ''
    // Crawlers need absolute URLs; a root-relative one would still find the file below.
    expect(url, 'og:image is absolute').toMatch(new RegExp(`^${SITE_ORIGIN.replaceAll('.', '\\.')}/`))
    expect(twitterImage, 'twitter:image is absolute').toMatch(new RegExp(`^${SITE_ORIGIN.replaceAll('.', '\\.')}/`))
    expect(isFile(publicFile(url)), `${url} is in public/`).toBe(true)
    expect(isFile(publicFile(twitterImage)), `${twitterImage} is in public/`).toBe(true)

    const size = pngSize(publicFile(url))
    expect(Number(meta('property', 'og:image:width'))).toBe(size.width)
    expect(Number(meta('property', 'og:image:height'))).toBe(size.height)
    // Facebook drops an og:image under 200x200.
    expect(Math.min(size.width, size.height), `${url} is ${size.width}x${size.height}`).toBeGreaterThanOrEqual(200)
    // The card shows twitter:image, so its own shape picks the card. A large
    // card crops to about 2:1; a square needs the summary card.
    const card = pngSize(publicFile(twitterImage))
    const ratio = card.width / card.height
    const kind = ratio >= 1.9 && ratio <= 2.1 ? 'summary_large_image' : 'summary'
    // The summary card shows a square; any other shape gets cropped.
    if (kind === 'summary') expect(card.width, `${twitterImage} is square for the summary card`).toBe(card.height)
    expect(meta('name', 'twitter:card'), `${twitterImage} is ${card.width}x${card.height}`).toBe(kind)
    // X's minimums: 144x144 for a summary card, 300x157 for a large one.
    const [minWidth, minHeight] = kind === 'summary' ? [144, 144] : [300, 157]
    expect(card.width, `${twitterImage}'s width`).toBeGreaterThanOrEqual(minWidth)
    expect(card.height, `${twitterImage}'s height`).toBeGreaterThanOrEqual(minHeight)
  })

  it("names a Windows tile logo that browserconfig's tile can show", () => {
    // Windows only reads browserconfig.xml when the head points it there.
    expect(meta('name', 'msapplication-config'), 'msapplication-config').toBe('/browserconfig.xml')
    expect(browserConfig.getElementsByTagName('parsererror'), 'browserconfig.xml is well-formed XML').toHaveLength(0)
    const logo = browserConfig.querySelector('browserconfig > msapplication > tile > square150x150logo')
    expect(logo, 'browserconfig.xml has a square150x150logo in its tile').not.toBeNull()
    const src = logo?.getAttribute('src') ?? ''
    const size = pngSize(publicFile(src))
    expect(size.width, `${src} is at least 150 wide`).toBeGreaterThanOrEqual(150)
    expect(size.height, `${src} is square`).toBe(size.width)
  })

  it('names only public files that exist, in the head and browserconfig', () => {
    const attributes = [...page.querySelectorAll('*'), ...browserConfig.querySelectorAll('*')].flatMap((element) =>
      [...element.attributes].map((attr) => attr.value),
    )
    const named = [...attributes, ...jsonLdBlocks().flatMap((json) => jsonStrings(JSON.parse(json)))]
      .map((value) => (value.startsWith(SITE_ORIGIN) ? value.slice(SITE_ORIGIN.length) : value))
      .filter((path) => path.startsWith('/') && path !== '/' && !path.startsWith('/src/'))
    expect(named).toContain('/browserconfig.xml')
    for (const path of new Set(named)) {
      expect(isFile(publicFile(path)), `${path} is in public/`).toBe(true)
    }
  })
})
